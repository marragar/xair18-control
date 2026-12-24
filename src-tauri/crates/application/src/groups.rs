//! Spec 061: grupos de canales y «elegir varios». La mesa no sabe de ellos: los
//! mantiene la app, y solo arrastra lo que mueve el tecnico.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xair_domain::{BusId, ChannelId, Fader, FxId, Mute, Pan, Param, Setting};

use crate::{AppError, MixerPort, PortError, TechnicianMix};

/// Margen para reconocer lo que se escribio (la mesa redondea).
const SAME: f32 = 0.0065;
/// Lo que vale un fader cerrado al calcular cuanto se ha movido.
const CLOSED_DB: f32 = -90.0;

/// Que comparten los canales de un grupo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Linked {
    /// El fader principal, conservando la diferencia.
    Fader,
    /// Los envios a buses y efectos, conservando la diferencia.
    Sends,
    Mute,
    Solo,
    /// El panorama, conservando la diferencia.
    Pan,
    /// Lo demas se copia tal cual.
    Gate,
    Comp,
    Eq,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub members: Vec<ChannelId>,
    pub linked: Vec<Linked>,
}

/// Quien arrastra: una tira o el fader de un grupo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Leader {
    Strip(ChannelId),
    Group(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Slot {
    Fader,
    Send(BusId),
    FxSend(FxId),
    Pan,
}

/// Lo que de verdad se queria poner a quien va detras. Se guarda sin recortar
/// para que al volver quede como estaba.
#[derive(Debug, Clone, Copy)]
struct Kept {
    /// dB, o posicion en el panorama.
    ideal: f32,
    /// Lo escrito. Si ya no esta, alguien lo ha tocado.
    written: f32,
    leader: Leader,
    /// Donde quedo quien arrastraba.
    leader_at: f32,
}

#[derive(Debug, Clone, Copy)]
struct Gesture {
    leader: Leader,
    slot: Slot,
    id: u32,
    /// Empezo con el fader cerrado.
    closed: bool,
}

#[derive(Debug, Default)]
struct State {
    groups: Vec<Group>,
    kept: HashMap<(ChannelId, Slot), Kept>,
    gesture: Option<Gesture>,
}

/// Los grupos activos.
#[derive(Debug, Default)]
pub struct Groups(Mutex<State>);

/// Un movimiento de quien arrastra.
#[derive(Debug, Clone, Copy)]
struct Move {
    leader: Leader,
    slot: Slot,
    before: Fader,
    after: Fader,
    closed: bool,
}

fn db(fader: Fader) -> f32 {
    if fader == Fader::MIN {
        CLOSED_DB
    } else {
        fader.to_db()
    }
}

impl Groups {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Cambia todos los grupos.
    pub fn replace(&self, groups: Vec<Group>) {
        self.lock().groups = groups;
    }

    /// Los canales que van detras de `channel` en `what`.
    pub fn followers(&self, channel: ChannelId, what: Linked) -> Vec<ChannelId> {
        let mut out: Vec<ChannelId> = Vec::new();
        for group in &self.lock().groups {
            if group.linked.contains(&what) && group.members.contains(&channel) {
                for member in &group.members {
                    if *member != channel && !out.contains(member) {
                        out.push(*member);
                    }
                }
            }
        }
        out
    }

    /// Si el movimiento `id` empezo con el fader cerrado.
    fn gesture(&self, leader: Leader, slot: Slot, id: u32, before: Fader) -> bool {
        let mut state = self.lock();
        match state.gesture {
            Some(g) if g.leader == leader && g.slot == slot && g.id == id => g.closed,
            _ => {
                let closed = before == Fader::MIN;
                state.gesture = Some(Gesture {
                    leader,
                    slot,
                    id,
                    closed,
                });
                closed
            }
        }
    }

    /// Donde dejar el nivel de quien va detras; `None` si no se toca.
    fn level(
        &self,
        channel: ChannelId,
        current: Fader,
        by: Move,
    ) -> Result<Option<Fader>, AppError> {
        let mut state = self.lock();
        let key = (channel, by.slot);
        let kept = state
            .kept
            .get(&key)
            .filter(|k| (k.written - current.value()).abs() <= SAME)
            .copied();
        // Desde cerrado no hay diferencia que conservar: solo vuelve lo que se
        // cerro con el mismo mando.
        let came_along =
            kept.is_some_and(|k| k.leader == by.leader && k.leader_at == by.before.value());
        if (kept.is_none() && current == Fader::MIN) || (by.closed && !came_along) {
            return Ok(None);
        }
        let ideal =
            kept.map_or_else(|| current.to_db(), |k| k.ideal) + db(by.after) - db(by.before);
        let next = Fader::from_db(ideal)?;
        state.kept.insert(
            key,
            Kept {
                ideal,
                written: next.value(),
                leader: by.leader,
                leader_at: by.after.value(),
            },
        );
        Ok(Some(next))
    }

    fn pan(&self, channel: ChannelId, leader: Leader, current: Pan, delta: f32) -> Option<Pan> {
        let mut state = self.lock();
        let key = (channel, Slot::Pan);
        let ideal = state
            .kept
            .get(&key)
            .filter(|k| (k.written - current.value()).abs() <= SAME)
            .map_or_else(|| current.value(), |k| k.ideal)
            + delta;
        let next = Pan::new(ideal.clamp(0.0, 1.0)).ok()?;
        state.kept.insert(
            key,
            Kept {
                ideal,
                written: next.value(),
                leader,
                leader_at: 0.0,
            },
        );
        Some(next)
    }
}

/// Que hay que compartir para que un parametro se copie.
fn linked_by(param: Param) -> Option<Linked> {
    match param {
        Param::GateOn
        | Param::GateMode
        | Param::GateThreshold
        | Param::GateRange
        | Param::GateAttack
        | Param::GateHold
        | Param::GateRelease
        | Param::GateKeySource
        | Param::GateFilterOn
        | Param::GateFilterType
        | Param::GateFilterFrequency => Some(Linked::Gate),
        Param::CompOn
        | Param::CompMode
        | Param::CompDetector
        | Param::CompEnvelope
        | Param::CompThreshold
        | Param::CompRatio
        | Param::CompKnee
        | Param::CompMakeup
        | Param::CompAttack
        | Param::CompHold
        | Param::CompRelease
        | Param::CompAuto
        | Param::CompMix
        | Param::CompKeySource
        | Param::CompFilterOn
        | Param::CompFilterType
        | Param::CompFilterFrequency => Some(Linked::Comp),
        Param::LowCutOn
        | Param::LowCutFrequency
        | Param::EqOn
        | Param::EqType(_)
        | Param::EqFrequency(_)
        | Param::EqGain(_)
        | Param::EqQ(_)
        | Param::EqMode
        | Param::GeqGain(_) => Some(Linked::Eq),
        // Son de cada entrada.
        Param::UsbInput
        | Param::UsbTrim
        | Param::PolarityInverted
        | Param::AutomixOn
        | Param::AutomixGroup
        | Param::AutomixWeight => None,
    }
}

/// Un canal que no sea de entrada puede no contestar: se deja como esta.
fn answered<T>(channel: ChannelId, read: Result<T, PortError>) -> Result<Option<T>, AppError> {
    match read {
        Ok(value) => Ok(Some(value)),
        Err(PortError::Timeout) if !channel.is_input() => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Lo que mueve el tecnico, arrastrando a los grupos.
#[derive(Debug)]
pub struct GroupedMix<M> {
    /// Lo que se esta moviendo.
    lead: TechnicianMix<M>,
    /// Por donde se escribe en los demas: quien arrastra tambien se entera.
    rest: TechnicianMix<M>,
    mixer: Arc<M>,
    follow: Arc<M>,
    groups: Arc<Groups>,
}

impl<M: MixerPort> GroupedMix<M> {
    pub fn new(
        lead: TechnicianMix<M>,
        rest: TechnicianMix<M>,
        mixer: Arc<M>,
        follow: Arc<M>,
        groups: Arc<Groups>,
    ) -> Self {
        Self {
            lead,
            rest,
            mixer,
            follow,
            groups,
        }
    }

    /// Copiar y reiniciar escuchas no arrastran grupos.
    pub fn technician(&self) -> &TechnicianMix<M> {
        &self.lead
    }

    /// `gesture` distingue un arrastre del siguiente.
    pub async fn set_fader(
        &self,
        channel: ChannelId,
        fader: Fader,
        gesture: u32,
    ) -> Result<(), AppError> {
        let followers = self.groups.followers(channel, Linked::Fader);
        if followers.is_empty() {
            return self.lead.set_fader(channel, fader).await;
        }
        let before = self.mixer.get_fader(channel).await?;
        self.lead.set_fader(channel, fader).await?;
        let leader = Leader::Strip(channel);
        self.drag_faders(
            &followers,
            Move {
                leader,
                slot: Slot::Fader,
                before,
                after: fader,
                closed: self.groups.gesture(leader, Slot::Fader, gesture, before),
            },
        )
        .await
    }

    async fn drag_faders(&self, followers: &[ChannelId], by: Move) -> Result<(), AppError> {
        for &channel in followers {
            let read = self.follow.get_fader(channel).await;
            let Some(current) = answered(channel, read)? else {
                continue;
            };
            if let Some(next) = self.groups.level(channel, current, by)? {
                self.rest.set_fader(channel, next).await?;
            }
        }
        Ok(())
    }

    pub async fn set_send(
        &self,
        channel: ChannelId,
        bus: BusId,
        level: Fader,
        gesture: u32,
    ) -> Result<(), AppError> {
        let followers = self.groups.followers(channel, Linked::Sends);
        if followers.is_empty() {
            return self.lead.set_send(channel, bus, level).await;
        }
        let before = self.mixer.get_send_level(channel, bus).await?;
        self.lead.set_send(channel, bus, level).await?;
        let (leader, slot) = (Leader::Strip(channel), Slot::Send(bus));
        let by = Move {
            leader,
            slot,
            before,
            after: level,
            closed: self.groups.gesture(leader, slot, gesture, before),
        };
        for other in followers.into_iter().filter(|c| c.has_sends()) {
            let read = self.follow.get_send_level(other, bus).await;
            let Some(current) = answered(other, read)? else {
                continue;
            };
            if let Some(next) = self.groups.level(other, current, by)? {
                self.rest.set_send(other, bus, next).await?;
            }
        }
        Ok(())
    }

    pub async fn set_fx_send(
        &self,
        channel: ChannelId,
        fx: FxId,
        level: Fader,
        gesture: u32,
    ) -> Result<(), AppError> {
        if !channel.has_fx_sends() {
            return Err(AppError::InvalidInput("this strip has no effect sends"));
        }
        let followers = self.groups.followers(channel, Linked::Sends);
        if followers.is_empty() {
            self.mixer.set_fx_send_level(channel, fx, level).await?;
            return Ok(());
        }
        let before = self.mixer.get_fx_send_level(channel, fx).await?;
        self.mixer.set_fx_send_level(channel, fx, level).await?;
        let (leader, slot) = (Leader::Strip(channel), Slot::FxSend(fx));
        let by = Move {
            leader,
            slot,
            before,
            after: level,
            closed: self.groups.gesture(leader, slot, gesture, before),
        };
        for other in followers.into_iter().filter(|c| c.has_fx_sends()) {
            let read = self.follow.get_fx_send_level(other, fx).await;
            let Some(current) = answered(other, read)? else {
                continue;
            };
            if let Some(next) = self.groups.level(other, current, by)? {
                self.follow.set_fx_send_level(other, fx, next).await?;
            }
        }
        Ok(())
    }

    /// El fader de un grupo: mueve a todos lo que se haya movido el.
    pub async fn move_group(
        &self,
        group: u32,
        members: &[ChannelId],
        from: Fader,
        to: Fader,
        gesture: u32,
    ) -> Result<(), AppError> {
        let leader = Leader::Group(group);
        let by = Move {
            leader,
            slot: Slot::Fader,
            before: from,
            after: to,
            closed: self.groups.gesture(leader, Slot::Fader, gesture, from),
        };
        self.drag_faders(members, by).await
    }

    /// Tras cambiar el mute de `channel`.
    pub async fn follow_mute(&self, channel: ChannelId, mute: Mute) -> Result<(), AppError> {
        for other in self.groups.followers(channel, Linked::Mute) {
            self.follow.set_mute(other, mute).await?;
        }
        Ok(())
    }

    /// Tras cambiar el solo de `channel`.
    pub async fn follow_solo(&self, channel: ChannelId, on: bool) -> Result<(), AppError> {
        for other in self.groups.followers(channel, Linked::Solo) {
            if other.has_solo() {
                self.follow.set_solo(other, on).await?;
            }
        }
        Ok(())
    }

    /// El mute de varios a la vez, el de un grupo.
    pub async fn set_mutes(&self, channels: &[ChannelId], mute: Mute) -> Result<(), AppError> {
        for &channel in channels {
            self.follow.set_mute(channel, mute).await?;
        }
        Ok(())
    }

    pub async fn set_solos(&self, channels: &[ChannelId], on: bool) -> Result<(), AppError> {
        for &channel in channels.iter().filter(|c| c.has_solo()) {
            self.follow.set_solo(channel, on).await?;
        }
        Ok(())
    }

    pub async fn set_pan(&self, channel: ChannelId, pan: Pan) -> Result<(), AppError> {
        if !channel.has_pan() {
            return Err(AppError::InvalidInput("this strip has no panorama"));
        }
        let followers = self.groups.followers(channel, Linked::Pan);
        if followers.is_empty() {
            self.mixer.set_pan(channel, pan).await?;
            return Ok(());
        }
        let before = self.mixer.get_pan(channel).await?;
        self.mixer.set_pan(channel, pan).await?;
        let delta = pan.value() - before.value();
        for other in followers.into_iter().filter(|c| c.has_pan()) {
            let read = self.follow.get_pan(other).await;
            let Some(current) = answered(other, read)? else {
                continue;
            };
            let leader = Leader::Strip(channel);
            if let Some(next) = self.groups.pan(other, leader, current, delta) {
                self.follow.set_pan(other, next).await?;
            }
        }
        Ok(())
    }

    /// Tras cambiar un parametro de `channel`.
    pub async fn follow_param(&self, channel: ChannelId, setting: Setting) -> Result<(), AppError> {
        let Some(what) = linked_by(setting.param()) else {
            return Ok(());
        };
        for other in self.groups.followers(channel, what) {
            if Param::all(other).contains(&setting.param()) {
                self.follow.set_param(other, setting).await?;
            }
        }
        Ok(())
    }
}

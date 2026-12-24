//! Estado de la mesa entera (specs 046, 085 y 164): que controles tiene cada tira
//! y en que se diferencian dos estados. Lo que no es de una tira cuelga de una:
//! cada efecto de su retorno, cada enlace de la impar y las salidas del
//! principal.

use std::collections::{HashMap, HashSet};

use crate::{
    BusId, ChannelColor, ChannelId, ChannelName, EffectType, Fader, FxId, FxParam, Gain,
    InsertSlot, Mute, Output, OutputKind, Pan, Param, ParamValue, Route, SendTap, Setting, BUSES,
};

/// Un control de una tira que se guarda y se recupera. El solo no esta: es de
/// escucha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Control {
    Fader,
    Mute,
    Name,
    Color,
    Pan,
    Gain,
    Phantom,
    SendLevel(BusId),
    SendTap(BusId),
    Param(Param),
    /// Paneo del envio a una pareja de buses, en el impar.
    SendPan(BusId),
    FxSendLevel(FxId),
    FxSendTap(FxId),
    InsertSlot,
    InsertOn,
    /// Enlace estereo de la pareja que empieza en esta tira.
    Link,
    /// Algoritmo del procesador de este retorno.
    Effect,
    EffectParam(FxParam),
    Route(Output),
}

impl Control {
    /// Los de la spec 164: si la mesa no los entiende, lo demas se guarda igual.
    pub const fn is_extra(self) -> bool {
        !matches!(
            self,
            Self::Fader
                | Self::Mute
                | Self::Name
                | Self::Color
                | Self::Pan
                | Self::Gain
                | Self::Phantom
                | Self::SendLevel(_)
                | Self::SendTap(_)
                | Self::Param(_)
        )
    }

    /// Los de la tira, empezando por el fader.
    pub fn all(channel: ChannelId) -> Vec<Self> {
        let mut out = vec![Self::Fader, Self::Mute, Self::Name, Self::Color];
        if channel.has_pan() {
            out.push(Self::Pan);
        }
        if channel.preamp().is_some() {
            out.extend([Self::Gain, Self::Phantom]);
        }
        if channel.has_sends() {
            for bus in (1..=BUSES).filter_map(|n| BusId::new(n).ok()) {
                out.extend([Self::SendLevel(bus), Self::SendTap(bus)]);
                if bus.number() % 2 == 1 {
                    out.push(Self::SendPan(bus));
                }
            }
        }
        out.extend(Param::all(channel).into_iter().map(Self::Param));
        if channel.has_fx_sends() {
            for fx in FxId::all() {
                out.extend([Self::FxSendLevel(fx), Self::FxSendTap(fx)]);
            }
        }
        if channel.insert_slots() > 0 {
            out.extend([Self::InsertSlot, Self::InsertOn]);
        }
        if channel.stereo_pair().is_some_and(|(odd, _)| odd == channel) {
            out.push(Self::Link);
        }
        if channel.effect().is_some() {
            out.push(Self::Effect);
            let params = (1..=FxParam::MAX).filter_map(|n| FxParam::new(n).ok());
            out.extend(params.map(Self::EffectParam));
        }
        if channel == ChannelId::main() {
            let outputs = OutputKind::ALL.into_iter().flat_map(Output::all);
            out.extend(outputs.map(Self::Route));
        }
        out
    }
}

/// Un control con su valor.
#[derive(Debug, Clone, PartialEq)]
pub enum ControlValue {
    Fader(Fader),
    Mute(Mute),
    Name(ChannelName),
    Color(ChannelColor),
    Pan(Pan),
    Gain(Gain),
    Phantom(bool),
    SendLevel(BusId, Fader),
    SendTap(BusId, SendTap),
    Param(Setting),
    SendPan(BusId, Pan),
    FxSendLevel(FxId, Fader),
    FxSendTap(FxId, SendTap),
    InsertSlot(InsertSlot),
    InsertOn(bool),
    Link(bool),
    Effect(EffectType),
    EffectParam(FxParam, ParamValue),
    Route(Route),
}

impl ControlValue {
    /// Diferencia de recorrido que se toma por el mismo valor. Menos de un paso
    /// de fader (1/1023).
    const SAME: f32 = 0.0005;
    /// Medio paso del control con menos posiciones: el Q del EQ tiene 71.
    const ROUNDED: f32 = 0.0075;

    pub const fn control(&self) -> Control {
        match self {
            Self::Fader(_) => Control::Fader,
            Self::Mute(_) => Control::Mute,
            Self::Name(_) => Control::Name,
            Self::Color(_) => Control::Color,
            Self::Pan(_) => Control::Pan,
            Self::Gain(_) => Control::Gain,
            Self::Phantom(_) => Control::Phantom,
            Self::SendLevel(bus, _) => Control::SendLevel(*bus),
            Self::SendTap(bus, _) => Control::SendTap(*bus),
            Self::Param(setting) => Control::Param(setting.param()),
            Self::SendPan(bus, _) => Control::SendPan(*bus),
            Self::FxSendLevel(fx, _) => Control::FxSendLevel(*fx),
            Self::FxSendTap(fx, _) => Control::FxSendTap(*fx),
            Self::InsertSlot(_) => Control::InsertSlot,
            Self::InsertOn(_) => Control::InsertOn,
            Self::Link(_) => Control::Link,
            Self::Effect(_) => Control::Effect,
            Self::EffectParam(param, _) => Control::EffectParam(*param),
            Self::Route(route) => Control::Route(route.output()),
        }
    }

    /// Posicion en el recorrido, si es un control continuo.
    fn position(&self) -> Option<f32> {
        match self {
            Self::Fader(f) | Self::SendLevel(_, f) | Self::FxSendLevel(_, f) => Some(f.value()),
            Self::Pan(pan) | Self::SendPan(_, pan) => Some(pan.value()),
            Self::EffectParam(_, ParamValue::Level(level)) => Some(*level),
            Self::Gain(gain) => Some(gain.value()),
            Self::Param(setting) => Some(setting.position()),
            _ => None,
        }
    }

    pub fn same_as(&self, other: &Self) -> bool {
        self.within(other, Self::SAME)
    }

    /// Si `other` es este valor redondeado a un paso de la mesa.
    pub fn close_to(&self, other: &Self) -> bool {
        self.within(other, Self::ROUNDED)
    }

    fn within(&self, other: &Self, tolerance: f32) -> bool {
        if self.control() != other.control() {
            return false;
        }
        match (self.position(), other.position()) {
            (Some(a), Some(b)) => (a - b).abs() <= tolerance,
            _ => self == other,
        }
    }
}

/// Con lo que se juntan los cambios al ensenarlos y al devolverlos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeskGroup {
    Strip(ChannelId),
    /// Que sale por cada salida: cuelga del principal, pero no es suyo.
    Outputs,
}

/// Un control que hay que llevar de `from` a `to`.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub channel: ChannelId,
    pub from: ControlValue,
    pub to: ControlValue,
}

impl Change {
    /// Orden para no dar un golpe de volumen por el camino: primero lo que
    /// silencia o baja, despues lo que cambia la forma de la mesa (enlaces,
    /// efectos, inserts) y al final lo que sube y lo que abre.
    pub fn stage(&self) -> u8 {
        match (&self.from, &self.to) {
            (_, ControlValue::Mute(mute)) => {
                if mute.is_muted() {
                    0
                } else {
                    5
                }
            }
            (ControlValue::Fader(from), ControlValue::Fader(to))
            | (ControlValue::SendLevel(_, from), ControlValue::SendLevel(_, to))
            | (ControlValue::FxSendLevel(_, from), ControlValue::FxSendLevel(_, to)) => {
                Self::up_or_down(from.value(), to.value())
            }
            (ControlValue::Gain(from), ControlValue::Gain(to)) => {
                Self::up_or_down(from.db(), to.db())
            }
            (_, ControlValue::Link(_) | ControlValue::Effect(_) | ControlValue::InsertSlot(_)) => 2,
            _ => 3,
        }
    }

    pub const fn is_link(&self) -> bool {
        matches!(self.to, ControlValue::Link(_))
    }

    pub const fn group(&self) -> DeskGroup {
        match self.to {
            ControlValue::Route(_) => DeskGroup::Outputs,
            _ => DeskGroup::Strip(self.channel),
        }
    }

    fn up_or_down(from: f32, to: f32) -> u8 {
        if to < from {
            1
        } else {
            4
        }
    }
}

/// Valores de la mesa en un momento dado. Puede no tenerlos todos.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Desk {
    values: Vec<(ChannelId, ControlValue)>,
}

impl Desk {
    pub fn push(&mut self, channel: ChannelId, value: ControlValue) {
        self.values.push((channel, value));
    }

    pub fn values(&self) -> &[(ChannelId, ControlValue)] {
        &self.values
    }

    /// Lo que hay que cambiar en `now` para dejarla como esta, y cuantos valores
    /// no se pueden comparar porque `now` no los tiene.
    pub fn changes_from(&self, now: &Self) -> (Vec<Change>, usize) {
        let current: HashMap<_, _> = now
            .values
            .iter()
            .map(|(channel, value)| ((*channel, value.control()), value))
            .collect();
        // Con otro algoritmo, los parametros de ahora no dicen nada: se escriben
        // todos.
        let replaced: HashSet<_> = self
            .values
            .iter()
            .filter(|(channel, to)| {
                matches!(to, ControlValue::Effect(_))
                    && current
                        .get(&(*channel, Control::Effect))
                        .is_some_and(|from| *from != to)
            })
            .map(|(channel, _)| *channel)
            .collect();
        let mut changes = Vec::new();
        let mut missing = 0;
        for (channel, to) in &self.values {
            if matches!(to, ControlValue::EffectParam(..)) && replaced.contains(channel) {
                let from = current.get(&(*channel, to.control())).copied();
                changes.push(Change {
                    channel: *channel,
                    from: from.unwrap_or(to).clone(),
                    to: to.clone(),
                });
                continue;
            }
            match current.get(&(*channel, to.control())) {
                None => missing += 1,
                Some(from) if from.same_as(to) => {}
                Some(from) => changes.push(Change {
                    channel: *channel,
                    from: (*from).clone(),
                    to: to.clone(),
                }),
            }
        }
        (changes, missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fader(value: f32) -> ControlValue {
        ControlValue::Fader(Fader::new(value).unwrap())
    }

    fn stage(from: ControlValue, to: ControlValue) -> u8 {
        let channel = ChannelId::main();
        Change { channel, from, to }.stage()
    }

    #[test]
    fn every_strip_starts_with_its_fader_and_has_what_it_should() {
        for channel in ChannelId::strips() {
            assert_eq!(Control::all(channel).first(), Some(&Control::Fader));
        }
        assert_eq!(Control::all(ChannelId::input(1).unwrap()).len(), 85);
        assert!(!Control::all(ChannelId::main()).contains(&Control::Gain));
    }

    #[test]
    fn one_fader_step_is_a_difference_and_rounding_is_not() {
        assert!(!fader(0.5).same_as(&fader(0.5 + 1.0 / 1023.0)));
        assert!(fader(0.5).same_as(&fader(0.500_01)));
        assert!(fader(0.5).close_to(&fader(0.502)));
        let q = |position| {
            let param = Param::EqQ(crate::EqBand::ALL[0]);
            ControlValue::Param(Setting::at(param, position).unwrap())
        };
        assert!(q(0.507).close_to(&q(0.5)));
        assert!(!q(0.5).close_to(&q(0.515)));
        assert!(!fader(0.5).same_as(&ControlValue::Pan(Pan::new(0.5).unwrap())));
    }

    #[test]
    fn changes_go_from_quiet_to_loud() {
        let mute = |on| ControlValue::Mute(Mute::new(on));
        let name = |text| ControlValue::Name(ChannelName::new(text).unwrap());
        let order = [
            stage(mute(false), mute(true)),
            stage(fader(0.8), fader(0.2)),
            stage(name("a"), name("b")),
            stage(fader(0.2), fader(0.8)),
            stage(mute(true), mute(false)),
        ];
        assert_eq!(order, [0, 1, 3, 4, 5]);
        assert_eq!(
            stage(ControlValue::Link(false), ControlValue::Link(true)),
            2
        );
    }

    #[test]
    fn what_belongs_to_the_whole_desk_hangs_from_one_strip_each() {
        let all: Vec<_> = ChannelId::strips()
            .flat_map(|c| Control::all(c).into_iter().map(move |x| (c, x)))
            .collect();
        let count = |f: fn(&Control) -> bool| all.iter().filter(|(_, c)| f(c)).count();
        assert_eq!(count(|c| matches!(c, Control::Link)), 11);
        assert_eq!(count(|c| matches!(c, Control::Effect)), 4);
        assert_eq!(count(|c| matches!(c, Control::Route(_))), 41);
    }

    #[test]
    fn a_new_effect_brings_all_its_parameters() {
        let fx = ChannelId::fx_return(1).unwrap();
        let param = FxParam::new(1).unwrap();
        let value = ControlValue::EffectParam(param, ParamValue::Level(0.5));
        let desk = |effect| {
            let mut desk = Desk::default();
            desk.push(fx, ControlValue::Effect(EffectType::new(effect).unwrap()));
            desk.push(fx, value.clone());
            desk
        };
        assert_eq!(desk(1).changes_from(&desk(1)).0, []);
        assert_eq!(desk(1).changes_from(&desk(2)).0.len(), 2);
    }

    #[test]
    fn differences_skip_what_is_equal_or_unknown() {
        let (a, b) = (ChannelId::main(), ChannelId::aux_return());
        let (mut now, mut target) = (Desk::default(), Desk::default());
        now.push(a, fader(0.5));
        target.push(a, fader(0.7));
        target.push(a, ControlValue::Mute(Mute::MUTED));
        now.push(b, fader(0.1));
        target.push(b, fader(0.1));
        let (changes, missing) = target.changes_from(&now);
        assert_eq!((changes.len(), missing), (1, 1));
        assert_eq!((changes[0].channel, &changes[0].to), (a, &fader(0.7)));
    }
}

//! DTOs serializables para el frontend. El dominio no conoce serde: la
//! conversion vive aqui. Los tipos TS equivalentes estan en `src/lib/types.ts`.

use serde::{Deserialize, Serialize};

use crate::server::{Notice, Problem};
use xair_application::{
    ChannelSnapshot, FxSendState, Link, LinkMode, MixSource, MixerEvent, Nudge, SendState,
    StripLabel,
};
use xair_domain::{BusId, ChannelId, ChannelKind, Fader, MixerInfo, Pan, ParamValue};

#[derive(Debug, Clone, Serialize)]
pub struct MixerInfoDto {
    pub ip: String,
    pub name: String,
    pub model: String,
    pub firmware: String,
}

impl From<&MixerInfo> for MixerInfoDto {
    fn from(m: &MixerInfo) -> Self {
        Self {
            ip: m.ip().to_string(),
            name: m.name().to_owned(),
            model: m.model().to_owned(),
            firmware: m.firmware().to_owned(),
        }
    }
}

/// Identificador de tira en el frontend: `ch1`..`ch16`, `aux`, `fx1`..`fx4`,
/// `bus1`..`bus6` y `lr`.
pub fn strip_id(channel: ChannelId) -> String {
    match channel.kind() {
        ChannelKind::Input(n) => format!("ch{n}"),
        ChannelKind::AuxReturn => "aux".to_owned(),
        ChannelKind::FxReturn(n) => format!("fx{n}"),
        ChannelKind::Bus(n) => format!("bus{n}"),
        ChannelKind::Main => "lr".to_owned(),
    }
}

pub fn parse_strip(id: &str) -> Result<ChannelId, String> {
    ChannelId::strips()
        .find(|c| strip_id(*c) == id)
        .ok_or_else(|| format!("tira desconocida: {id}"))
}

#[derive(Debug, Clone, Serialize)]
pub struct ChannelStateDto {
    pub id: String,
    /// Valor normalizado `0.0..=1.0`.
    pub fader: f32,
    /// dB; `None` (null en JSON) significa -inf.
    pub db: Option<f32>,
    pub muted: bool,
    pub name: String,
    /// Indice de color de la mesa, `0..=15`.
    pub color: u8,
    /// 0 = izquierda, 0.5 = centro, 1 = derecha. `None` si no tiene paneo.
    pub pan: Option<f32>,
    /// `None` (null en JSON) si la tira no tiene solo.
    pub solo: Option<bool>,
    /// Entrada o bus enlazado con su pareja.
    pub linked: bool,
    /// Ganancia de preamp en dB; `None` si no se puede tocar desde esta tira.
    pub gain: Option<f32>,
    pub phantom: Option<bool>,
}

impl ChannelStateDto {
    /// La tira vista desde la escucha de un musico (spec 076): solo nombre,
    /// color y mute, y el fader si es su bus.
    pub fn label(id: String, strip: &StripLabel, linked: bool) -> Self {
        let fader = strip.fader.unwrap_or(Fader::MIN);
        Self {
            id,
            fader: fader.value(),
            db: finite_db(fader),
            muted: strip.mute.is_muted(),
            name: strip.name.as_str().to_owned(),
            color: strip.color.index(),
            pan: None,
            solo: None,
            linked,
            gain: None,
            phantom: None,
        }
    }

    pub fn new(id: String, snapshot: &ChannelSnapshot) -> Self {
        Self {
            id,
            fader: snapshot.fader.value(),
            db: finite_db(snapshot.fader),
            muted: snapshot.mute.is_muted(),
            name: snapshot.name.as_str().to_owned(),
            color: snapshot.color.index(),
            pan: snapshot.pan.map(Pan::value),
            solo: snapshot.solo,
            linked: snapshot.linked,
            gain: snapshot.preamp.map(|p| p.gain.db()),
            phantom: snapshot.preamp.map(|p| p.phantom),
        }
    }
}

/// Envio de una tira a un bus.
#[derive(Debug, Clone, Serialize)]
pub struct SendDto {
    pub id: String,
    /// `1..=6`.
    pub bus: u8,
    /// Valor normalizado `0.0..=1.0`.
    pub level: f32,
    pub db: Option<f32>,
    /// Punto de envio, `0..=5` en el orden de la mesa.
    pub tap: u8,
}

impl From<&SendState> for SendDto {
    fn from(send: &SendState) -> Self {
        Self {
            id: strip_id(send.channel),
            bus: send.bus.number(),
            level: send.level.value(),
            db: finite_db(send.level),
            tap: send.tap.index(),
        }
    }
}

/// Un envio que ha cambiado (spec 100).
#[derive(Debug, Clone, Serialize)]
pub struct LevelDto {
    pub id: String,
    pub level: f32,
    pub db: Option<f32>,
}

/// Resultado de "Mas de mi".
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NudgeDto {
    pub sends: Vec<LevelDto>,
    pub at_ceiling: bool,
}

impl From<&Nudge> for NudgeDto {
    fn from(nudge: &Nudge) -> Self {
        Self {
            sends: nudge
                .sends
                .iter()
                .map(|(channel, level)| LevelDto {
                    id: strip_id(*channel),
                    level: level.value(),
                    db: finite_db(*level),
                })
                .collect(),
            at_ceiling: nudge.at_ceiling,
        }
    }
}

/// Invitacion a una escucha (spec 076).
#[derive(Debug, Clone, Serialize)]
pub struct InviteDto {
    pub bus: u8,
    pub token: String,
}

/// Enlace entre escuchas (spec 060). `from` = `null` es la mezcla principal.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct LinkDto {
    pub bus: u8,
    pub from: Option<u8>,
    pub mode: LinkModeDto,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LinkModeDto {
    Exact,
    Relative,
}

pub fn parse_bus(bus: u8) -> Result<BusId, String> {
    BusId::new(bus).map_err(|e| e.to_string())
}

/// `null` es la mezcla principal.
pub fn parse_source(from: Option<u8>) -> Result<MixSource, String> {
    from.map_or(Ok(MixSource::Main), |bus| {
        parse_bus(bus).map(MixSource::Bus)
    })
}

impl LinkDto {
    pub fn parse(self) -> Result<Link, String> {
        Ok(Link {
            bus: parse_bus(self.bus)?,
            from: parse_source(self.from)?,
            mode: match self.mode {
                LinkModeDto::Exact => LinkMode::Exact,
                LinkModeDto::Relative => LinkMode::Relative,
            },
        })
    }
}

/// Aviso de un musico sin atender (spec 101).
#[derive(Debug, Clone, Serialize)]
pub struct NoticeDto {
    pub id: u32,
    pub bus: u8,
    pub kind: Problem,
    /// Milisegundos desde 1970.
    pub at: u64,
}

impl From<&Notice> for NoticeDto {
    fn from(notice: &Notice) -> Self {
        Self {
            id: notice.id,
            bus: notice.bus.number(),
            kind: notice.problem,
            at: notice.at,
        }
    }
}

/// El servidor de musicos en marcha.
#[derive(Debug, Clone, Serialize)]
pub struct ServerDto {
    pub port: u16,
    /// IPs de este equipo, la mas probable primero.
    pub addresses: Vec<String>,
    pub invites: Vec<InviteDto>,
    pub devices: Vec<DeviceDto>,
    pub notices: Vec<NoticeDto>,
}

/// Movil de un musico (spec 077).
#[derive(Debug, Clone, Serialize)]
pub struct DeviceDto {
    pub id: u32,
    pub bus: u8,
    /// "phone", "tablet" o "computer".
    pub kind: &'static str,
    pub connected: bool,
    pub paused: bool,
    pub master: bool,
    /// Tope de sus envios en dB; `null` = sin tope.
    pub ceiling: Option<f32>,
}

/// Evento para el frontend. JSON: `{ "kind": "fader", "id": "ch1", ... }`.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum MixerEventDto {
    Fader {
        id: String,
        fader: f32,
        db: Option<f32>,
    },
    Mute {
        id: String,
        muted: bool,
    },
    Name {
        id: String,
        name: String,
    },
    Color {
        id: String,
        color: u8,
    },
    Pan {
        id: String,
        pan: f32,
    },
    Solo {
        id: String,
        on: bool,
    },
    /// `id` es el bus impar del par.
    Link {
        id: String,
        linked: bool,
    },
    Gain {
        id: String,
        gain: f32,
    },
    Phantom {
        id: String,
        on: bool,
    },
    Send {
        id: String,
        bus: u8,
        level: f32,
        db: Option<f32>,
    },
    Tap {
        id: String,
        bus: u8,
        tap: u8,
    },
    FxSend {
        id: String,
        fx: u8,
        level: f32,
        db: Option<f32>,
    },
    FxTap {
        id: String,
        fx: u8,
        tap: u8,
    },
    FxType {
        fx: u8,
        effect: u8,
    },
    FxParam {
        fx: u8,
        param: u8,
        value: ParamValueDto,
    },
    InsertSlot {
        id: String,
        slot: u8,
    },
    InsertOn {
        id: String,
        on: bool,
    },
}

impl MixerEventDto {
    pub fn from_event(event: &MixerEvent) -> Self {
        match *event {
            MixerEvent::FaderChanged { channel, fader } => Self::Fader {
                id: strip_id(channel),
                fader: fader.value(),
                db: finite_db(fader),
            },
            MixerEvent::MuteChanged { channel, mute } => Self::Mute {
                id: strip_id(channel),
                muted: mute.is_muted(),
            },
            MixerEvent::NameChanged { channel, ref name } => Self::Name {
                id: strip_id(channel),
                name: name.as_str().to_owned(),
            },
            MixerEvent::ColorChanged { channel, color } => Self::Color {
                id: strip_id(channel),
                color: color.index(),
            },
            MixerEvent::PanChanged { channel, pan } => Self::Pan {
                id: strip_id(channel),
                pan: pan.value(),
            },
            MixerEvent::SoloChanged { channel, on } => Self::Solo {
                id: strip_id(channel),
                on,
            },
            MixerEvent::StereoLinkChanged { channel, linked } => Self::Link {
                id: strip_id(channel),
                linked,
            },
            MixerEvent::GainChanged { channel, gain } => Self::Gain {
                id: strip_id(channel),
                gain: gain.db(),
            },
            MixerEvent::PhantomChanged { channel, on } => Self::Phantom {
                id: strip_id(channel),
                on,
            },
            MixerEvent::SendLevelChanged {
                channel,
                bus,
                level,
            } => Self::Send {
                id: strip_id(channel),
                bus: bus.number(),
                level: level.value(),
                db: finite_db(level),
            },
            MixerEvent::SendTapChanged { channel, bus, tap } => Self::Tap {
                id: strip_id(channel),
                bus: bus.number(),
                tap: tap.index(),
            },
            MixerEvent::FxSendLevelChanged { channel, fx, level } => Self::FxSend {
                id: strip_id(channel),
                fx: fx.number(),
                level: level.value(),
                db: finite_db(level),
            },
            MixerEvent::FxSendTapChanged { channel, fx, tap } => Self::FxTap {
                id: strip_id(channel),
                fx: fx.number(),
                tap: tap.index(),
            },
            MixerEvent::InsertSlotChanged { channel, slot } => Self::InsertSlot {
                id: strip_id(channel),
                slot: slot.index(),
            },
            MixerEvent::InsertOnChanged { channel, on } => Self::InsertOn {
                id: strip_id(channel),
                on,
            },
            MixerEvent::FxParamChanged { fx, param, value } => Self::FxParam {
                fx: fx.number(),
                param: param.number(),
                value: value.into(),
            },
            MixerEvent::FxTypeChanged { fx, effect } => Self::FxType {
                fx: fx.number(),
                effect: effect.index(),
            },
        }
    }
}

/// Envio de una tira a un efecto (spec 028).
#[derive(Debug, Clone, Serialize)]
pub struct FxSendDto {
    pub id: String,
    /// `1..=4`.
    pub fx: u8,
    pub level: f32,
    pub db: Option<f32>,
    pub tap: u8,
}

impl From<&FxSendState> for FxSendDto {
    fn from(send: &FxSendState) -> Self {
        Self {
            id: strip_id(send.channel),
            fx: send.fx.number(),
            level: send.level.value(),
            db: finite_db(send.level),
            tap: send.tap.index(),
        }
    }
}

/// Lo que tiene cargado un procesador (spec 036).
#[derive(Debug, Clone, Serialize)]
pub struct EffectDto {
    /// `1..=4`.
    pub fx: u8,
    /// Algoritmo, `0..=60`.
    pub effect: u8,
}

/// El valor de un parametro de efecto (spec 037).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "lowercase")]
pub enum ParamValueDto {
    /// Recorrido de un mando, 0..1.
    Level(f32),
    /// Opcion de una lista o de un interruptor.
    Choice(u8),
}

impl From<ParamValue> for ParamValueDto {
    fn from(value: ParamValue) -> Self {
        match value {
            ParamValue::Level(level) => Self::Level(level),
            ParamValue::Choice(choice) => Self::Choice(choice),
        }
    }
}

impl From<ParamValueDto> for ParamValue {
    /// El rango se comprueba en el caso de uso.
    fn from(value: ParamValueDto) -> Self {
        match value {
            ParamValueDto::Level(level) => Self::Level(level),
            ParamValueDto::Choice(choice) => Self::Choice(choice),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FxParamDto {
    /// `1..=64`.
    pub param: u8,
    pub value: ParamValueDto,
}

/// El insert de una tira (spec 029).
#[derive(Debug, Clone, Serialize)]
pub struct InsertDto {
    pub id: String,
    /// 0 ninguno; ver `InsertSlot`.
    pub slot: u8,
    pub on: bool,
}

/// JSON no tiene -inf: se manda `null`.
pub fn finite_db(fader: Fader) -> Option<f32> {
    let db = fader.to_db();
    db.is_finite().then_some(db)
}

/// Spec 132: la version instalada y, si la hay, la nueva.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDto {
    pub current: String,
    /// Falso en desarrollo o sin clave de firma: no se busca nada.
    pub enabled: bool,
    pub available: Option<String>,
}

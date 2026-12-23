//! DTOs serializables para el frontend. El dominio no conoce serde: la
//! conversion vive aqui. Los tipos TS equivalentes estan en `src/lib/types.ts`.

use serde::Serialize;
use xair_application::{ChannelSnapshot, MixerEvent};
use xair_domain::{ChannelId, ChannelKind, Fader, MixerInfo, Pan};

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

/// Identificador de tira en el frontend: `ch1`..`ch16`, `bus1`..`bus6` y `lr`. `None` si la
/// tira todavia no se muestra.
pub fn strip_id(channel: ChannelId) -> Option<String> {
    match channel.kind() {
        ChannelKind::Input(n) => Some(format!("ch{n}")),
        ChannelKind::Main => Some("lr".to_owned()),
        ChannelKind::Bus(n) => Some(format!("bus{n}")),
        ChannelKind::AuxReturn | ChannelKind::FxReturn(_) => None,
    }
}

pub fn parse_strip(id: &str) -> Result<ChannelId, String> {
    ChannelId::strips()
        .find(|c| strip_id(*c).as_deref() == Some(id))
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
    /// Bus enlazado con su pareja.
    pub linked: bool,
}

impl ChannelStateDto {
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
        }
    }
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
}

impl MixerEventDto {
    /// `None` si la tira no se muestra.
    pub fn from_event(event: &MixerEvent) -> Option<Self> {
        match *event {
            MixerEvent::FaderChanged { channel, fader } => Some(Self::Fader {
                id: strip_id(channel)?,
                fader: fader.value(),
                db: finite_db(fader),
            }),
            MixerEvent::MuteChanged { channel, mute } => Some(Self::Mute {
                id: strip_id(channel)?,
                muted: mute.is_muted(),
            }),
            MixerEvent::NameChanged { channel, ref name } => Some(Self::Name {
                id: strip_id(channel)?,
                name: name.as_str().to_owned(),
            }),
            MixerEvent::ColorChanged { channel, color } => Some(Self::Color {
                id: strip_id(channel)?,
                color: color.index(),
            }),
            MixerEvent::PanChanged { channel, pan } => Some(Self::Pan {
                id: strip_id(channel)?,
                pan: pan.value(),
            }),
            MixerEvent::SoloChanged { channel, on } => Some(Self::Solo {
                id: strip_id(channel)?,
                on,
            }),
            MixerEvent::BusLinkChanged { channel, linked } => Some(Self::Link {
                id: strip_id(channel)?,
                linked,
            }),
        }
    }
}

/// JSON no tiene -inf: se manda `null`.
pub fn finite_db(fader: Fader) -> Option<f32> {
    let db = fader.to_db();
    db.is_finite().then_some(db)
}

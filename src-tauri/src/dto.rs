//! DTOs serializables para el frontend. El dominio no conoce serde: la
//! conversion vive aqui. Los tipos TS equivalentes estan en `src/lib/types.ts`.

use serde::Serialize;
use xair_application::{ChannelSnapshot, MixerEvent};
use xair_domain::{ChannelId, ChannelKind, Fader, MixerInfo};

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

#[derive(Debug, Clone, Serialize)]
pub struct ChannelStateDto {
    pub channel: u8,
    /// Valor normalizado `0.0..=1.0`.
    pub fader: f32,
    /// dB; `None` (null en JSON) significa -inf.
    pub db: Option<f32>,
    pub muted: bool,
}

impl ChannelStateDto {
    pub fn new(channel: u8, snapshot: ChannelSnapshot) -> Self {
        Self {
            channel,
            fader: snapshot.fader.value(),
            db: finite_db(snapshot.fader),
            muted: snapshot.mute.is_muted(),
        }
    }
}

/// Evento para el frontend. JSON: `{ "kind": "fader", ... }` o
/// `{ "kind": "mute", ... }`.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum MixerEventDto {
    Fader {
        channel: u8,
        fader: f32,
        db: Option<f32>,
    },
    Mute {
        channel: u8,
        muted: bool,
    },
}

impl MixerEventDto {
    /// De momento solo se reenvian entradas 1..=16 (spec 002).
    pub fn from_event(event: &MixerEvent) -> Option<Self> {
        match *event {
            MixerEvent::FaderChanged { channel, fader } => Some(Self::Fader {
                channel: input_number(channel)?,
                fader: fader.value(),
                db: finite_db(fader),
            }),
            MixerEvent::MuteChanged { channel, mute } => Some(Self::Mute {
                channel: input_number(channel)?,
                muted: mute.is_muted(),
            }),
        }
    }
}

fn input_number(channel: ChannelId) -> Option<u8> {
    match channel.kind() {
        ChannelKind::Input(n) => Some(n),
        ChannelKind::AuxReturn | ChannelKind::FxReturn(_) => None,
    }
}

/// JSON no tiene -inf: se manda `null`.
pub fn finite_db(fader: Fader) -> Option<f32> {
    let db = fader.to_db();
    db.is_finite().then_some(db)
}

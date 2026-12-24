//! Capa de aplicacion: puertos (traits) y casos de uso.
//!
//! Reglas: depende solo de `xair-domain`. Nada de OSC, tokio ni sockets.
//! Los adaptadores (`infra-*`) implementan los puertos; la futura capa Tauri
//! solo construye y llama casos de uso.

pub mod access;
mod error;
pub mod fx;
pub mod inserts;
pub mod mixes;
pub mod observed;
pub mod ports;
pub mod use_cases;

pub use access::{Grant, MusicianMix, Nudge, StripLabel};
pub use error::AppError;
pub use fx::{FxRack, FxSendState, FxSends};
pub use inserts::{InsertState, Inserts};
pub use mixes::{Link, LinkMode, Links, MixSource, TechnicianMix};
pub use observed::Observed;
pub use ports::{DiscoveryPort, MixerEvent, MixerPort, PortError};
pub use use_cases::{
    ChannelSnapshot, ClearSolos, DiscoverMixers, FindMixer, GetChannelState, GetSends, GetStrips,
    NextMixerEvent, Preamp, SendState, SetChannelColor, SetChannelFader, SetChannelName,
    SetChannelPan, SetGain, SetPhantom, SetSendLevel, SetSendTap, SetSolo, SetStereoLink,
    ToggleMute,
};

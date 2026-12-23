//! Capa de aplicacion: puertos (traits) y casos de uso.
//!
//! Reglas: depende solo de `xair-domain`. Nada de OSC, tokio ni sockets.
//! Los adaptadores (`infra-*`) implementan los puertos; la futura capa Tauri
//! solo construye y llama casos de uso.

mod desk;
mod error;
pub mod ports;
pub mod use_cases;

pub use desk::{Applied, ApplyDesk, CompareDesk, DeskReading, ReadDesk};
pub use error::AppError;
pub use ports::{DiscoveryPort, MixerEvent, MixerPort, PortError};
pub use use_cases::{
    ChannelSnapshot, ClearSolos, DeleteSnapshot, DiscoverMixers, FindMixer, GetChannelState,
    GetCurrentSnapshot, GetParams, GetSends, GetSnapshots, GetStrips, LoadSnapshot, NextMeters,
    NextMixerEvent, Preamp, RenameSnapshot, SaveSnapshot, SendState, SetChannelColor,
    SetChannelFader, SetChannelName, SetChannelPan, SetGain, SetParam, SetPhantom, SetSendLevel,
    SetSendTap, SetSolo, Snapshot, ToggleMute, WatchMeters,
};

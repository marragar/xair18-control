//! Capa de aplicacion: puertos (traits) y casos de uso.
//!
//! Reglas: depende solo de `xair-domain`. Nada de OSC, tokio ni sockets.
//! Los adaptadores (`infra-*`) implementan los puertos; la futura capa Tauri
//! solo construye y llama casos de uso.

pub mod access;
mod desk;
mod error;
mod feedback;
pub mod fx;
mod gain_assist;
mod groups;
pub mod inserts;
mod journal;
mod macros;
pub mod mixes;
pub mod observed;
pub mod ports;
pub mod room;
mod surround;
mod use_cases;

pub use access::{Grant, MusicianMix, Nudge, StripLabel};
pub use desk::{Applied, ApplyDesk, CompareDesk, DeskReading, ReadDesk};
pub use error::AppError;
pub use feedback::{Cut, CutOutcome, FeedbackCut, FeedbackWatch, Refusal};
pub use fx::{FxRack, FxSendState, FxSends};
pub use gain_assist::{Assisted, AssistedGain};
pub use groups::{Group, GroupedMix, Groups, Leader, Linked};
pub use inserts::{InsertState, Inserts};
pub use journal::{Author, Journal, Record, Touched};
pub use macros::{Done, Level, Macros, Ran, Step};
pub use mixes::{Link, LinkMode, Links, MixSource, TechnicianMix};
pub use observed::Observed;
pub use ports::{DiscoveryPort, MixerEvent, MixerPort, PortError};
pub use room::{MasterEq, RoomEq};
pub use surround::{Speakers, Surround, SurroundState};
pub use use_cases::{
    AnalyzeStrip, ChannelSnapshot, ClearSolos, DeleteSnapshot, DiscoverMixers, FindMixer,
    GetChannelState, GetCurrentSnapshot, GetParams, GetRecallScope, GetRoutes, GetSends,
    GetSnapshots, GetStrips, LoadSnapshot, NextMeters, NextMixerEvent, Preamp, RenameSnapshot,
    SaveSnapshot, ScopeEdit, SendState, SetChannelColor, SetChannelFader, SetChannelName,
    SetChannelPan, SetGain, SetParam, SetPhantom, SetRecallScope, SetRoute, SetSendLevel,
    SetSendTap, SetSolo, SetStereoLink, Snapshot, ToggleMute, WatchMeters,
};

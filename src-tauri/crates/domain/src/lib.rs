//! Dominio puro del mezclador Behringer X Air.
//!
//! Reglas: sin dependencias externas, sin E/S, sin OSC, sin async.
//! Todo lo que aqui se modela debe estar documentado en `docs/knowledge`.

mod channel;
mod color;
mod desk;
mod effect;
mod error;
mod fader;
mod feedback;
mod gain;
mod meter;
mod mixer;
mod mute;
mod name;
mod pan;
mod param;
mod room;
mod routing;
mod scope;
mod send;
mod snapshot;
mod surround;

pub use channel::{ChannelId, ChannelKind, BUSES, FX_RETURNS, INPUT_CHANNELS};
pub use color::{ChannelColor, CHANNEL_COLORS};
pub use desk::{Change, Control, ControlValue, Desk, DeskGroup};
pub use effect::{EffectType, FxParam, ParamValue, EFFECT_TYPES};
pub use error::DomainError;
pub use fader::Fader;
pub use feedback::{rta_frequency, FeedbackDetector, Howl};
pub use gain::{Gain, GainAdvice};
pub use meter::{MeterBlock, MeterFrame, MeterLevel, MeterPoint, MeterReading};
pub use mixer::MixerInfo;
pub use mute::Mute;
pub use name::{ChannelName, CHANNEL_NAME_MAX_CHARS};
pub use pan::Pan;
pub use param::{EqBand, GeqBand, Param, ParamBlock, Scale, Setting};
pub use room::{room_proposal, RoomProposal, TargetCurve};
pub use routing::{Output, OutputKind, Route};
pub use scope::{Coverage, RecallScope, ScopeItem, ScopePreset, SCOPE_FLAGS};
pub use send::{BusId, FxId, InsertSlot, SendTap};
pub use snapshot::{SnapshotId, SnapshotName, SNAPSHOTS, SNAPSHOT_NAME_MAX_CHARS};
pub use surround::Depth;

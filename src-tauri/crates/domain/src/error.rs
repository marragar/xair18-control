use std::fmt;

/// Errores de validacion del dominio.
#[derive(Debug, Clone, PartialEq)]
pub enum DomainError {
    /// Numero de canal fuera de rango para su tipo.
    ChannelOutOfRange {
        kind: &'static str,
        number: u8,
        max: u8,
    },
    /// Valor de fader fuera de `0.0..=1.0` o NaN.
    InvalidFaderValue(f32),
    /// Valor en dB no representable (NaN).
    InvalidDecibels(f32),
    /// Nombre de canal demasiado largo.
    ChannelNameTooLong { len: usize, max: usize },
    /// Nombre de canal con caracteres de control.
    ChannelNameInvalidChars,
    /// Color fuera de la tabla de la mesa.
    ColorOutOfRange(u8),
    /// Panorama fuera de `0.0..=1.0` o NaN.
    InvalidPan(f32),
    /// Ganancia de preamp fuera de `-12..=60` dB o NaN.
    InvalidGain(f32),
    /// Punto de envio que la mesa no tiene.
    SendTapOutOfRange(u8),
    /// Valor de un parametro fuera de su rango o NaN.
    InvalidParam(f32),
    /// Hueco de escena que la mesa no tiene.
    SnapshotOutOfRange(u8),
    /// Nombre de escena demasiado largo o con caracteres de control.
    InvalidSnapshotName,
    /// Algoritmo de efecto que la mesa no tiene.
    EffectTypeOutOfRange(u8),
    /// Parametro de efecto fuera de `1..=64`.
    FxParamOutOfRange(u8),
    /// Hueco de insert que la mesa no tiene.
    InsertSlotOutOfRange(u8),
    /// Salida que la mesa no tiene.
    OutputOutOfRange(u8),
    /// Senal que esa salida no puede llevar.
    SourceOutOfRange(u8),
    /// Valor de mando fuera de `0.0..=1.0` o NaN.
    ParamValueOutOfRange(f32),
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ChannelOutOfRange { kind, number, max } => {
                write!(f, "{kind} channel {number} out of range 1..={max}")
            }
            Self::InvalidFaderValue(v) => write!(f, "fader value {v} out of range 0.0..=1.0"),
            Self::InvalidDecibels(v) => write!(f, "invalid decibel value {v}"),
            Self::ChannelNameTooLong { len, max } => {
                write!(f, "channel name has {len} chars, max is {max}")
            }
            Self::ChannelNameInvalidChars => write!(f, "channel name contains control characters"),
            Self::ColorOutOfRange(c) => write!(f, "color {c} out of range"),
            Self::InvalidPan(v) => write!(f, "pan value {v} out of range 0.0..=1.0"),
            Self::SendTapOutOfRange(t) => write!(f, "send tap {t} out of range 0..=5"),
            Self::InvalidParam(v) => write!(f, "parameter value {v} out of range"),
            Self::SnapshotOutOfRange(n) => write!(f, "snapshot {n} out of range 1..=64"),
            Self::InvalidSnapshotName => write!(f, "invalid snapshot name"),
            Self::EffectTypeOutOfRange(t) => write!(f, "effect type {t} out of range 0..=60"),
            Self::FxParamOutOfRange(p) => write!(f, "effect parameter {p} out of range 1..=64"),
            Self::ParamValueOutOfRange(v) => {
                write!(f, "parameter value {v} out of range 0.0..=1.0")
            }
            Self::InsertSlotOutOfRange(s) => write!(f, "insert slot {s} out of range 0..=8"),
            Self::OutputOutOfRange(n) => write!(f, "output {n} does not exist"),
            Self::SourceOutOfRange(s) => write!(f, "source {s} is not available on this output"),
            Self::InvalidGain(v) => write!(f, "preamp gain {v} dB out of range -12..=60"),
        }
    }
}

impl std::error::Error for DomainError {}

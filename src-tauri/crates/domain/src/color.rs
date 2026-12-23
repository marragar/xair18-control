//! Color de una tira: indice de la tabla de la mesa (spec 012).
//! Ver `docs/knowledge/protocol/channel-processing.md`.

use crate::DomainError;

/// Numero de colores de la tabla de la mesa.
pub const CHANNEL_COLORS: u8 = 16;

/// Color de tira, garantizado en `0..=15`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct ChannelColor(u8);

impl ChannelColor {
    pub fn new(index: u8) -> Result<Self, DomainError> {
        if index < CHANNEL_COLORS {
            Ok(Self(index))
        } else {
            Err(DomainError::ColorOutOfRange(index))
        }
    }

    pub const fn index(self) -> u8 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_sixteen_colors() {
        assert!(ChannelColor::new(0).is_ok());
        assert_eq!(ChannelColor::new(15).map(ChannelColor::index), Ok(15));
        assert!(ChannelColor::new(16).is_err());
    }
}

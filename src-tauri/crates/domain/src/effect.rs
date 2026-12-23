use crate::DomainError;

/// Numero de algoritmos que puede cargar un procesador de efectos.
/// Ver `docs/knowledge/protocol/effects.md`.
pub const EFFECT_TYPES: u8 = 61;

/// El algoritmo cargado en un procesador, por su numero en la mesa. Los nombres
/// son cosa de la interfaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct EffectType(u8);

impl EffectType {
    pub fn new(index: u8) -> Result<Self, DomainError> {
        if index < EFFECT_TYPES {
            Ok(Self(index))
        } else {
            Err(DomainError::EffectTypeOutOfRange(index))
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
    fn effect_type_is_validated() {
        assert!(EffectType::new(0).is_ok());
        assert!(EffectType::new(60).is_ok());
        assert!(EffectType::new(61).is_err());
    }
}

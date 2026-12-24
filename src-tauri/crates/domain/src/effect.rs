use crate::DomainError;

/// Numero de algoritmos que puede cargar un procesador de efectos.
/// Ver `docs/knowledge/protocol/effects.md`.
pub const EFFECT_TYPES: u8 = 61;

/// Parametros de cada algoritmo, en el orden de la mesa. Los dobles cuentan los
/// dos juegos. Sin verificar con hardware.
const PARAM_COUNTS: [u8; EFFECT_TYPES as usize] = [
    12, 10, 16, 16, 16, 12, 10, 13, 10, 9, // reverbs
    12, 15, 15, 11, 12, 12, 7, 14, 8, 9, 10, // delays y modulacion
    12, 12, 12, 12, 12, 13, // combinados y delay modulado
    64, 32, 64, 32, 6, 6, 11, 22, 9, 18, // EQ y de-essers
    6, 8, 29, 58, 7, 14, 14, 5, 10, 6, 12, // dinamica
    18, 9, 14, 7, 7, 8, 8, // color
    18, 9, 20, 10, 12, 6, // amplis y tono
];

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

    pub const fn param_count(self) -> u8 {
        PARAM_COUNTS[self.0 as usize]
    }
}

/// Numero de un parametro dentro de un procesador: `/fx/N/par/01..64`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FxParam(u8);

impl FxParam {
    pub const MAX: u8 = 64;

    pub fn new(number: u8) -> Result<Self, DomainError> {
        if (1..=Self::MAX).contains(&number) {
            Ok(Self(number))
        } else {
            Err(DomainError::FxParamOutOfRange(number))
        }
    }

    pub const fn number(self) -> u8 {
        self.0
    }
}

/// Valor de un parametro tal como lo guarda la mesa. Que significa (rango,
/// unidades, nombres) depende del algoritmo y es cosa de la interfaz.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParamValue {
    /// Recorrido de un mando, 0..1.
    Level(f32),
    /// Opcion de una lista o de un interruptor.
    Choice(u8),
}

impl ParamValue {
    pub fn level(value: f32) -> Result<Self, DomainError> {
        if (0.0..=1.0).contains(&value) {
            Ok(Self::Level(value))
        } else {
            Err(DomainError::ParamValueOutOfRange(value))
        }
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

    #[test]
    fn params_are_validated() {
        assert!(FxParam::new(0).is_err());
        assert!(FxParam::new(64).is_ok());
        assert!(FxParam::new(65).is_err());
        assert!(ParamValue::level(1.0).is_ok());
        assert!(ParamValue::level(1.1).is_err());
        assert!(ParamValue::level(f32::NAN).is_err());
    }

    #[test]
    fn every_effect_fits_in_the_param_slots() {
        for i in 0..EFFECT_TYPES {
            let count = EffectType(i).param_count();
            assert!((1..=FxParam::MAX).contains(&count), "{i}");
        }
    }
}

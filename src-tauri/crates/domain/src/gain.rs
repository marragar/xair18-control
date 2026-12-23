//! Ganancia de preamp (spec 015): -12..+60 dB en pasos de 0,5 dB.
//! Ver `docs/knowledge/protocol/channel-processing.md`.

use crate::DomainError;

const MIN_DB: f32 = -12.0;
const MAX_DB: f32 = 60.0;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Gain(f32);

impl Gain {
    /// Redondea al paso de la mesa. Fuera de rango o NaN es error: con la
    /// ganancia no se recorta en silencio.
    pub fn from_db(db: f32) -> Result<Self, DomainError> {
        if (MIN_DB..=MAX_DB).contains(&db) {
            Ok(Self((db * 2.0).round() / 2.0))
        } else {
            Err(DomainError::InvalidGain(db))
        }
    }

    /// Desde el valor normalizado `0.0..=1.0` que viaja por OSC (lineal).
    pub fn from_value(value: f32) -> Result<Self, DomainError> {
        Self::from_db(MIN_DB + value * (MAX_DB - MIN_DB))
    }

    pub const fn db(self) -> f32 {
        self.0
    }

    pub fn value(self) -> f32 {
        (self.0 - MIN_DB) / (MAX_DB - MIN_DB)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_read_from_the_mixer_is_twenty_db() {
        // Comprobado en Mixing Station: 0.4444 = +20 dB.
        assert_eq!(Gain::from_value(0.4444).map(Gain::db), Ok(20.0));
    }

    #[test]
    fn rounds_to_half_db_and_round_trips() {
        assert_eq!(Gain::from_db(10.3).map(Gain::db), Ok(10.5));
        for db in [-12.0, 0.0, 20.5, 60.0] {
            let gain = Gain::from_db(db).and_then(|g| Gain::from_value(g.value()));
            assert_eq!(gain.map(Gain::db), Ok(db));
        }
    }

    #[test]
    fn out_of_range_is_an_error() {
        assert!(Gain::from_db(-12.5).is_err());
        assert!(Gain::from_db(60.5).is_err());
        assert!(Gain::from_db(f32::NAN).is_err());
    }
}

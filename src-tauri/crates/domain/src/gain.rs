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

/// Spec 078: donde se quiere dejar el pico de un canal en la prueba de sonido.
const TARGET_PEAK_DB: f32 = -12.0;
/// Por debajo no es alguien tocando: subir por ese nivel seria subir ruido.
const SIGNAL_DB: f32 = -50.0;
/// Lo que se corrige de una vez como mucho; despues se vuelve a medir.
const MAX_STEP_DB: f32 = 12.0;
/// Desviaciones menores no merecen un cambio.
const CLOSE_DB: f32 = 2.0;

/// Que hacer con la ganancia de un canal segun el pico medido.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GainAdvice {
    NoSignal,
    Fine,
    /// dB que hay que sumar.
    Change(f32),
    /// Habria que moverla, pero ya esta en el tope de su recorrido.
    AtLimit,
}

impl Gain {
    /// `peak_db` es el pico medido con esta ganancia.
    pub fn advise(self, peak_db: f32) -> GainAdvice {
        if peak_db.is_nan() || peak_db < SIGNAL_DB {
            return GainAdvice::NoSignal;
        }
        let wanted = (TARGET_PEAK_DB - peak_db)
            .round()
            .clamp(-MAX_STEP_DB, MAX_STEP_DB);
        if wanted.abs() < CLOSE_DB {
            return GainAdvice::Fine;
        }
        let delta = (self.0 + wanted).clamp(MIN_DB, MAX_DB) - self.0;
        if delta == 0.0 {
            GainAdvice::AtLimit
        } else {
            GainAdvice::Change(delta)
        }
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
    fn advice_aims_at_minus_twelve() {
        let gain = Gain(20.0);
        assert_eq!(gain.advise(-20.0), GainAdvice::Change(8.0));
        assert_eq!(gain.advise(-4.0), GainAdvice::Change(-8.0));
        assert_eq!(gain.advise(-13.0), GainAdvice::Fine);
        assert_eq!(gain.advise(-10.6), GainAdvice::Fine);
    }

    #[test]
    fn advice_is_careful_with_noise_and_the_ends() {
        assert_eq!(Gain(20.0).advise(-70.0), GainAdvice::NoSignal);
        assert_eq!(Gain(20.0).advise(f32::NAN), GainAdvice::NoSignal);
        assert_eq!(Gain(20.0).advise(-45.0), GainAdvice::Change(12.0));
        assert_eq!(Gain(55.0).advise(-30.0), GainAdvice::Change(5.0));
        assert_eq!(Gain(60.0).advise(-30.0), GainAdvice::AtLimit);
        assert_eq!(Gain(-12.0).advise(0.0), GainAdvice::AtLimit);
    }

    #[test]
    fn out_of_range_is_an_error() {
        assert!(Gain::from_db(-12.5).is_err());
        assert!(Gain::from_db(60.5).is_err());
        assert!(Gain::from_db(f32::NAN).is_err());
    }
}

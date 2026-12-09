//! Posicion de fader y su curva de conversion a dB.
//!
//! Curva lineal a tramos usada por X32/X Air (ver
//! `docs/knowledge/protocol/fader-curve.md`):
//!
//! | dB            | valor normalizado |
//! |---------------|-------------------|
//! | -inf, -90..-60 | 0.0 .. 0.0625    |
//! | -60 .. -30    | 0.0625 .. 0.25    |
//! | -30 .. -10    | 0.25 .. 0.5       |
//! | -10 .. +10    | 0.5 .. 1.0        |
//!
//! `0.0` se interpreta como -inf dB; el primer tramo es lineal desde -90 dB.

use std::fmt;

use crate::DomainError;

/// dB por debajo de los cuales el fader se considera en `0.0` (-inf).
const FLOOR_DB: f32 = -90.0;
/// dB maximos del fader.
const MAX_DB: f32 = 10.0;

/// Posicion normalizada del fader, garantizada en `0.0..=1.0`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Fader(f32);

impl Fader {
    /// Fader abajo del todo (-inf dB).
    pub const MIN: Self = Self(0.0);
    /// Fader arriba del todo (+10 dB).
    pub const MAX: Self = Self(1.0);
    /// Ganancia unitaria (0 dB).
    pub const UNITY: Self = Self(0.75);

    /// Crea un fader a partir de un valor normalizado. Rechaza NaN y valores
    /// fuera de `0.0..=1.0`.
    pub fn new(value: f32) -> Result<Self, DomainError> {
        if (0.0..=1.0).contains(&value) {
            Ok(Self(value))
        } else {
            Err(DomainError::InvalidFaderValue(value))
        }
    }

    /// Valor normalizado `0.0..=1.0` (el que viaja por OSC).
    pub const fn value(self) -> f32 {
        self.0
    }

    /// Convierte a dB. Devuelve `f32::NEG_INFINITY` para `0.0`.
    pub fn to_db(self) -> f32 {
        let f = self.0;
        if f <= 0.0 {
            f32::NEG_INFINITY
        } else if f < 0.0625 {
            f * 480.0 - 90.0
        } else if f < 0.25 {
            f * 160.0 - 70.0
        } else if f < 0.5 {
            f * 80.0 - 50.0
        } else {
            f * 40.0 - 30.0
        }
    }

    /// Crea un fader a partir de dB. Valores `<= -90` (incluido -inf) dan
    /// `0.0`; valores `> +10` se recortan a `1.0`. NaN es error.
    pub fn from_db(db: f32) -> Result<Self, DomainError> {
        if db.is_nan() {
            return Err(DomainError::InvalidDecibels(db));
        }
        let f = if db <= FLOOR_DB {
            0.0
        } else if db < -60.0 {
            (db + 90.0) / 480.0
        } else if db < -30.0 {
            (db + 70.0) / 160.0
        } else if db < -10.0 {
            (db + 50.0) / 80.0
        } else if db < MAX_DB {
            (db + 30.0) / 40.0
        } else {
            1.0
        };
        Ok(Self(f.clamp(0.0, 1.0)))
    }
}

impl fmt::Display for Fader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let db = self.to_db();
        if db.is_infinite() {
            write!(f, "-inf dB")
        } else {
            write!(f, "{db:.1} dB")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-4;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < EPS
    }

    #[test]
    fn new_rejects_out_of_range_and_nan() {
        assert!(Fader::new(-0.01).is_err());
        assert!(Fader::new(1.01).is_err());
        assert!(Fader::new(f32::NAN).is_err());
        assert!(Fader::new(0.0).is_ok());
        assert!(Fader::new(1.0).is_ok());
    }

    #[test]
    fn segment_boundaries_from_db() {
        let cases = [
            (-60.0, 0.0625),
            (-30.0, 0.25),
            (-10.0, 0.5),
            (0.0, 0.75),
            (10.0, 1.0),
        ];
        for (db, expected) in cases {
            let f = Fader::from_db(db).unwrap().value();
            assert!(close(f, expected), "{db} dB -> {f}, expected {expected}");
        }
    }

    #[test]
    fn segment_boundaries_to_db() {
        let cases = [
            (0.0625, -60.0),
            (0.25, -30.0),
            (0.5, -10.0),
            (0.75, 0.0),
            (1.0, 10.0),
        ];
        for (value, expected) in cases {
            let db = Fader::new(value).unwrap().to_db();
            assert!(
                close(db, expected),
                "{value} -> {db} dB, expected {expected}"
            );
        }
    }

    #[test]
    fn zero_is_minus_infinity_and_back() {
        assert_eq!(Fader::MIN.to_db(), f32::NEG_INFINITY);
        assert_eq!(Fader::from_db(f32::NEG_INFINITY).unwrap(), Fader::MIN);
        assert_eq!(Fader::from_db(-90.0).unwrap(), Fader::MIN);
        assert_eq!(Fader::from_db(-200.0).unwrap(), Fader::MIN);
    }

    #[test]
    fn above_max_is_clamped() {
        assert_eq!(Fader::from_db(10.5).unwrap(), Fader::MAX);
        assert_eq!(Fader::from_db(f32::INFINITY).unwrap(), Fader::MAX);
    }

    #[test]
    fn nan_db_is_error() {
        assert!(Fader::from_db(f32::NAN).is_err());
    }

    #[test]
    fn round_trip_value_db_value() {
        for i in 1..=1000_u16 {
            let value = f32::from(i) / 1000.0;
            let back = Fader::from_db(Fader::new(value).unwrap().to_db())
                .unwrap()
                .value();
            assert!(close(value, back), "{value} -> {back}");
        }
    }

    #[test]
    fn round_trip_db_value_db() {
        // -89.0 ..= +10.0 en pasos de 0.1 dB.
        for i in 0..=990_u16 {
            let db = -89.0 + f32::from(i) * 0.1;
            let back = Fader::from_db(db).unwrap().to_db();
            assert!((db - back).abs() < 1e-3, "{db} -> {back}");
        }
    }

    #[test]
    fn curve_is_monotonic() {
        let mut previous = f32::NEG_INFINITY;
        for i in 0..=1000_u16 {
            let db = Fader::new(f32::from(i) / 1000.0).unwrap().to_db();
            assert!(db >= previous);
            previous = db;
        }
    }

    #[test]
    fn unity_is_zero_db() {
        assert!(close(Fader::UNITY.to_db(), 0.0));
        assert_eq!(Fader::UNITY.to_string(), "0.0 dB");
        assert_eq!(Fader::MIN.to_string(), "-inf dB");
    }
}

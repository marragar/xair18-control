//! Panorama de una tira (spec 013): 0 = izquierda, 0.5 = centro, 1 = derecha.
//! Ver `docs/knowledge/protocol/channel-processing.md`.

use crate::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Pan(f32);

impl Pan {
    pub const CENTER: Self = Self(0.5);

    /// Rechaza NaN y valores fuera de `0.0..=1.0`.
    pub fn new(value: f32) -> Result<Self, DomainError> {
        if (0.0..=1.0).contains(&value) {
            Ok(Self(value))
        } else {
            Err(DomainError::InvalidPan(value))
        }
    }

    pub const fn value(self) -> f32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_is_validated() {
        assert!(Pan::new(0.0).is_ok());
        assert!(Pan::new(1.0).is_ok());
        assert!(Pan::new(-0.1).is_err());
        assert!(Pan::new(1.1).is_err());
        assert!(Pan::new(f32::NAN).is_err());
    }
}

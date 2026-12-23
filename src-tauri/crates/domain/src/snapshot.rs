use std::fmt;

use crate::DomainError;

/// Huecos de escenas de la mesa.
pub const SNAPSHOTS: u8 = 64;
pub const SNAPSHOT_NAME_MAX_CHARS: usize = 31;

/// Uno de los huecos de escenas, `1..=64`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SnapshotId(u8);

impl SnapshotId {
    pub fn new(number: u8) -> Result<Self, DomainError> {
        if (1..=SNAPSHOTS).contains(&number) {
            Ok(Self(number))
        } else {
            Err(DomainError::SnapshotOutOfRange(number))
        }
    }

    pub fn all() -> impl Iterator<Item = Self> {
        (1..=SNAPSHOTS).map(Self)
    }

    pub const fn number(self) -> u8 {
        self.0
    }
}

/// Nombre de una escena. Vacio si el hueco no se ha usado.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct SnapshotName(String);

impl SnapshotName {
    pub fn new(name: impl Into<String>) -> Result<Self, DomainError> {
        let name = name.into();
        if name.chars().count() > SNAPSHOT_NAME_MAX_CHARS || name.chars().any(char::is_control) {
            return Err(DomainError::InvalidSnapshotName);
        }
        Ok(Self(name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.trim().is_empty()
    }
}

impl fmt::Display for SnapshotName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_64_slots() {
        assert_eq!(SnapshotId::all().count(), 64);
        assert!(SnapshotId::new(64).is_ok());
        for bad in [0, 65] {
            let error = Err(DomainError::SnapshotOutOfRange(bad));
            assert_eq!(SnapshotId::new(bad), error);
        }
    }

    #[test]
    fn names_are_limited() {
        assert!(SnapshotName::new("ñ".repeat(31)).is_ok());
        assert!(SnapshotName::new("a".repeat(32)).is_err());
        assert!(SnapshotName::new("a\nb").is_err());
        assert!(SnapshotName::new("  ").is_ok_and(|n| n.is_empty()));
    }
}

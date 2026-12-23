use crate::{ChannelId, DomainError, BUSES, FX_RETURNS};

/// Uno de los 6 buses como destino de un envio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BusId(u8);

impl BusId {
    pub fn new(number: u8) -> Result<Self, DomainError> {
        if (1..=BUSES).contains(&number) {
            Ok(Self(number))
        } else {
            Err(DomainError::ChannelOutOfRange {
                kind: "bus",
                number,
                max: BUSES,
            })
        }
    }

    pub const fn number(self) -> u8 {
        self.0
    }

    /// La tira del propio bus.
    pub fn channel(self) -> Result<ChannelId, DomainError> {
        ChannelId::bus(self.0)
    }
}

/// Uno de los 4 procesadores de efectos, como destino de un envio (spec 028).
/// Aparte de [`BusId`] a proposito: lo que se puede hacer con un bus (enlazar,
/// copiar, darselo a un musico) no vale para un efecto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FxId(u8);

impl FxId {
    pub fn new(number: u8) -> Result<Self, DomainError> {
        if (1..=FX_RETURNS).contains(&number) {
            Ok(Self(number))
        } else {
            Err(DomainError::ChannelOutOfRange {
                kind: "fx",
                number,
                max: FX_RETURNS,
            })
        }
    }

    pub const fn number(self) -> u8 {
        self.0
    }

    /// Los cuatro, en orden.
    pub fn all() -> impl Iterator<Item = Self> {
        (1..=FX_RETURNS).map(Self)
    }
}

/// De que punto del canal sale la senal de un envio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SendTap {
    Input,
    PreEq,
    PostEq,
    PreFader,
    #[default]
    PostFader,
    Group,
}

impl SendTap {
    /// En el orden que usa la mesa.
    pub const ALL: [Self; 6] = [
        Self::Input,
        Self::PreEq,
        Self::PostEq,
        Self::PreFader,
        Self::PostFader,
        Self::Group,
    ];

    pub fn from_index(index: u8) -> Result<Self, DomainError> {
        Self::ALL
            .get(usize::from(index))
            .copied()
            .ok_or(DomainError::SendTapOutOfRange(index))
    }

    pub fn index(self) -> u8 {
        self as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bus_is_validated() {
        assert!(BusId::new(0).is_err());
        assert!(BusId::new(6).is_ok());
        assert!(BusId::new(7).is_err());
    }

    #[test]
    fn fx_is_validated() {
        assert!(FxId::new(0).is_err());
        assert!(FxId::new(4).is_ok());
        assert!(FxId::new(5).is_err());
        assert_eq!(FxId::all().count(), 4);
    }

    #[test]
    fn tap_index_round_trips() {
        for (index, tap) in (0..).zip(SendTap::ALL) {
            assert_eq!(tap.index(), index);
            assert_eq!(SendTap::from_index(index).unwrap(), tap);
        }
        assert!(SendTap::from_index(6).is_err());
    }
}

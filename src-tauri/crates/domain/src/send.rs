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

/// Que hueco de efecto lleva insertado una tira (spec 029): 0 ninguno y, en
/// canales y buses, 1..8 = FX1 A, FX1 B ... FX4 B; en el master, 1..4 = FX 1..4
/// entero. Cuantos admite cada tira lo dice [`ChannelId::insert_slots`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct InsertSlot(u8);

impl InsertSlot {
    pub const NONE: Self = Self(0);
    pub const MAX: u8 = 2 * FX_RETURNS;

    pub fn new(index: u8) -> Result<Self, DomainError> {
        if index <= Self::MAX {
            Ok(Self(index))
        } else {
            Err(DomainError::InsertSlotOutOfRange(index))
        }
    }

    pub const fn index(self) -> u8 {
        self.0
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

    /// Si la senal sale antes del fader. Un envio de grupo sigue al fader.
    pub const fn before_fader(self) -> bool {
        matches!(
            self,
            Self::Input | Self::PreEq | Self::PostEq | Self::PreFader
        )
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
    fn insert_slot_is_validated() {
        assert_eq!(InsertSlot::new(0).unwrap(), InsertSlot::NONE);
        assert!(InsertSlot::new(8).is_ok());
        assert!(InsertSlot::new(9).is_err());
        assert_eq!(ChannelId::input(1).unwrap().insert_slots(), 8);
        assert_eq!(ChannelId::main().insert_slots(), 4);
        assert_eq!(ChannelId::aux_return().insert_slots(), 0);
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

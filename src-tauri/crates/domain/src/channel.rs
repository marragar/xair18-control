use std::fmt;

use crate::{DomainError, FxId};

/// Numero de canales de entrada mono del X Air 18.
pub const INPUT_CHANNELS: u8 = 16;
/// Numero de retornos de efectos del X Air 18.
pub const FX_RETURNS: u8 = 4;
/// Numero de buses (salidas de monitores) del X Air 18.
pub const BUSES: u8 = 6;

/// Tipo de canal. Solo se obtiene a traves de [`ChannelId::kind`], por lo que
/// los numeros que contiene ya estan validados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ChannelKind {
    /// Entrada 1..=16.
    Input(u8),
    /// Entrada auxiliar estereo (17/18).
    AuxReturn,
    /// Retorno de efectos 1..=4.
    FxReturn(u8),
    /// Master L/R.
    Main,
    /// Bus 1..=6.
    Bus(u8),
}

/// Identificador validado de un canal del mezclador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ChannelId(ChannelKind);

impl ChannelId {
    /// Canal de entrada `1..=16`.
    pub fn input(number: u8) -> Result<Self, DomainError> {
        if (1..=INPUT_CHANNELS).contains(&number) {
            Ok(Self(ChannelKind::Input(number)))
        } else {
            Err(DomainError::ChannelOutOfRange {
                kind: "input",
                number,
                max: INPUT_CHANNELS,
            })
        }
    }

    /// Entrada auxiliar estereo.
    pub const fn aux_return() -> Self {
        Self(ChannelKind::AuxReturn)
    }

    /// Retorno de efectos `1..=4`.
    pub fn fx_return(number: u8) -> Result<Self, DomainError> {
        if (1..=FX_RETURNS).contains(&number) {
            Ok(Self(ChannelKind::FxReturn(number)))
        } else {
            Err(DomainError::ChannelOutOfRange {
                kind: "fx return",
                number,
                max: FX_RETURNS,
            })
        }
    }

    /// Master L/R.
    pub const fn main() -> Self {
        Self(ChannelKind::Main)
    }

    /// Bus `1..=6`.
    pub fn bus(number: u8) -> Result<Self, DomainError> {
        if (1..=BUSES).contains(&number) {
            Ok(Self(ChannelKind::Bus(number)))
        } else {
            Err(DomainError::ChannelOutOfRange {
                kind: "bus",
                number,
                max: BUSES,
            })
        }
    }

    /// Las tiras que la app muestra, en orden.
    pub fn strips() -> impl Iterator<Item = Self> {
        (1..=INPUT_CHANNELS)
            .map(|n| Self(ChannelKind::Input(n)))
            .chain([Self::aux_return()])
            .chain((1..=FX_RETURNS).map(|n| Self(ChannelKind::FxReturn(n))))
            .chain((1..=BUSES).map(|n| Self(ChannelKind::Bus(n))))
            .chain([Self::main()])
    }

    pub const fn is_input(self) -> bool {
        matches!(self.0, ChannelKind::Input(_))
    }

    /// El paneo del master queda fuera (spec 017).
    pub const fn has_pan(self) -> bool {
        !matches!(self.0, ChannelKind::Main)
    }

    /// El numero de previo que le toca a la tira por defecto. Solo las entradas
    /// tienen preamp de micro.
    pub const fn preamp(self) -> Option<u8> {
        match self.0 {
            ChannelKind::Input(n) => Some(n),
            _ => None,
        }
    }

    pub const fn kind(self) -> ChannelKind {
        self.0
    }

    /// Entradas, aux in y retornos de efectos mandan senal a los buses.
    pub const fn has_sends(self) -> bool {
        matches!(
            self.0,
            ChannelKind::Input(_) | ChannelKind::AuxReturn | ChannelKind::FxReturn(_)
        )
    }

    /// Entradas y aux in mandan a los efectos. Los retornos no: un efecto
    /// alimentandose a si mismo se acopla (spec 028).
    pub const fn has_fx_sends(self) -> bool {
        matches!(self.0, ChannelKind::Input(_) | ChannelKind::AuxReturn)
    }

    /// El procesador cuyo retorno es esta tira.
    pub fn effect(self) -> Option<FxId> {
        match self.0 {
            ChannelKind::FxReturn(n) => FxId::new(n).ok(),
            _ => None,
        }
    }

    /// La pareja estereo (impar, par) a la que pertenece la tira (spec 058):
    /// entradas 1-2 ... 15-16 y buses 1-2, 3-4, 5-6.
    pub const fn stereo_pair(self) -> Option<(Self, Self)> {
        match self.0 {
            ChannelKind::Input(n) => {
                let odd = n - (1 - n % 2);
                Some((
                    Self(ChannelKind::Input(odd)),
                    Self(ChannelKind::Input(odd + 1)),
                ))
            }
            ChannelKind::Bus(n) => {
                let odd = n - (1 - n % 2);
                Some((Self(ChannelKind::Bus(odd)), Self(ChannelKind::Bus(odd + 1))))
            }
            _ => None,
        }
    }

    /// Cuantos huecos de efecto se le pueden insertar (spec 029): un lado de
    /// un procesador en canales y buses, uno entero en el master. Aux in y
    /// retornos no tienen insert.
    pub const fn insert_slots(self) -> u8 {
        match self.0 {
            ChannelKind::Input(_) | ChannelKind::Bus(_) => 2 * FX_RETURNS,
            ChannelKind::Main => FX_RETURNS,
            ChannelKind::AuxReturn | ChannelKind::FxReturn(_) => 0,
        }
    }

    /// Si la app ofrece solo en esta tira (spec 014). De momento las entradas:
    /// es lo unico cuya numeracion en la mesa esta comprobada.
    pub const fn has_solo(self) -> bool {
        matches!(self.0, ChannelKind::Input(_))
    }
}

impl fmt::Display for ChannelId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            ChannelKind::Input(n) => write!(f, "Ch {n:02}"),
            ChannelKind::AuxReturn => write!(f, "Aux"),
            ChannelKind::FxReturn(n) => write!(f, "FX {n}"),
            ChannelKind::Main => write!(f, "LR"),
            ChannelKind::Bus(n) => write!(f, "Bus {n}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_range_is_validated() {
        assert!(ChannelId::input(0).is_err());
        assert!(ChannelId::input(1).is_ok());
        assert!(ChannelId::input(16).is_ok());
        assert!(ChannelId::input(17).is_err());
    }

    #[test]
    fn fx_return_range_is_validated() {
        assert!(ChannelId::fx_return(0).is_err());
        assert!(ChannelId::fx_return(4).is_ok());
        assert!(ChannelId::fx_return(5).is_err());
    }

    #[test]
    fn bus_range_is_validated() {
        assert!(ChannelId::bus(0).is_err());
        assert!(ChannelId::bus(6).is_ok());
        assert!(ChannelId::bus(7).is_err());
    }

    #[test]
    fn display_is_human_readable() {
        assert_eq!(ChannelId::input(3).unwrap().to_string(), "Ch 03");
        assert_eq!(ChannelId::aux_return().to_string(), "Aux");
        assert_eq!(ChannelId::fx_return(2).unwrap().to_string(), "FX 2");
    }

    #[test]
    fn stereo_pairs_are_odd_and_even() {
        let pair = |a, b| Some((ChannelId::input(a).unwrap(), ChannelId::input(b).unwrap()));
        assert_eq!(ChannelId::input(1).unwrap().stereo_pair(), pair(1, 2));
        assert_eq!(ChannelId::input(16).unwrap().stereo_pair(), pair(15, 16));
        assert_eq!(
            ChannelId::bus(4).unwrap().stereo_pair(),
            Some((ChannelId::bus(3).unwrap(), ChannelId::bus(4).unwrap()))
        );
        assert_eq!(ChannelId::main().stereo_pair(), None);
        assert_eq!(ChannelId::aux_return().stereo_pair(), None);
    }
}

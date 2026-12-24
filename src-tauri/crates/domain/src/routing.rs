//! Que sale por cada salida (specs 055 a 057). Cada salida elige entre una lista
//! de senales y la mesa la nombra por su indice; las listas estan en
//! `docs/knowledge/protocol/routing.md`.

use crate::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OutputKind {
    /// Las 6 salidas de linea.
    Aux,
    /// La pareja principal.
    Main,
    /// Los 16 canales Ultranet (P16) de monitores personales.
    P16,
    /// Los 18 envios al ordenador.
    Usb,
}

impl OutputKind {
    pub const ALL: [Self; 4] = [Self::Aux, Self::Main, Self::P16, Self::Usb];

    pub const fn count(self) -> u8 {
        match self {
            Self::Aux => 6,
            Self::Main => 1,
            Self::P16 => 16,
            Self::Usb => 18,
        }
    }

    /// Cuantas senales se le pueden poner.
    pub const fn sources(self) -> u8 {
        match self {
            // 16 canales, retorno aux L/R, 4 efectos L/R, 6 buses, 4 envios a
            // efectos, principal L/R y 18 USB.
            Self::Aux | Self::P16 => 56,
            // LR, monitor y los 9 pares USB.
            Self::Main => 11,
            // Lo mismo que una aux menos los USB.
            Self::Usb => 38,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Output {
    kind: OutputKind,
    number: u8,
}

impl Output {
    pub fn new(kind: OutputKind, number: u8) -> Result<Self, DomainError> {
        if (1..=kind.count()).contains(&number) {
            Ok(Self { kind, number })
        } else {
            Err(DomainError::OutputOutOfRange(number))
        }
    }

    pub fn all(kind: OutputKind) -> impl Iterator<Item = Self> {
        (1..=kind.count()).map(move |number| Self { kind, number })
    }

    pub const fn kind(self) -> OutputKind {
        self.kind
    }

    pub const fn number(self) -> u8 {
        self.number
    }
}

/// Una salida con la senal que lleva.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    output: Output,
    source: u8,
}

impl Route {
    pub fn new(output: Output, source: u8) -> Result<Self, DomainError> {
        if source < output.kind().sources() {
            Ok(Self { output, source })
        } else {
            Err(DomainError::SourceOutOfRange(source))
        }
    }

    pub const fn output(self) -> Output {
        self.output
    }

    /// Indice en la lista de su tipo de salida.
    pub const fn source(self) -> u8 {
        self.source
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outputs_and_sources_are_validated() {
        assert!(Output::new(OutputKind::Aux, 0).is_err());
        assert!(Output::new(OutputKind::Aux, 7).is_err());
        assert!(Output::new(OutputKind::Main, 2).is_err());
        let aux = Output::new(OutputKind::Aux, 6).unwrap();
        assert!(Route::new(aux, 55).is_ok());
        assert_eq!(Route::new(aux, 56), Err(DomainError::SourceOutOfRange(56)));
        // Al ordenador no se le puede devolver lo que manda.
        let usb = Output::new(OutputKind::Usb, 18).unwrap();
        assert!(Route::new(usb, 38).is_err());
    }
}

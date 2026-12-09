use std::fmt;

use xair_domain::DomainError;

use crate::PortError;

/// Error de un caso de uso.
#[derive(Debug, Clone, PartialEq)]
pub enum AppError {
    /// Entrada invalida segun las reglas del dominio.
    Domain(DomainError),
    /// Fallo del adaptador (red, timeout, protocolo).
    Port(PortError),
    /// Entrada invalida segun las reglas del caso de uso.
    InvalidInput(&'static str),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain(e) => write!(f, "{e}"),
            Self::Port(e) => write!(f, "{e}"),
            Self::InvalidInput(msg) => write!(f, "invalid input: {msg}"),
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Domain(e) => Some(e),
            Self::Port(e) => Some(e),
            Self::InvalidInput(_) => None,
        }
    }
}

impl From<DomainError> for AppError {
    fn from(e: DomainError) -> Self {
        Self::Domain(e)
    }
}

impl From<PortError> for AppError {
    fn from(e: PortError) -> Self {
        Self::Port(e)
    }
}

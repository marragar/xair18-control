use std::fmt;

use crate::DomainError;

/// Longitud maxima del nombre de canal en el X Air (pendiente de verificar,
/// ver `docs/knowledge/protocol/channel-addresses.md`).
pub const CHANNEL_NAME_MAX_CHARS: usize = 12;

/// Nombre de canal validado. Vacio = sin nombre.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ChannelName(String);

impl ChannelName {
    pub fn new(name: impl Into<String>) -> Result<Self, DomainError> {
        let name = name.into();
        let len = name.chars().count();
        if len > CHANNEL_NAME_MAX_CHARS {
            return Err(DomainError::ChannelNameTooLong {
                len,
                max: CHANNEL_NAME_MAX_CHARS,
            });
        }
        if name.chars().any(char::is_control) {
            return Err(DomainError::ChannelNameInvalidChars);
        }
        Ok(Self(name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ChannelName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_up_to_max_chars() {
        assert!(ChannelName::new("").is_ok());
        assert!(ChannelName::new("Kick In 1234").is_ok());
        assert!(ChannelName::new("Kick In 12345").is_err());
    }

    #[test]
    fn rejects_control_chars() {
        assert_eq!(
            ChannelName::new("Vox\n"),
            Err(DomainError::ChannelNameInvalidChars)
        );
    }
}

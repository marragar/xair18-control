/// Estado de mute de un canal.
///
/// Ojo: en OSC el mezclador expone `mix/on` (1 = suena = NO muteado). La
/// traduccion vive en `infra-osc`; aqui solo existe el concepto de mute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Mute {
    muted: bool,
}

impl Mute {
    pub const MUTED: Self = Self { muted: true };
    pub const UNMUTED: Self = Self { muted: false };

    pub const fn new(muted: bool) -> Self {
        Self { muted }
    }

    pub const fn is_muted(self) -> bool {
        self.muted
    }

    #[must_use]
    pub const fn toggled(self) -> Self {
        Self { muted: !self.muted }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_flips_state() {
        assert_eq!(Mute::MUTED.toggled(), Mute::UNMUTED);
        assert_eq!(Mute::UNMUTED.toggled(), Mute::MUTED);
        assert!(Mute::new(true).is_muted());
    }
}

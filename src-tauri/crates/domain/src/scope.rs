//! Que recupera una escena al cargarla (spec 045).

/// Marcas que tiene la mesa por escena, en este orden: ch1..16, aux 17-18,
/// fxreturn1..4, busmaster1..6, fxsendmaster1..4, main lr, dca1..4, fx1..4,
/// source, input, config, eq, dyn, bussend1..6, fxsend1..4, fader-pan, mute,
/// routing y console configuration.
pub const SCOPE_FLAGS: usize = 59;

const CONSOLE: usize = 58;
/// Las primeras marcas son de tiras; las demas, de bloques.
const STRIPS: usize = 36;
const BUS_MASTERS: std::ops::Range<usize> = 21..27;

/// Lo que se puede incluir o dejar fuera desde la app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScopeItem {
    Faders,
    Mutes,
    Sends,
    Eq,
    Dynamics,
    Effects,
    Routing,
    Preamp,
    Config,
    Monitors,
}

impl ScopeItem {
    pub const ALL: [Self; 10] = [
        Self::Faders,
        Self::Mutes,
        Self::Sends,
        Self::Eq,
        Self::Dynamics,
        Self::Effects,
        Self::Routing,
        Self::Preamp,
        Self::Config,
        Self::Monitors,
    ];

    /// Las marcas de la mesa que cubre.
    fn flags(self) -> std::ops::Range<usize> {
        match self {
            Self::Monitors => BUS_MASTERS,
            Self::Effects => 36..40,
            Self::Preamp => 40..42,
            Self::Config => 42..43,
            Self::Eq => 43..44,
            Self::Dynamics => 44..45,
            Self::Sends => 45..55,
            Self::Faders => 55..56,
            Self::Mutes => 56..57,
            Self::Routing => 57..58,
        }
    }
}

/// Cuanto de un [`ScopeItem`] se recupera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coverage {
    All,
    Part,
    Nothing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopePreset {
    Everything,
    KeepMonitors,
    LevelsOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecallScope([bool; SCOPE_FLAGS]);

impl RecallScope {
    pub const fn new(flags: [bool; SCOPE_FLAGS]) -> Self {
        Self(flags)
    }

    pub const fn flags(&self) -> &[bool; SCOPE_FLAGS] {
        &self.0
    }

    pub fn preset(preset: ScopePreset) -> Self {
        let mut scope = Self([true; SCOPE_FLAGS]);
        match preset {
            ScopePreset::Everything => {}
            ScopePreset::KeepMonitors => {
                for item in [
                    ScopeItem::Sends,
                    ScopeItem::Monitors,
                    ScopeItem::Routing,
                    ScopeItem::Preamp,
                ] {
                    scope.set(item, false);
                }
            }
            ScopePreset::LevelsOnly => {
                scope.0[STRIPS..].fill(false);
                scope.set(ScopeItem::Faders, true);
                scope.set(ScopeItem::Mutes, true);
            }
        }
        scope
    }

    pub fn coverage(&self, item: ScopeItem) -> Coverage {
        let on = item.flags().filter(|&i| self.0[i]).count();
        if on == 0 {
            Coverage::Nothing
        } else if on == item.flags().len() {
            Coverage::All
        } else {
            Coverage::Part
        }
    }

    pub fn set(&mut self, item: ScopeItem, on: bool) {
        self.0[item.flags()].fill(on);
    }

    /// Si hay algo fuera que ningun interruptor ensena: canales sueltos, DCA o
    /// los ajustes generales de la mesa.
    pub fn hidden_excluded(&self) -> bool {
        let strips = (0..STRIPS).filter(|i| !BUS_MASTERS.contains(i));
        strips.chain([CONSOLE]).any(|i| !self.0[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn off(scope: &RecallScope) -> Vec<usize> {
        (0..SCOPE_FLAGS).filter(|&i| !scope.flags()[i]).collect()
    }

    #[test]
    fn items_do_not_overlap_and_leave_only_strips_and_console_out() {
        let mut seen = [0; SCOPE_FLAGS];
        for item in ScopeItem::ALL {
            for i in item.flags() {
                seen[i] += 1;
            }
        }
        assert!(seen.iter().all(|&n| n <= 1));
        let uncovered = (0..SCOPE_FLAGS).filter(|&i| seen[i] == 0);
        // ch1..16, aux, 4 retornos; 4 masters de efectos, LR y 4 DCA; consola.
        let expected = (0..21).chain(27..36).chain([CONSOLE]);
        assert_eq!(uncovered.collect::<Vec<_>>(), expected.collect::<Vec<_>>());
    }

    #[test]
    fn a_switch_only_changes_its_own_flags() {
        let mut scope = RecallScope::preset(ScopePreset::Everything);
        scope.set(ScopeItem::Mutes, false);
        assert_eq!(off(&scope), [56]);
        assert_eq!(scope.coverage(ScopeItem::Mutes), Coverage::Nothing);
        assert_eq!(scope.coverage(ScopeItem::Faders), Coverage::All);
        assert!(!scope.hidden_excluded());
    }

    #[test]
    fn keeping_monitors_leaves_sends_and_bus_masters_alone() {
        let scope = RecallScope::preset(ScopePreset::KeepMonitors);
        let expected: Vec<_> = (21..27).chain(40..42).chain(45..55).chain([57]).collect();
        assert_eq!(off(&scope), expected);
        assert!(!scope.hidden_excluded());
    }

    #[test]
    fn levels_only_keeps_every_strip_fader_and_mute() {
        let scope = RecallScope::preset(ScopePreset::LevelsOnly);
        let expected: Vec<_> = (36..55).chain([57, 58]).collect();
        assert_eq!(off(&scope), expected);
        assert_eq!(scope.coverage(ScopeItem::Monitors), Coverage::All);
        // Los ajustes generales quedan fuera y se dice.
        assert!(scope.hidden_excluded());
    }

    #[test]
    fn one_flag_off_is_partial() {
        let mut flags = [true; SCOPE_FLAGS];
        flags[45] = false;
        let scope = RecallScope::new(flags);
        assert_eq!(scope.coverage(ScopeItem::Sends), Coverage::Part);
    }
}

//! Traduccion entre `ChannelId` y direcciones OSC del X Air.
//! Ver `docs/knowledge/protocol/channel-addresses.md`.

use xair_domain::{ChannelId, ChannelKind};

/// Parametro de tira soportado por el adaptador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChannelParam {
    /// `.../mix/fader`, float 0.0..=1.0.
    Fader,
    /// `.../mix/on`, int 0|1 (1 = suena = sin mute).
    On,
    /// `.../config/name`, string.
    Name,
    /// `.../config/color`, int 0..=15.
    Color,
    /// `.../mix/pan`, float 0.0..=1.0 (0.5 = centro).
    Pan,
}

impl ChannelParam {
    const ALL: [Self; 5] = [Self::Fader, Self::On, Self::Name, Self::Color, Self::Pan];

    const fn suffix(self) -> &'static str {
        match self {
            Self::Fader => "/mix/fader",
            Self::On => "/mix/on",
            Self::Name => "/config/name",
            Self::Color => "/config/color",
            Self::Pan => "/mix/pan",
        }
    }
}

fn prefix(channel: ChannelId) -> String {
    match channel.kind() {
        ChannelKind::Input(n) => format!("/ch/{n:02}"),
        ChannelKind::AuxReturn => "/rtn/aux".to_owned(),
        ChannelKind::FxReturn(n) => format!("/rtn/{n}"),
    }
}

fn parse_prefix(prefix: &str) -> Option<ChannelId> {
    if let Some(n) = prefix.strip_prefix("/ch/") {
        if n.len() != 2 {
            return None;
        }
        ChannelId::input(n.parse().ok()?).ok()
    } else if prefix == "/rtn/aux" {
        Some(ChannelId::aux_return())
    } else {
        ChannelId::fx_return(prefix.strip_prefix("/rtn/")?.parse().ok()?).ok()
    }
}

pub(crate) fn of(channel: ChannelId, param: ChannelParam) -> String {
    format!("{}{}", prefix(channel), param.suffix())
}

/// Interpreta una direccion entrante. `None` si no es un parametro de tira
/// que soportemos.
pub(crate) fn parse(addr: &str) -> Option<(ChannelId, ChannelParam)> {
    ChannelParam::ALL.into_iter().find_map(|param| {
        let prefix = addr.strip_suffix(param.suffix())?;
        Some((parse_prefix(prefix)?, param))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_input_with_two_digits() {
        let ch = ChannelId::input(1).unwrap();
        assert_eq!(of(ch, ChannelParam::Fader), "/ch/01/mix/fader");
        assert_eq!(of(ch, ChannelParam::Name), "/ch/01/config/name");
        let last = ChannelId::input(16).unwrap();
        assert_eq!(of(last, ChannelParam::Color), "/ch/16/config/color");
    }

    #[test]
    fn formats_returns() {
        let aux = ChannelId::aux_return();
        assert_eq!(of(aux, ChannelParam::Fader), "/rtn/aux/mix/fader");
        let fx = ChannelId::fx_return(3).unwrap();
        assert_eq!(of(fx, ChannelParam::On), "/rtn/3/mix/on");
    }

    #[test]
    fn parse_round_trips() {
        let channels = [
            ChannelId::input(1).unwrap(),
            ChannelId::input(12).unwrap(),
            ChannelId::aux_return(),
            ChannelId::fx_return(4).unwrap(),
        ];
        for ch in channels {
            for param in ChannelParam::ALL {
                assert_eq!(parse(&of(ch, param)), Some((ch, param)));
            }
        }
    }

    #[test]
    fn parse_rejects_unknown() {
        assert_eq!(parse("/ch/1/mix/fader"), None);
        assert_eq!(parse("/ch/17/mix/fader"), None);
        assert_eq!(parse("/rtn/5/mix/on"), None);
        assert_eq!(parse("/ch/01/config/insrc"), None);
        assert_eq!(parse("/xinfo"), None);
    }
}

//! Traduccion entre `ChannelId` y direcciones OSC del X Air.
//! Ver `docs/knowledge/protocol/channel-addresses.md`.

use xair_domain::{ChannelId, ChannelKind};

/// Parametro de canal soportado por el adaptador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChannelParam {
    /// `.../mix/fader`, float 0.0..=1.0.
    Fader,
    /// `.../mix/on`, int 0|1 (1 = suena = sin mute).
    On,
}

const FADER_SUFFIX: &str = "/mix/fader";
const ON_SUFFIX: &str = "/mix/on";

fn prefix(channel: ChannelId) -> String {
    match channel.kind() {
        ChannelKind::Input(n) => format!("/ch/{n:02}"),
        ChannelKind::AuxReturn => "/rtn/aux".to_owned(),
        ChannelKind::FxReturn(n) => format!("/rtn/{n}"),
    }
}

pub(crate) fn fader(channel: ChannelId) -> String {
    format!("{}{FADER_SUFFIX}", prefix(channel))
}

pub(crate) fn on(channel: ChannelId) -> String {
    format!("{}{ON_SUFFIX}", prefix(channel))
}

/// Interpreta una direccion entrante. `None` si no es un parametro de canal
/// que soportemos.
pub(crate) fn parse(addr: &str) -> Option<(ChannelId, ChannelParam)> {
    let (prefix, param) = if let Some(p) = addr.strip_suffix(FADER_SUFFIX) {
        (p, ChannelParam::Fader)
    } else {
        (addr.strip_suffix(ON_SUFFIX)?, ChannelParam::On)
    };

    let channel = if let Some(n) = prefix.strip_prefix("/ch/") {
        if n.len() != 2 {
            return None;
        }
        ChannelId::input(n.parse().ok()?).ok()?
    } else if prefix == "/rtn/aux" {
        ChannelId::aux_return()
    } else {
        let n = prefix.strip_prefix("/rtn/")?;
        ChannelId::fx_return(n.parse().ok()?).ok()?
    };

    Some((channel, param))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_input_with_two_digits() {
        let ch = ChannelId::input(1).unwrap();
        assert_eq!(fader(ch), "/ch/01/mix/fader");
        assert_eq!(on(ch), "/ch/01/mix/on");
        assert_eq!(fader(ChannelId::input(16).unwrap()), "/ch/16/mix/fader");
    }

    #[test]
    fn formats_returns() {
        assert_eq!(fader(ChannelId::aux_return()), "/rtn/aux/mix/fader");
        assert_eq!(on(ChannelId::fx_return(3).unwrap()), "/rtn/3/mix/on");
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
            assert_eq!(parse(&fader(ch)), Some((ch, ChannelParam::Fader)));
            assert_eq!(parse(&on(ch)), Some((ch, ChannelParam::On)));
        }
    }

    #[test]
    fn parse_rejects_unknown() {
        assert_eq!(parse("/ch/1/mix/fader"), None);
        assert_eq!(parse("/ch/17/mix/fader"), None);
        assert_eq!(parse("/rtn/5/mix/on"), None);
        assert_eq!(parse("/lr/mix/fader"), None);
        assert_eq!(parse("/ch/01/config/name"), None);
        assert_eq!(parse("/xinfo"), None);
    }
}

//! Traduccion entre `ChannelId` y direcciones OSC del X Air.
//! Ver `docs/knowledge/protocol/channel-addresses.md`.

use xair_domain::{
    BusId, ChannelId, ChannelKind, FxId, FxParam, GeqBand, Output, OutputKind, Param, SnapshotId,
    BUSES,
};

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
        ChannelKind::Main => "/lr".to_owned(),
        ChannelKind::Bus(n) => format!("/bus/{n}"),
    }
}

fn parse_prefix(prefix: &str) -> Option<ChannelId> {
    if let Some(n) = prefix.strip_prefix("/ch/") {
        if n.len() != 2 {
            return None;
        }
        ChannelId::input(n.parse().ok()?).ok()
    } else if prefix == "/lr" {
        Some(ChannelId::main())
    } else if let Some(n) = prefix.strip_prefix("/bus/") {
        ChannelId::bus(n.parse().ok()?).ok()
    } else if prefix == "/rtn/aux" {
        Some(ChannelId::aux_return())
    } else {
        ChannelId::fx_return(prefix.strip_prefix("/rtn/")?.parse().ok()?).ok()
    }
}

/// Parametro de un envio a bus: `level` o `tap`.
pub(crate) fn send(channel: ChannelId, bus: BusId, param: &str) -> String {
    format!("{}/mix/{:02}/{param}", prefix(channel), bus.number())
}

/// Parametro de un envio a efecto: en la mesa siguen a los de los buses, del
/// 07 al 10.
pub(crate) fn fx_send(channel: ChannelId, fx: FxId, param: &str) -> String {
    format!("{}/mix/{:02}/{param}", prefix(channel), BUSES + fx.number())
}

pub(crate) fn parse_fx_send(addr: &str) -> Option<(ChannelId, FxId, &str)> {
    let (rest, param) = addr.rsplit_once('/')?;
    let (strip, number) = rest.rsplit_once("/mix/")?;
    if number.len() != 2 {
        return None;
    }
    let channel = parse_prefix(strip).filter(|c| c.has_fx_sends())?;
    let fx = number.parse::<u8>().ok()?.checked_sub(BUSES)?;
    Some((channel, FxId::new(fx).ok()?, param))
}

/// El algoritmo cargado en un procesador de efectos.
pub(crate) fn effect_type(fx: FxId) -> String {
    format!("/fx/{}/type", fx.number())
}

pub(crate) fn parse_effect_type(addr: &str) -> Option<FxId> {
    let number = addr.strip_prefix("/fx/")?.strip_suffix("/type")?;
    FxId::new(number.parse().ok()?).ok()
}

/// Un parametro del algoritmo cargado en un procesador.
pub(crate) fn effect_param(fx: FxId, param: FxParam) -> String {
    format!("/fx/{}/par/{:02}", fx.number(), param.number())
}

pub(crate) fn parse_effect_param(addr: &str) -> Option<(FxId, FxParam)> {
    let (fx, param) = addr.strip_prefix("/fx/")?.split_once("/par/")?;
    if param.len() != 2 {
        return None;
    }
    let fx = FxId::new(fx.parse().ok()?).ok()?;
    Some((fx, FxParam::new(param.parse().ok()?).ok()?))
}

/// El insert de una tira: `param` es `sel` o `on`.
pub(crate) fn insert(channel: ChannelId, param: &str) -> String {
    format!("{}/insert/{param}", prefix(channel))
}

pub(crate) fn parse_insert(addr: &str) -> Option<(ChannelId, &str)> {
    let (strip, param) = addr.rsplit_once("/insert/")?;
    let channel = parse_prefix(strip).filter(|c| c.insert_slots() > 0)?;
    Some((channel, param))
}

/// Los envios 07..10 son a efectos ([`parse_fx_send`]) y aqui no se reconocen.
pub(crate) fn parse_send(addr: &str) -> Option<(ChannelId, BusId, &str)> {
    let (rest, param) = addr.rsplit_once('/')?;
    let (strip, number) = rest.rsplit_once("/mix/")?;
    if number.len() != 2 {
        return None;
    }
    let channel = parse_prefix(strip).filter(|c| c.has_sends())?;
    Some((channel, BusId::new(number.parse().ok()?).ok()?, param))
}

/// Las 31 bandas del grafico, de grave a agudo.
const GEQ_SUFFIXES: [&str; GeqBand::COUNT as usize] = [
    "/geq/20",
    "/geq/25",
    "/geq/31.5",
    "/geq/40",
    "/geq/50",
    "/geq/63",
    "/geq/80",
    "/geq/100",
    "/geq/125",
    "/geq/160",
    "/geq/200",
    "/geq/250",
    "/geq/315",
    "/geq/400",
    "/geq/500",
    "/geq/630",
    "/geq/800",
    "/geq/1k",
    "/geq/1k25",
    "/geq/1k6",
    "/geq/2k",
    "/geq/2k5",
    "/geq/3k15",
    "/geq/4k",
    "/geq/5k",
    "/geq/6k3",
    "/geq/8k",
    "/geq/10k",
    "/geq/12k5",
    "/geq/16k",
    "/geq/20k",
];

/// Lo que va detras de la tira en la direccion de un parametro de procesado.
const fn param_suffix(param: Param) -> &'static str {
    match param {
        Param::UsbInput => "/preamp/rtnsw",
        Param::LowCutOn => "/preamp/hpon",
        Param::LowCutFrequency => "/preamp/hpf",
        Param::UsbTrim => "/preamp/rtntrim",
        Param::PolarityInverted => "/preamp/invert",
        Param::GateOn => "/gate/on",
        Param::GateMode => "/gate/mode",
        Param::GateThreshold => "/gate/thr",
        Param::GateRange => "/gate/range",
        Param::GateAttack => "/gate/attack",
        Param::GateHold => "/gate/hold",
        Param::GateRelease => "/gate/release",
        Param::GateKeySource => "/gate/keysrc",
        Param::GateFilterOn => "/gate/filter/on",
        Param::GateFilterType => "/gate/filter/type",
        Param::GateFilterFrequency => "/gate/filter/f",
        Param::CompOn => "/dyn/on",
        Param::CompMode => "/dyn/mode",
        Param::CompDetector => "/dyn/det",
        Param::CompEnvelope => "/dyn/env",
        Param::CompThreshold => "/dyn/thr",
        Param::CompRatio => "/dyn/ratio",
        Param::CompKnee => "/dyn/knee",
        Param::CompMakeup => "/dyn/mgain",
        Param::CompAttack => "/dyn/attack",
        Param::CompHold => "/dyn/hold",
        Param::CompRelease => "/dyn/release",
        Param::CompAuto => "/dyn/auto",
        Param::CompMix => "/dyn/mix",
        Param::CompKeySource => "/dyn/keysrc",
        Param::CompFilterOn => "/dyn/filter/on",
        Param::CompFilterType => "/dyn/filter/type",
        Param::CompFilterFrequency => "/dyn/filter/f",
        Param::EqOn => "/eq/on",
        Param::EqType(band) => match band.number() {
            1 => "/eq/1/type",
            2 => "/eq/2/type",
            3 => "/eq/3/type",
            4 => "/eq/4/type",
            5 => "/eq/5/type",
            _ => "/eq/6/type",
        },
        Param::EqFrequency(band) => match band.number() {
            1 => "/eq/1/f",
            2 => "/eq/2/f",
            3 => "/eq/3/f",
            4 => "/eq/4/f",
            5 => "/eq/5/f",
            _ => "/eq/6/f",
        },
        Param::EqGain(band) => match band.number() {
            1 => "/eq/1/g",
            2 => "/eq/2/g",
            3 => "/eq/3/g",
            4 => "/eq/4/g",
            5 => "/eq/5/g",
            _ => "/eq/6/g",
        },
        Param::EqQ(band) => match band.number() {
            1 => "/eq/1/q",
            2 => "/eq/2/q",
            3 => "/eq/3/q",
            4 => "/eq/4/q",
            5 => "/eq/5/q",
            _ => "/eq/6/q",
        },
        Param::EqMode => "/eq/mode",
        Param::GeqGain(band) => GEQ_SUFFIXES[(band.number() - 1) as usize],
        Param::AutomixGroup => "/automix/group",
        Param::AutomixWeight => "/automix/weight",
        // No cuelga de ninguna tira: ver `param`.
        Param::AutomixOn => AUTOMIX_ON,
    }
}

/// El interruptor del grupo X. La app lo trata como un parametro del LR.
const AUTOMIX_ON: &str = "/config/amixenable/X";

pub(crate) fn param(channel: ChannelId, param: Param) -> String {
    if param == Param::AutomixOn {
        return AUTOMIX_ON.to_owned();
    }
    format!("{}{}", prefix(channel), param_suffix(param))
}

pub(crate) fn parse_param(addr: &str) -> Option<(ChannelId, Param)> {
    if addr == AUTOMIX_ON {
        return Some((ChannelId::main(), Param::AutomixOn));
    }
    // "/ch/01/preamp/hpf": la tira son los dos primeros tramos, salvo en el LR.
    let segments = if addr.starts_with("/lr/") { 1 } else { 2 };
    let end = addr.match_indices('/').nth(segments)?.0;
    let (strip, suffix) = addr.split_at(end);
    let channel = parse_prefix(strip)?;
    Param::all(channel)
        .into_iter()
        .find(|p| param_suffix(*p) == suffix)
        .map(|p| (channel, p))
}

/// Que senal analiza el espectro.
pub(crate) const RTA_SOURCE: &str = "/-stat/rta/source";

/// El numero de una tira en [`RTA_SOURCE`]. Solo estan comprobadas (por otros) las
/// entradas; detras van aux, retornos, buses, los cuatro envios a efectos y LR.
pub(crate) fn rta_source(channel: ChannelId) -> i32 {
    match channel.kind() {
        ChannelKind::Input(n) => i32::from(n) - 1,
        ChannelKind::AuxReturn => 16,
        ChannelKind::FxReturn(n) => 16 + i32::from(n),
        ChannelKind::Bus(n) => 20 + i32::from(n),
        ChannelKind::Main => 31,
    }
}

const SOLO_PREFIX: &str = "/-stat/solosw/";
/// Indices de solo que se apagan al quitar todos. La mesa numera las entradas
/// del 01 al 16; el resto de la numeracion esta sin confirmar y apagar de mas
/// no tiene efecto.
pub(crate) const SOLO_SWITCHES: u8 = 50;

pub(crate) fn solo_switch(number: u8) -> String {
    format!("{SOLO_PREFIX}{number:02}")
}

/// Direccion del solo de una tira, si la app lo ofrece.
pub(crate) fn solo(channel: ChannelId) -> Option<String> {
    match channel.kind() {
        ChannelKind::Input(n) => Some(solo_switch(n)),
        ChannelKind::AuxReturn
        | ChannelKind::FxReturn(_)
        | ChannelKind::Main
        | ChannelKind::Bus(_) => None,
    }
}

pub(crate) fn parse_solo(addr: &str) -> Option<ChannelId> {
    let n = addr.strip_prefix(SOLO_PREFIX)?;
    ChannelId::input(n.parse().ok()?).ok()
}

const CHANNEL_LINK_PREFIX: &str = "/config/chlink/";
const BUS_LINK_PREFIX: &str = "/config/buslink/";

/// Enlace de la pareja a la que pertenece `channel`.
pub(crate) fn stereo_link(channel: ChannelId) -> Option<String> {
    let (odd, _) = channel.stereo_pair()?;
    let (prefix, n) = match odd.kind() {
        ChannelKind::Input(n) => (CHANNEL_LINK_PREFIX, n),
        ChannelKind::Bus(n) => (BUS_LINK_PREFIX, n),
        _ => return None,
    };
    Some(format!("{prefix}{n}-{}", n + 1))
}

/// La tira impar de la pareja cuyo enlace es `addr`.
pub(crate) fn parse_stereo_link(addr: &str) -> Option<ChannelId> {
    let channel = if let Some(pair) = addr.strip_prefix(CHANNEL_LINK_PREFIX) {
        ChannelId::input(pair.split_once('-')?.0.parse().ok()?).ok()?
    } else {
        let pair = addr.strip_prefix(BUS_LINK_PREFIX)?;
        ChannelId::bus(pair.split_once('-')?.0.parse().ok()?).ok()?
    };
    // Solo las parejas que existen: nada de "2-3".
    (stereo_link(channel)? == addr).then_some(channel)
}

const ROUTING_PREFIX: &str = "/routing/";

pub(crate) fn route(output: Output) -> String {
    match output.kind() {
        OutputKind::Aux => format!("{ROUTING_PREFIX}aux/{:02}/src", output.number()),
        OutputKind::P16 => format!("{ROUTING_PREFIX}p16/{:02}/src", output.number()),
        OutputKind::Usb => format!("{ROUTING_PREFIX}usb/{:02}/src", output.number()),
        // Sin `/src`: es la que contesto la mesa real.
        OutputKind::Main => format!("{ROUTING_PREFIX}main/{:02}", output.number()),
    }
}

pub(crate) fn parse_route(addr: &str) -> Option<Output> {
    if !addr.starts_with(ROUTING_PREFIX) {
        return None;
    }
    OutputKind::ALL
        .into_iter()
        .flat_map(Output::all)
        .find(|&output| route(output) == addr)
}

const SNAPSHOT_PREFIX: &str = "/-snap/";
/// Ultima escena cargada o guardada.
pub(crate) const SNAPSHOT_INDEX: &str = "/-snap/index";
pub(crate) const SNAPSHOT_LOAD: &str = "/-snap/load";
pub(crate) const SNAPSHOT_SAVE: &str = "/-snap/save";
pub(crate) const SNAPSHOT_DELETE: &str = "/-snap/delete";
/// Nombre que tendra lo proximo que se guarde.
pub(crate) const SNAPSHOT_NEXT_NAME: &str = "/-snap/name";

pub(crate) fn snapshot_name(id: SnapshotId) -> String {
    format!("{SNAPSHOT_PREFIX}{:02}/name", id.number())
}

pub(crate) fn snapshot_scope(id: SnapshotId) -> String {
    format!("{SNAPSHOT_PREFIX}{:02}/scope", id.number())
}

pub(crate) fn parse_snapshot_name(addr: &str) -> Option<SnapshotId> {
    let n = addr.strip_prefix(SNAPSHOT_PREFIX)?.strip_suffix("/name")?;
    SnapshotId::new(n.parse().ok()?).ok()
}

const HEADAMP_PREFIX: &str = "/headamp/";

/// Fuente analogica de una entrada.
pub(crate) fn input_source(channel: ChannelId) -> Option<String> {
    channel.preamp()?;
    Some(format!("{}/config/insrc", prefix(channel)))
}

/// `/headamp/NN/{gain,phantom}` del previo de la entrada `channel`.
pub(crate) fn headamp(channel: ChannelId, param: &str) -> Option<String> {
    let n = channel.preamp()?;
    Some(format!("{HEADAMP_PREFIX}{n:02}/{param}"))
}

/// El canal del previo y el parametro (`gain` o `phantom`).
pub(crate) fn parse_headamp(addr: &str) -> Option<(ChannelId, &str)> {
    let (n, param) = addr.strip_prefix(HEADAMP_PREFIX)?.split_once('/')?;
    Some((ChannelId::input(n.parse().ok()?).ok()?, param))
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
        let main = ChannelId::main();
        assert_eq!(of(main, ChannelParam::Fader), "/lr/mix/fader");
    }

    #[test]
    fn parse_round_trips() {
        let channels = [
            ChannelId::input(1).unwrap(),
            ChannelId::input(12).unwrap(),
            ChannelId::aux_return(),
            ChannelId::fx_return(4).unwrap(),
            ChannelId::main(),
            ChannelId::bus(3).unwrap(),
        ];
        for ch in channels {
            for param in ChannelParam::ALL {
                assert_eq!(parse(&of(ch, param)), Some((ch, param)));
            }
        }
    }

    #[test]
    fn solo_switches_are_numbered_like_inputs() {
        let ch = ChannelId::input(7).unwrap();
        assert_eq!(solo(ch).as_deref(), Some("/-stat/solosw/07"));
        assert_eq!(parse_solo("/-stat/solosw/07"), Some(ch));
        assert_eq!(parse_solo("/-stat/solosw/17"), None);
        assert_eq!(solo(ChannelId::aux_return()), None);
    }

    #[test]
    fn buses_are_linked_in_pairs() {
        for (n, addr) in [(1, "1-2"), (2, "1-2"), (5, "5-6"), (6, "5-6")] {
            let link = stereo_link(ChannelId::bus(n).unwrap());
            assert_eq!(link, Some(format!("/config/buslink/{addr}")));
        }
        assert_eq!(
            parse_stereo_link("/config/buslink/3-4"),
            ChannelId::bus(3).ok()
        );
        assert_eq!(stereo_link(ChannelId::main()), None);
    }

    #[test]
    fn outputs_are_routed_by_their_number() {
        let aux = Output::new(OutputKind::Aux, 3).unwrap();
        let main = Output::new(OutputKind::Main, 1).unwrap();
        assert_eq!(route(aux), "/routing/aux/03/src");
        assert_eq!(route(main), "/routing/main/01");
        assert_eq!(parse_route("/routing/aux/03/src"), Some(aux));
        let p16 = Output::new(OutputKind::P16, 16).unwrap();
        assert_eq!(route(p16), "/routing/p16/16/src");
        assert_eq!(parse_route("/routing/p16/16/src"), Some(p16));
        let usb = Output::new(OutputKind::Usb, 1).unwrap();
        assert_eq!(route(usb), "/routing/usb/01/src");
        assert_eq!(parse_route("/routing/usb/01/src"), Some(usb));
        assert_eq!(parse_route("/routing/aux/07/src"), None);
        assert_eq!(parse_route("/routing/aux/03/pos"), None);
    }

    #[test]
    fn headamps_only_for_inputs() {
        let ch = ChannelId::input(3).unwrap();
        assert_eq!(headamp(ch, "gain").as_deref(), Some("/headamp/03/gain"));
        assert_eq!(input_source(ch).as_deref(), Some("/ch/03/config/insrc"));
        assert_eq!(param(ch, Param::UsbInput), "/ch/03/preamp/rtnsw");
        assert_eq!(parse_headamp("/headamp/03/phantom"), Some((ch, "phantom")));
        assert_eq!(parse_headamp("/headamp/17/gain"), None);
        assert_eq!(headamp(ChannelId::main(), "gain"), None);
    }

    #[test]
    fn parse_rejects_unknown() {
        assert_eq!(parse("/ch/1/mix/fader"), None);
        assert_eq!(parse("/ch/17/mix/fader"), None);
        assert_eq!(parse("/rtn/5/mix/on"), None);
        assert_eq!(parse("/ch/01/config/insrc"), None);
        assert_eq!(parse("/xinfo"), None);
    }

    #[test]
    fn each_strip_has_its_own_analyzer_source() {
        let mut sources: Vec<_> = ChannelId::strips().map(rta_source).collect();
        sources.sort_unstable();
        sources.dedup();
        assert_eq!(sources.len(), ChannelId::strips().count());
        assert_eq!(rta_source(ChannelId::input(1).unwrap()), 0);
        assert_eq!(rta_source(ChannelId::bus(6).unwrap()), 26);
        assert_eq!(rta_source(ChannelId::main()), 31);
    }

    #[test]
    fn param_addresses_round_trip() {
        let ch = ChannelId::input(3).unwrap();
        assert_eq!(param(ch, Param::LowCutFrequency), "/ch/03/preamp/hpf");
        for channel in ChannelId::strips() {
            for p in Param::all(channel) {
                assert_eq!(parse_param(&param(channel, p)), Some((channel, p)));
            }
        }
        let band = xair_domain::EqBand::ALL[3];
        assert_eq!(param(ch, Param::EqGain(band)), "/ch/03/eq/4/g");
        assert_eq!(parse_param("/ch/03/eq/5/g"), None);
        let main = ChannelId::main();
        let low = Param::GeqGain(GeqBand::all().next().unwrap());
        assert_eq!(param(main, low), "/lr/geq/20");
        assert_eq!(param(main, Param::EqMode), "/lr/eq/mode");
        assert_eq!(param(main, Param::AutomixOn), "/config/amixenable/X");
        assert_eq!(param(ch, Param::AutomixWeight), "/ch/03/automix/weight");
        let bus = ChannelId::bus(1).unwrap();
        assert_eq!(parse_param("/bus/1/geq/31.5").map(|(c, _)| c), Some(bus));
        assert_eq!(parse_param("/ch/03/geq/20"), None);
        assert_eq!(parse_param("/lr/preamp/hpf"), None);
        assert_eq!(parse_param("/ch/03/preamp"), None);
        assert_eq!(parse_param("/xinfo"), None);
    }

    #[test]
    fn snapshot_names_have_two_digits() {
        let id = SnapshotId::new(3).unwrap();
        assert_eq!(snapshot_name(id), "/-snap/03/name");
        assert_eq!(parse_snapshot_name("/-snap/03/name"), Some(id));
        assert_eq!(snapshot_scope(id), "/-snap/03/scope");
        for other in [
            SNAPSHOT_INDEX,
            SNAPSHOT_NEXT_NAME,
            "/-snap/65/name",
            "/-snap/03/scope",
        ] {
            assert_eq!(parse_snapshot_name(other), None);
        }
    }

    #[test]
    fn fx_send_addresses_follow_the_bus_ones() {
        let ch = ChannelId::input(3).unwrap();
        let fx = FxId::new(1).unwrap();
        assert_eq!(fx_send(ch, fx, "level"), "/ch/03/mix/07/level");
        assert_eq!(
            parse_fx_send("/ch/03/mix/07/level"),
            Some((ch, fx, "level"))
        );
        assert_eq!(
            parse_fx_send("/rtn/aux/mix/10/tap"),
            Some((ChannelId::aux_return(), FxId::new(4).unwrap(), "tap"))
        );
        // A un bus, fuera de rango o desde un retorno de efectos.
        assert_eq!(parse_fx_send("/ch/03/mix/06/level"), None);
        assert_eq!(parse_fx_send("/ch/03/mix/11/level"), None);
        assert_eq!(parse_fx_send("/rtn/1/mix/07/level"), None);
    }

    #[test]
    fn insert_addresses_round_trip() {
        for channel in ChannelId::strips().filter(|c| c.insert_slots() > 0) {
            let addr = insert(channel, "sel");
            assert_eq!(parse_insert(&addr), Some((channel, "sel")), "{addr}");
        }
        assert_eq!(parse_insert("/rtn/aux/insert/sel"), None);
        assert_eq!(parse_insert("/ch/01/mix/on"), None);
    }

    #[test]
    fn channel_links_use_the_odd_even_pair() {
        let Ok(channel) = ChannelId::input(4) else {
            panic!("valid channel");
        };
        assert_eq!(stereo_link(channel).as_deref(), Some("/config/chlink/3-4"));
        assert_eq!(
            parse_stereo_link("/config/chlink/15-16"),
            ChannelId::input(15).ok()
        );
        assert_eq!(parse_stereo_link("/config/chlink/2-3"), None);
    }

    #[test]
    fn effect_param_addresses_round_trip() {
        let (Ok(fx), Ok(param)) = (FxId::new(3), FxParam::new(7)) else {
            panic!("valid fx and param");
        };
        assert_eq!(effect_param(fx, param), "/fx/3/par/07");
        assert_eq!(parse_effect_param("/fx/3/par/07"), Some((fx, param)));
        assert_eq!(parse_effect_param("/fx/3/par/7"), None);
        assert_eq!(parse_effect_param("/fx/3/par/65"), None);
        assert_eq!(parse_effect_param("/fx/3/type"), None);
    }

    #[test]
    fn effect_type_addresses_round_trip() {
        let fx = FxId::new(2).unwrap();
        assert_eq!(effect_type(fx), "/fx/2/type");
        assert_eq!(parse_effect_type("/fx/2/type"), Some(fx));
        assert_eq!(parse_effect_type("/fx/5/type"), None);
        assert_eq!(parse_effect_type("/fx/2/par/01"), None);
    }

    #[test]
    fn send_addresses_round_trip() {
        let ch = ChannelId::input(3).unwrap();
        let bus = BusId::new(2).unwrap();
        assert_eq!(send(ch, bus, "level"), "/ch/03/mix/02/level");
        assert_eq!(parse_send("/ch/03/mix/02/level"), Some((ch, bus, "level")));
        assert_eq!(
            parse_send("/rtn/aux/mix/06/tap"),
            Some((ChannelId::aux_return(), BusId::new(6).unwrap(), "tap"))
        );
        // A efectos, desde un bus o sin numero de envio: no son envios a bus.
        assert_eq!(parse_send("/ch/03/mix/07/level"), None);
        assert_eq!(parse_send("/bus/1/mix/01/level"), None);
        assert_eq!(parse_send("/ch/03/mix/fader"), None);
    }
}

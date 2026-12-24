//! Codificacion/decodificacion OSC (rosc) y traduccion a tipos del dominio.

use std::net::IpAddr;

use rosc::{OscMessage, OscPacket, OscType};
use xair_application::{MixerEvent, PortError};
use xair_domain::{
    ChannelColor, ChannelName, EffectType, Fader, Gain, InsertSlot, MixerInfo, Mute, Pan, Param,
    ParamValue, RecallScope, Route, SendTap, Setting, SnapshotId, SnapshotName,
    CHANNEL_NAME_MAX_CHARS, SNAPSHOT_NAME_MAX_CHARS,
};

use crate::address::{self, ChannelParam};

pub(crate) fn encode(addr: &str, args: Vec<OscType>) -> Result<Vec<u8>, PortError> {
    let packet = OscPacket::Message(OscMessage {
        addr: addr.to_owned(),
        args,
    });
    rosc::encoder::encode(&packet).map_err(|e| PortError::Protocol(format!("encode: {e:?}")))
}

/// Decodifica un datagrama, aplanando bundles.
pub(crate) fn decode(bytes: &[u8]) -> Result<Vec<OscMessage>, PortError> {
    let (_rest, packet) = rosc::decoder::decode_udp(bytes)
        .map_err(|e| PortError::Protocol(format!("decode: {e:?}")))?;
    let mut out = Vec::new();
    flatten(packet, &mut out);
    Ok(out)
}

fn flatten(packet: OscPacket, out: &mut Vec<OscMessage>) {
    match packet {
        OscPacket::Message(m) => out.push(m),
        OscPacket::Bundle(b) => {
            for p in b.content {
                flatten(p, out);
            }
        }
    }
}

/// Respuesta a `/xinfo`: `,ssss` = ip, nombre, modelo, firmware.
/// Se usa la IP de origen del datagrama, no la del payload.
pub(crate) fn parse_xinfo(msg: &OscMessage, from: IpAddr) -> Option<MixerInfo> {
    if msg.addr != "/xinfo" {
        return None;
    }
    let string_arg = |i: usize| match msg.args.get(i) {
        Some(OscType::String(s)) => Some(s.clone()),
        _ => None,
    };
    Some(MixerInfo::new(
        from,
        string_arg(1)?,
        string_arg(2)?,
        string_arg(3)?,
    ))
}

pub(crate) fn fader_arg(fader: Fader) -> OscType {
    OscType::Float(fader.value())
}

/// `mix/on`: 1 = suena (sin mute), 0 = mute.
pub(crate) fn on_arg(mute: Mute) -> OscType {
    OscType::Int(if mute.is_muted() { 0 } else { 1 })
}

pub(crate) fn parse_fader(msg: &OscMessage) -> Result<Fader, PortError> {
    match msg.args.first() {
        Some(OscType::Float(v)) => Fader::new(*v).map_err(|e| PortError::Protocol(e.to_string())),
        other => Err(PortError::Protocol(format!(
            "unexpected fader payload on {}: {other:?}",
            msg.addr
        ))),
    }
}

pub(crate) fn parse_on(msg: &OscMessage) -> Result<Mute, PortError> {
    match msg.args.first() {
        Some(OscType::Int(v)) => Ok(Mute::new(*v == 0)),
        other => Err(PortError::Protocol(format!(
            "unexpected mix/on payload on {}: {other:?}",
            msg.addr
        ))),
    }
}

/// El nombre que manda la mesa se recorta en vez de rechazarlo: un nombre raro
/// no debe impedir leer la tira.
pub(crate) fn parse_name(msg: &OscMessage) -> Result<ChannelName, PortError> {
    match msg.args.first() {
        Some(OscType::String(s)) => ChannelName::new(
            s.chars()
                .filter(|c| !c.is_control())
                .take(CHANNEL_NAME_MAX_CHARS)
                .collect::<String>(),
        )
        .map_err(|e| PortError::Protocol(e.to_string())),
        other => Err(PortError::Protocol(format!(
            "unexpected name payload on {}: {other:?}",
            msg.addr
        ))),
    }
}

pub(crate) fn parse_snapshot_name(msg: &OscMessage) -> Result<SnapshotName, PortError> {
    match msg.args.first() {
        Some(OscType::String(s)) => SnapshotName::new(
            s.chars()
                .filter(|c| !c.is_control())
                .take(SNAPSHOT_NAME_MAX_CHARS)
                .collect::<String>(),
        )
        .map_err(|e| PortError::Protocol(e.to_string())),
        other => Err(PortError::Protocol(format!(
            "unexpected name payload on {}: {other:?}",
            msg.addr
        ))),
    }
}

/// `None` si la mesa da un numero que no es un hueco: no hay escena cargada.
/// `None` si no son 59 marcas. Segun el documento, todo lo que no es `+` es no.
pub(crate) fn parse_recall_scope(msg: &OscMessage) -> Option<RecallScope> {
    let Some(OscType::String(text)) = msg.args.first() else {
        return None;
    };
    let flags: Vec<bool> = text.chars().map(|c| c == '+').collect();
    flags.try_into().ok().map(RecallScope::new)
}

pub(crate) fn recall_scope_arg(scope: &RecallScope) -> OscType {
    let flag = |&on: &bool| if on { '+' } else { '-' };
    OscType::String(scope.flags().iter().map(flag).collect())
}

pub(crate) fn parse_snapshot_index(msg: &OscMessage) -> Result<Option<SnapshotId>, PortError> {
    match msg.args.first() {
        Some(OscType::Int(v)) => Ok(u8::try_from(*v).ok().and_then(|n| SnapshotId::new(n).ok())),
        other => Err(PortError::Protocol(format!(
            "unexpected snapshot payload on {}: {other:?}",
            msg.addr
        ))),
    }
}

pub(crate) fn parse_color(msg: &OscMessage) -> Result<ChannelColor, PortError> {
    let index = match msg.args.first() {
        Some(OscType::Int(v)) => u8::try_from(*v).ok(),
        _ => None,
    };
    index
        .and_then(|i| ChannelColor::new(i).ok())
        .ok_or_else(|| {
            PortError::Protocol(format!(
                "unexpected color payload on {}: {:?}",
                msg.addr, msg.args
            ))
        })
}

pub(crate) fn parse_pan(msg: &OscMessage) -> Result<Pan, PortError> {
    match msg.args.first() {
        Some(OscType::Float(v)) => Pan::new(*v).map_err(|e| PortError::Protocol(e.to_string())),
        other => Err(PortError::Protocol(format!(
            "unexpected pan payload on {}: {other:?}",
            msg.addr
        ))),
    }
}

/// Interruptor de la mesa: int 0|1.
pub(crate) fn parse_switch(msg: &OscMessage) -> Result<bool, PortError> {
    match msg.args.first() {
        Some(OscType::Int(v)) => Ok(*v != 0),
        other => Err(PortError::Protocol(format!(
            "unexpected switch payload on {}: {other:?}",
            msg.addr
        ))),
    }
}

pub(crate) fn parse_gain(msg: &OscMessage) -> Result<Gain, PortError> {
    match msg.args.first() {
        Some(OscType::Float(v)) => {
            Gain::from_value(*v).map_err(|e| PortError::Protocol(e.to_string()))
        }
        other => Err(PortError::Protocol(format!(
            "unexpected gain payload on {}: {other:?}",
            msg.addr
        ))),
    }
}

/// Indice de fuente de una entrada.
pub(crate) fn parse_source(msg: &OscMessage) -> Result<u8, PortError> {
    match msg.args.first() {
        Some(OscType::Int(v)) => u8::try_from(*v).ok(),
        _ => None,
    }
    .ok_or_else(|| {
        PortError::Protocol(format!(
            "unexpected source payload on {}: {:?}",
            msg.addr, msg.args
        ))
    })
}

pub(crate) fn parse_tap(msg: &OscMessage) -> Result<SendTap, PortError> {
    match msg.args.first() {
        Some(OscType::Int(v)) => u8::try_from(*v).ok(),
        _ => None,
    }
    .and_then(|i| SendTap::from_index(i).ok())
    .ok_or_else(|| {
        PortError::Protocol(format!(
            "unexpected tap payload on {}: {:?}",
            msg.addr, msg.args
        ))
    })
}

/// Lo continuo viaja como posicion `0.0..=1.0`; lo demas, como entero.
pub(crate) fn setting_arg(setting: Setting) -> OscType {
    if setting.param().scale().is_discrete() {
        // Los valores son indices pequenos: la conversion es exacta.
        #[allow(clippy::cast_possible_truncation)]
        OscType::Int(setting.value() as i32)
    } else {
        OscType::Float(setting.position())
    }
}

pub(crate) fn parse_setting(param: Param, msg: &OscMessage) -> Result<Setting, PortError> {
    let setting = match (msg.args.first(), param.scale().is_discrete()) {
        (Some(OscType::Int(v)), true) => {
            u8::try_from(*v).ok().map(|v| Setting::new(param, v.into()))
        }
        (Some(OscType::Float(v)), false) => Some(Setting::at(param, *v)),
        _ => None,
    };
    match setting {
        Some(Ok(setting)) => Ok(setting),
        _ => Err(PortError::Protocol(format!(
            "unexpected payload on {}: {:?}",
            msg.addr, msg.args
        ))),
    }
}

/// El algoritmo de `/fx/N/type`: un entero.
pub(crate) fn parse_effect(msg: &OscMessage) -> Result<EffectType, PortError> {
    match msg.args.first() {
        Some(OscType::Int(i)) => u8::try_from(*i).ok().and_then(|i| EffectType::new(i).ok()),
        _ => None,
    }
    .ok_or_else(|| {
        PortError::Protocol(format!(
            "unexpected effect type on {}: {:?}",
            msg.addr, msg.args
        ))
    })
}

/// El valor de `/fx/N/par/NN`: un float 0..1 o el entero de una opcion.
pub(crate) fn parse_param(msg: &OscMessage) -> Result<ParamValue, PortError> {
    match msg.args.first() {
        Some(OscType::Float(v)) => ParamValue::level(*v).ok(),
        Some(OscType::Int(i)) => u8::try_from(*i).ok().map(ParamValue::Choice),
        _ => None,
    }
    .ok_or_else(|| {
        PortError::Protocol(format!(
            "unexpected effect parameter on {}: {:?}",
            msg.addr, msg.args
        ))
    })
}

/// El hueco de `.../insert/sel`: un entero.
pub(crate) fn parse_slot(msg: &OscMessage) -> Result<InsertSlot, PortError> {
    match msg.args.first() {
        Some(OscType::Int(i)) => u8::try_from(*i).ok().and_then(|i| InsertSlot::new(i).ok()),
        _ => None,
    }
    .ok_or_else(|| {
        PortError::Protocol(format!(
            "unexpected insert slot on {}: {:?}",
            msg.addr, msg.args
        ))
    })
}

/// Traduce un mensaje entrante a evento de dominio, si lo es.
pub(crate) fn to_event(msg: &OscMessage) -> Option<MixerEvent> {
    if let Some((channel, param)) = address::parse_headamp(&msg.addr) {
        return match param {
            "gain" => parse_gain(msg)
                .ok()
                .map(|gain| MixerEvent::GainChanged { channel, gain }),
            "phantom" => parse_switch(msg)
                .ok()
                .map(|on| MixerEvent::PhantomChanged { channel, on }),
            _ => None,
        };
    }
    if msg.addr == address::SNAPSHOT_INDEX {
        return parse_snapshot_index(msg)
            .ok()
            .flatten()
            .map(|id| MixerEvent::SnapshotChanged { id });
    }
    if let Some(id) = address::parse_snapshot_name(&msg.addr) {
        return parse_snapshot_name(msg)
            .ok()
            .map(|name| MixerEvent::SnapshotRenamed { id, name });
    }
    if let Some(output) = address::parse_route(&msg.addr) {
        return parse_source(msg)
            .ok()
            .and_then(|source| Route::new(output, source).ok())
            .map(|route| MixerEvent::RouteChanged { route });
    }
    if let Some(channel) = address::parse_stereo_link(&msg.addr) {
        return parse_switch(msg)
            .ok()
            .map(|linked| MixerEvent::StereoLinkChanged { channel, linked });
    }
    if let Some(channel) = address::parse_solo(&msg.addr) {
        return parse_switch(msg)
            .ok()
            .map(|on| MixerEvent::SoloChanged { channel, on });
    }
    if let Some((channel, bus, param)) = address::parse_send(&msg.addr) {
        return match param {
            "level" => parse_fader(msg)
                .ok()
                .map(|level| MixerEvent::SendLevelChanged {
                    channel,
                    bus,
                    level,
                }),
            "tap" => {
                parse_tap(msg)
                    .ok()
                    .map(|tap| MixerEvent::SendTapChanged { channel, bus, tap })
            }
            _ => None,
        };
    }
    if let Some((channel, param)) = address::parse_param(&msg.addr) {
        return parse_setting(param, msg)
            .ok()
            .map(|setting| MixerEvent::ParamChanged { channel, setting });
    }
    if let Some(fx) = address::parse_effect_type(&msg.addr) {
        return parse_effect(msg)
            .ok()
            .map(|effect| MixerEvent::FxTypeChanged { fx, effect });
    }
    if let Some((channel, param)) = address::parse_insert(&msg.addr) {
        return match param {
            "sel" => parse_slot(msg)
                .ok()
                .map(|slot| MixerEvent::InsertSlotChanged { channel, slot }),
            "on" => parse_switch(msg)
                .ok()
                .map(|on| MixerEvent::InsertOnChanged { channel, on }),
            _ => None,
        };
    }
    if let Some((fx, param)) = address::parse_effect_param(&msg.addr) {
        return parse_param(msg)
            .ok()
            .map(|value| MixerEvent::FxParamChanged { fx, param, value });
    }
    if let Some((channel, fx, param)) = address::parse_fx_send(&msg.addr) {
        return match param {
            "level" => parse_fader(msg)
                .ok()
                .map(|level| MixerEvent::FxSendLevelChanged { channel, fx, level }),
            "tap" => {
                parse_tap(msg)
                    .ok()
                    .map(|tap| MixerEvent::FxSendTapChanged { channel, fx, tap })
            }
            _ => None,
        };
    }
    let (channel, param) = address::parse(&msg.addr)?;
    match param {
        ChannelParam::Fader => parse_fader(msg)
            .ok()
            .map(|fader| MixerEvent::FaderChanged { channel, fader }),
        ChannelParam::On => parse_on(msg)
            .ok()
            .map(|mute| MixerEvent::MuteChanged { channel, mute }),
        ChannelParam::Name => parse_name(msg)
            .ok()
            .map(|name| MixerEvent::NameChanged { channel, name }),
        ChannelParam::Color => parse_color(msg)
            .ok()
            .map(|color| MixerEvent::ColorChanged { channel, color }),
        ChannelParam::Pan => parse_pan(msg)
            .ok()
            .map(|pan| MixerEvent::PanChanged { channel, pan }),
    }
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use xair_domain::ChannelId;

    use super::*;

    fn msg(addr: &str, args: Vec<OscType>) -> OscMessage {
        OscMessage {
            addr: addr.to_owned(),
            args,
        }
    }

    #[test]
    fn encode_decode_round_trip() {
        let bytes = encode("/ch/01/mix/fader", vec![OscType::Float(0.5)]).unwrap();
        let decoded = decode(&bytes).unwrap();
        assert_eq!(
            decoded,
            vec![msg("/ch/01/mix/fader", vec![OscType::Float(0.5)])]
        );
    }

    #[test]
    fn query_has_no_args() {
        let bytes = encode("/xinfo", vec![]).unwrap();
        // "/xinfo\0\0" (8) + ",\0\0\0" (4)
        assert_eq!(bytes.len(), 12);
    }

    #[test]
    fn parses_xinfo_reply() {
        let from = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50));
        let reply = msg(
            "/xinfo",
            vec![
                OscType::String("192.168.1.50".into()),
                OscType::String("XR18-12-34-56".into()),
                OscType::String("XR18".into()),
                OscType::String("1.17".into()),
            ],
        );
        let info = parse_xinfo(&reply, from).unwrap();
        assert_eq!(info.ip(), from);
        assert_eq!(info.name(), "XR18-12-34-56");
        assert_eq!(info.model(), "XR18");
        assert_eq!(info.firmware(), "1.17");
    }

    #[test]
    fn rejects_incomplete_xinfo() {
        let from = IpAddr::V4(Ipv4Addr::LOCALHOST);
        let reply = msg("/xinfo", vec![OscType::String("x".into())]);
        assert!(parse_xinfo(&reply, from).is_none());
    }

    #[test]
    fn on_arg_is_inverse_of_mute() {
        assert_eq!(on_arg(Mute::MUTED), OscType::Int(0));
        assert_eq!(on_arg(Mute::UNMUTED), OscType::Int(1));
    }

    #[test]
    fn maps_incoming_messages_to_events() {
        let ch = ChannelId::input(5).unwrap();
        assert_eq!(
            to_event(&msg("/ch/05/mix/on", vec![OscType::Int(0)])),
            Some(MixerEvent::MuteChanged {
                channel: ch,
                mute: Mute::MUTED
            })
        );
        assert_eq!(
            to_event(&msg("/ch/05/mix/fader", vec![OscType::Float(0.75)])),
            Some(MixerEvent::FaderChanged {
                channel: ch,
                fader: Fader::UNITY
            })
        );
        assert_eq!(
            to_event(&msg("/ch/05/mix/fader", vec![OscType::Int(1)])),
            None
        );
        assert_eq!(to_event(&msg("/xinfo", vec![])), None);
    }

    #[test]
    fn snapshot_messages_become_events() {
        let id = SnapshotId::new(7).unwrap();
        let index = |n| to_event(&msg("/-snap/index", vec![OscType::Int(n)]));
        assert_eq!(index(7), Some(MixerEvent::SnapshotChanged { id }));
        assert_eq!(index(0), None);
        assert_eq!(index(-1), None);
        let name = SnapshotName::new("Prueba").unwrap();
        assert_eq!(
            to_event(&msg(
                "/-snap/07/name",
                vec![OscType::String("Prueba".into())]
            )),
            Some(MixerEvent::SnapshotRenamed { id, name })
        );
    }

    #[test]
    fn params_travel_as_position_or_index() {
        let channel = ChannelId::input(5).unwrap();
        let trim = Setting::new(Param::UsbTrim, 9.0).unwrap();
        let on = Setting::new(Param::LowCutOn, 1.0).unwrap();
        assert_eq!(setting_arg(trim), OscType::Float(0.75));
        assert_eq!(setting_arg(on), OscType::Int(1));
        for (addr, setting) in [("rtntrim", trim), ("hpon", on)] {
            let incoming = msg(&format!("/ch/05/preamp/{addr}"), vec![setting_arg(setting)]);
            assert_eq!(
                to_event(&incoming),
                Some(MixerEvent::ParamChanged { channel, setting })
            );
        }
        // Tipo equivocado o fuera de la lista.
        for arg in [OscType::Float(1.0), OscType::Int(2), OscType::Int(-1)] {
            assert!(parse_setting(Param::LowCutOn, &msg("/x", vec![arg])).is_err());
        }
    }

    #[test]
    fn a_recall_scope_is_59_marks() {
        let msg = |text: &str| OscMessage {
            addr: "/-snap/01/scope".into(),
            args: vec![OscType::String(text.into())],
        };
        let text = format!("+-{}", "+".repeat(57));
        let scope = parse_recall_scope(&msg(&text)).unwrap();
        assert!(scope.flags()[0] && !scope.flags()[1]);
        assert_eq!(recall_scope_arg(&scope), OscType::String(text));
        for bad in ["", "+++", &"+".repeat(60)] {
            assert_eq!(parse_recall_scope(&msg(bad)), None);
        }
    }
}

//! DTOs serializables para el frontend. El dominio no conoce serde: la
//! conversion vive aqui. Los tipos TS equivalentes estan en `src/lib/types.ts`.

use std::collections::BTreeMap;

use serde::Serialize;
use xair_application::{Applied, ChannelSnapshot, MixerEvent, SendState, Snapshot};
use xair_domain::{
    Change, ChannelId, ChannelKind, Control, ControlValue, Desk, Fader, MeterBlock, MeterFrame,
    MeterPoint, MixerInfo, Pan, Param, ParamBlock, Setting,
};

use crate::desk_file::CopyFile;

#[derive(Debug, Clone, Serialize)]
pub struct MixerInfoDto {
    pub ip: String,
    pub name: String,
    pub model: String,
    pub firmware: String,
}

impl From<&MixerInfo> for MixerInfoDto {
    fn from(m: &MixerInfo) -> Self {
        Self {
            ip: m.ip().to_string(),
            name: m.name().to_owned(),
            model: m.model().to_owned(),
            firmware: m.firmware().to_owned(),
        }
    }
}

/// Identificador de tira en el frontend: `ch1`..`ch16`, `aux`, `fx1`..`fx4`,
/// `bus1`..`bus6` y `lr`.
pub fn strip_id(channel: ChannelId) -> String {
    match channel.kind() {
        ChannelKind::Input(n) => format!("ch{n}"),
        ChannelKind::AuxReturn => "aux".to_owned(),
        ChannelKind::FxReturn(n) => format!("fx{n}"),
        ChannelKind::Bus(n) => format!("bus{n}"),
        ChannelKind::Main => "lr".to_owned(),
    }
}

pub fn parse_strip(id: &str) -> Result<ChannelId, String> {
    ChannelId::strips()
        .find(|c| strip_id(*c) == id)
        .ok_or_else(|| format!("tira desconocida: {id}"))
}

#[derive(Debug, Clone, Serialize)]
pub struct ChannelStateDto {
    pub id: String,
    /// Valor normalizado `0.0..=1.0`.
    pub fader: f32,
    /// dB; `None` (null en JSON) significa -inf.
    pub db: Option<f32>,
    pub muted: bool,
    pub name: String,
    /// Indice de color de la mesa, `0..=15`.
    pub color: u8,
    /// 0 = izquierda, 0.5 = centro, 1 = derecha. `None` si no tiene paneo.
    pub pan: Option<f32>,
    /// `None` (null en JSON) si la tira no tiene solo.
    pub solo: Option<bool>,
    /// Bus enlazado con su pareja.
    pub linked: bool,
    /// Ganancia de preamp en dB; `None` si no se puede tocar desde esta tira.
    pub gain: Option<f32>,
    pub phantom: Option<bool>,
}

impl ChannelStateDto {
    pub fn new(id: String, snapshot: &ChannelSnapshot) -> Self {
        Self {
            id,
            fader: snapshot.fader.value(),
            db: finite_db(snapshot.fader),
            muted: snapshot.mute.is_muted(),
            name: snapshot.name.as_str().to_owned(),
            color: snapshot.color.index(),
            pan: snapshot.pan.map(Pan::value),
            solo: snapshot.solo,
            linked: snapshot.linked,
            gain: snapshot.preamp.map(|p| p.gain.db()),
            phantom: snapshot.preamp.map(|p| p.phantom),
        }
    }
}

/// Envio de una tira a un bus.
#[derive(Debug, Clone, Serialize)]
pub struct SendDto {
    pub id: String,
    /// `1..=6`.
    pub bus: u8,
    /// Valor normalizado `0.0..=1.0`.
    pub level: f32,
    pub db: Option<f32>,
    /// Punto de envio, `0..=5` en el orden de la mesa.
    pub tap: u8,
}

impl From<&SendState> for SendDto {
    fn from(send: &SendState) -> Self {
        Self {
            id: strip_id(send.channel),
            bus: send.bus.number(),
            level: send.level.value(),
            db: finite_db(send.level),
            tap: send.tap.index(),
        }
    }
}

pub fn parse_param_block(id: &str) -> Result<ParamBlock, String> {
    match id {
        "preamp" => Ok(ParamBlock::Preamp),
        "gate" => Ok(ParamBlock::Gate),
        "comp" => Ok(ParamBlock::Comp),
        "eq" => Ok(ParamBlock::Eq),
        _ => Err(format!("bloque de parametros desconocido: {id}")),
    }
}

/// Nombre de un parametro en el frontend.
pub fn param_id(param: Param) -> &'static str {
    match param {
        Param::LowCutOn => "lowcut.on",
        Param::LowCutFrequency => "lowcut.freq",
        Param::UsbTrim => "usb.trim",
        Param::PolarityInverted => "polarity",
        Param::GateOn => "gate.on",
        Param::GateMode => "gate.mode",
        Param::GateThreshold => "gate.threshold",
        Param::GateRange => "gate.range",
        Param::GateAttack => "gate.attack",
        Param::GateHold => "gate.hold",
        Param::GateRelease => "gate.release",
        Param::GateKeySource => "gate.key",
        Param::GateFilterOn => "gate.filter.on",
        Param::GateFilterType => "gate.filter.type",
        Param::GateFilterFrequency => "gate.filter.freq",
        Param::CompOn => "comp.on",
        Param::CompMode => "comp.mode",
        Param::CompDetector => "comp.detector",
        Param::CompEnvelope => "comp.envelope",
        Param::CompThreshold => "comp.threshold",
        Param::CompRatio => "comp.ratio",
        Param::CompKnee => "comp.knee",
        Param::CompMakeup => "comp.makeup",
        Param::CompAttack => "comp.attack",
        Param::CompHold => "comp.hold",
        Param::CompRelease => "comp.release",
        Param::CompAuto => "comp.auto",
        Param::CompMix => "comp.mix",
        Param::CompKeySource => "comp.key",
        Param::CompFilterOn => "comp.filter.on",
        Param::CompFilterType => "comp.filter.type",
        Param::CompFilterFrequency => "comp.filter.freq",
        Param::EqOn => "eq.on",
        Param::EqType(band) => match band.number() {
            1 => "eq.1.type",
            2 => "eq.2.type",
            3 => "eq.3.type",
            _ => "eq.4.type",
        },
        Param::EqFrequency(band) => match band.number() {
            1 => "eq.1.freq",
            2 => "eq.2.freq",
            3 => "eq.3.freq",
            _ => "eq.4.freq",
        },
        Param::EqGain(band) => match band.number() {
            1 => "eq.1.gain",
            2 => "eq.2.gain",
            3 => "eq.3.gain",
            _ => "eq.4.gain",
        },
        Param::EqQ(band) => match band.number() {
            1 => "eq.1.q",
            2 => "eq.2.q",
            3 => "eq.3.q",
            _ => "eq.4.q",
        },
    }
}

pub fn parse_param(channel: ChannelId, id: &str) -> Result<Param, String> {
    Param::all(channel)
        .into_iter()
        .find(|p| param_id(*p) == id)
        .ok_or_else(|| format!("{channel} no tiene el parametro {id}"))
}

/// Un hueco de escena (spec 043). Sin nombre = vacio.
#[derive(Debug, Clone, Serialize)]
pub struct SceneDto {
    pub number: u8,
    pub name: String,
}

impl From<Snapshot> for SceneDto {
    fn from(snapshot: Snapshot) -> Self {
        Self {
            number: snapshot.id.number(),
            name: snapshot.name.as_str().to_owned(),
        }
    }
}

/// La carpeta de copias (spec 046).
#[derive(Debug, Clone, Serialize)]
pub struct CopiesDto {
    pub folder: String,
    pub files: Vec<CopyFile>,
}

/// Lo que conviene saber de una copia antes de ponerla.
#[derive(Debug, Clone, Serialize)]
pub struct CopySummaryDto {
    pub strips: usize,
    /// Tiras con los 48 V encendidos.
    pub phantom: Vec<String>,
}

impl From<&Desk> for CopySummaryDto {
    fn from(desk: &Desk) -> Self {
        let mut strips: Vec<_> = desk.values().iter().map(|(channel, _)| *channel).collect();
        strips.sort();
        strips.dedup();
        let mut phantom: Vec<_> = desk
            .values()
            .iter()
            .filter(|(_, value)| *value == ControlValue::Phantom(true))
            .map(|(channel, _)| *channel)
            .collect();
        phantom.sort();
        Self {
            strips: strips.len(),
            phantom: phantom.into_iter().map(strip_id).collect(),
        }
    }
}

/// Resultado de escribir muchos valores.
#[derive(Debug, Clone, Serialize)]
pub struct AppliedDto {
    pub changed: usize,
    pub failed: usize,
}

impl From<Applied> for AppliedDto {
    fn from(applied: Applied) -> Self {
        Self {
            changed: applied.changed,
            failed: applied.failed,
        }
    }
}

/// Un control que no esta como en la referencia (spec 085).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DifferenceDto {
    pub id: String,
    /// `fader`, `muted`, `name`, `color`, `pan`, `gain`, `phantom`, `send`,
    /// `tap` o el nombre de un parametro.
    pub control: &'static str,
    /// Solo en `send` y `tap`.
    pub bus: Option<u8>,
    pub before: ValueDto,
    pub now: ValueDto,
}

/// Niveles en dB (`null` = -inf); lo demas, en su unidad.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ValueDto {
    Number(Option<f32>),
    Flag(bool),
    Text(String),
}

impl From<&ControlValue> for ValueDto {
    fn from(value: &ControlValue) -> Self {
        match value {
            ControlValue::Fader(level) | ControlValue::SendLevel(_, level) => {
                Self::Number(finite_db(*level))
            }
            ControlValue::Mute(mute) => Self::Flag(mute.is_muted()),
            ControlValue::Name(name) => Self::Text(name.as_str().to_owned()),
            ControlValue::Color(color) => Self::Number(Some(color.index().into())),
            ControlValue::Pan(pan) => Self::Number(Some(pan.value())),
            ControlValue::Gain(gain) => Self::Number(Some(gain.db())),
            ControlValue::Phantom(on) => Self::Flag(*on),
            ControlValue::SendTap(_, tap) => Self::Number(Some(tap.index().into())),
            ControlValue::Param(setting) => Self::Number(Some(setting.value())),
        }
    }
}

impl From<&Change> for DifferenceDto {
    fn from(change: &Change) -> Self {
        let (control, bus) = match change.to.control() {
            Control::Fader => ("fader", None),
            Control::Mute => ("muted", None),
            Control::Name => ("name", None),
            Control::Color => ("color", None),
            Control::Pan => ("pan", None),
            Control::Gain => ("gain", None),
            Control::Phantom => ("phantom", None),
            Control::SendLevel(bus) => ("send", Some(bus.number())),
            Control::SendTap(bus) => ("tap", Some(bus.number())),
            Control::Param(param) => (param_id(param), None),
        };
        Self {
            id: strip_id(change.channel),
            control,
            bus,
            before: ValueDto::from(&change.to),
            now: ValueDto::from(&change.from),
        }
    }
}

/// Valor de un parametro de procesado (spec 022).
#[derive(Debug, Clone, Serialize)]
pub struct SettingDto {
    pub param: &'static str,
    /// En su unidad: dB, Hz, ms, indice de una lista o 0/1.
    pub value: f32,
    /// Posicion `0.0..=1.0` en el recorrido del control.
    pub position: f32,
    pub min: f32,
    pub max: f32,
}

impl From<Setting> for SettingDto {
    fn from(setting: Setting) -> Self {
        let scale = setting.param().scale();
        Self {
            param: param_id(setting.param()),
            value: setting.value(),
            position: setting.position(),
            min: scale.min(),
            max: scale.max(),
        }
    }
}

/// Evento para el frontend. JSON: `{ "kind": "fader", "id": "ch1", ... }`.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum MixerEventDto {
    Fader {
        id: String,
        fader: f32,
        db: Option<f32>,
    },
    Mute {
        id: String,
        muted: bool,
    },
    Name {
        id: String,
        name: String,
    },
    Color {
        id: String,
        color: u8,
    },
    Pan {
        id: String,
        pan: f32,
    },
    Solo {
        id: String,
        on: bool,
    },
    /// `id` es el bus impar del par.
    Link {
        id: String,
        linked: bool,
    },
    Gain {
        id: String,
        gain: f32,
    },
    Phantom {
        id: String,
        on: bool,
    },
    Send {
        id: String,
        bus: u8,
        level: f32,
        db: Option<f32>,
    },
    Tap {
        id: String,
        bus: u8,
        tap: u8,
    },
    /// Se ha cargado o guardado la escena `number`.
    Scene {
        number: u8,
    },
    SceneName {
        number: u8,
        name: String,
    },
    Param {
        id: String,
        #[serde(flatten)]
        setting: SettingDto,
    },
}

impl MixerEventDto {
    pub fn from_event(event: &MixerEvent) -> Self {
        match *event {
            MixerEvent::FaderChanged { channel, fader } => Self::Fader {
                id: strip_id(channel),
                fader: fader.value(),
                db: finite_db(fader),
            },
            MixerEvent::MuteChanged { channel, mute } => Self::Mute {
                id: strip_id(channel),
                muted: mute.is_muted(),
            },
            MixerEvent::NameChanged { channel, ref name } => Self::Name {
                id: strip_id(channel),
                name: name.as_str().to_owned(),
            },
            MixerEvent::ColorChanged { channel, color } => Self::Color {
                id: strip_id(channel),
                color: color.index(),
            },
            MixerEvent::PanChanged { channel, pan } => Self::Pan {
                id: strip_id(channel),
                pan: pan.value(),
            },
            MixerEvent::SoloChanged { channel, on } => Self::Solo {
                id: strip_id(channel),
                on,
            },
            MixerEvent::BusLinkChanged { channel, linked } => Self::Link {
                id: strip_id(channel),
                linked,
            },
            MixerEvent::GainChanged { channel, gain } => Self::Gain {
                id: strip_id(channel),
                gain: gain.db(),
            },
            MixerEvent::PhantomChanged { channel, on } => Self::Phantom {
                id: strip_id(channel),
                on,
            },
            MixerEvent::SendLevelChanged {
                channel,
                bus,
                level,
            } => Self::Send {
                id: strip_id(channel),
                bus: bus.number(),
                level: level.value(),
                db: finite_db(level),
            },
            MixerEvent::SendTapChanged { channel, bus, tap } => Self::Tap {
                id: strip_id(channel),
                bus: bus.number(),
                tap: tap.index(),
            },
            MixerEvent::SnapshotChanged { id } => Self::Scene {
                number: id.number(),
            },
            MixerEvent::SnapshotRenamed { id, ref name } => Self::SceneName {
                number: id.number(),
                name: name.as_str().to_owned(),
            },
            MixerEvent::ParamChanged { channel, setting } => Self::Param {
                id: strip_id(channel),
                setting: SettingDto::from(setting),
            },
        }
    }
}

/// Nombre de un bloque de medidores en el frontend.
fn block_id(block: MeterBlock) -> &'static str {
    match block {
        MeterBlock::Strips => "strips",
        MeterBlock::Inputs => "inputs",
        MeterBlock::Outputs => "outputs",
        MeterBlock::Effects => "effects",
        MeterBlock::Dynamics => "dynamics",
    }
}

pub fn parse_block(id: &str) -> Result<MeterBlock, String> {
    MeterBlock::ALL
        .into_iter()
        .find(|b| block_id(*b) == id)
        .ok_or_else(|| format!("bloque de medidores desconocido: {id}"))
}

/// Las tiras usan su identificador (`ch1`, `lr`...).
fn point_id(point: MeterPoint) -> String {
    match point {
        MeterPoint::Strip(channel) => strip_id(channel),
        MeterPoint::FxSend(n) => format!("fxsend{n}"),
        MeterPoint::Monitor => "monitor".to_owned(),
        MeterPoint::Input(n) => format!("in{n}"),
        MeterPoint::AuxInput => "inaux".to_owned(),
        MeterPoint::UsbInput(n) => format!("usb{n}"),
        MeterPoint::AuxOutput(n) => format!("auxout{n}"),
        MeterPoint::MainOutput => "mainout".to_owned(),
        MeterPoint::P16Output(n) => format!("p16-{n}"),
        MeterPoint::UsbOutput(n) => format!("usbout{n}"),
        MeterPoint::Phones => "phones".to_owned(),
        MeterPoint::EffectInput(n) => format!("fxin{n}"),
        MeterPoint::EffectDetail(n) => format!("fxdetail{n}"),
        MeterPoint::EffectOutput(n) => format!("fxout{n}"),
        MeterPoint::Gate(channel) => format!("gate:{}", strip_id(channel)),
        MeterPoint::Comp(channel) => format!("comp:{}", strip_id(channel)),
    }
}

/// Lectura de medidores: dB por punto, uno o dos valores.
#[derive(Debug, Clone, Serialize)]
pub struct MetersDto {
    pub block: &'static str,
    pub levels: BTreeMap<String, Vec<f32>>,
}

impl From<&MeterFrame> for MetersDto {
    fn from(frame: &MeterFrame) -> Self {
        Self {
            block: block_id(frame.block),
            levels: frame
                .readings
                .iter()
                .map(|r| (point_id(r.point), r.levels.iter().map(|l| l.db()).collect()))
                .collect(),
        }
    }
}

/// JSON no tiene -inf: se manda `null`.
pub fn finite_db(fader: Fader) -> Option<f32> {
    let db = fader.to_db();
    db.is_finite().then_some(db)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn param_event_is_flat_as_the_frontend_expects() {
        let event = MixerEvent::ParamChanged {
            channel: ChannelId::main(),
            setting: Setting::new(Param::LowCutOn, 1.0).unwrap(),
        };
        let json = serde_json::to_value(MixerEventDto::from_event(&event)).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "kind": "param", "id": "lr", "param": "lowcut.on",
                "value": 1.0, "position": 1.0, "min": 0.0, "max": 1.0,
            })
        );
    }

    #[test]
    fn a_difference_says_before_and_now() {
        let level = |value| ControlValue::Fader(Fader::new(value).unwrap());
        let change = Change {
            channel: ChannelId::main(),
            from: level(0.75),
            to: level(0.0),
        };
        assert_eq!(
            serde_json::to_value(DifferenceDto::from(&change)).unwrap(),
            serde_json::json!({
                "id": "lr", "control": "fader", "bus": null, "before": null, "now": 0.0,
            })
        );
    }

    #[test]
    fn param_names_are_unique_and_found() {
        for channel in ChannelId::strips() {
            for param in Param::all(channel) {
                assert_eq!(parse_param(channel, param_id(param)), Ok(param));
            }
        }
    }
}

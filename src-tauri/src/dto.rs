//! DTOs serializables para el frontend. El dominio no conoce serde: la
//! conversion vive aqui. Los tipos TS equivalentes estan en `src/lib/types.ts`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use xair_application::{
    Applied, Author, ChannelSnapshot, CutOutcome, FxSendState, Group, Level, Link, LinkMode,
    Linked, MasterEq, MixSource, MixerEvent, Nudge, Record, Refusal, SendState, Snapshot, Step,
    StripLabel, SurroundState, Touched,
};
use xair_domain::{
    BusId, Change, ChannelId, ChannelKind, Control, ControlValue, Coverage, Desk, DeskGroup, Fader,
    GainAdvice, GeqBand, Howl, MeterBlock, MeterFrame, MeterPoint, MixerInfo, Mute, OutputKind,
    Pan, Param, ParamBlock, ParamValue, RecallScope, RoomProposal, Route, ScopeItem, ScopePreset,
    Setting,
};

use crate::desk_file::CopyFile;
use crate::server::{Notice, Problem};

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
    /// Entrada o bus enlazado con su pareja.
    pub linked: bool,
    /// Ganancia de preamp en dB; `None` si no se puede tocar desde esta tira.
    pub gain: Option<f32>,
    pub phantom: Option<bool>,
}

impl ChannelStateDto {
    /// La tira vista desde la escucha de un musico (spec 076): solo nombre,
    /// color y mute, y el fader si es su bus.
    pub fn label(id: String, strip: &StripLabel, linked: bool) -> Self {
        let fader = strip.fader.unwrap_or(Fader::MIN);
        Self {
            id,
            fader: fader.value(),
            db: finite_db(fader),
            muted: strip.mute.is_muted(),
            name: strip.name.as_str().to_owned(),
            color: strip.color.index(),
            pan: None,
            solo: None,
            linked,
            gain: None,
            phantom: None,
        }
    }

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

/// La ganancia que se ha enviado (spec 059).
#[derive(Debug, Clone, Serialize)]
pub struct SentGainDto {
    pub db: f32,
    /// GainAssist no ha podido compensarlo todo.
    pub short: bool,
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
        "geq" => Ok(ParamBlock::Geq),
        "automix" => Ok(ParamBlock::Automix),
        _ => Err(format!("bloque de parametros desconocido: {id}")),
    }
}

const GEQ_IDS: [&str; GeqBand::COUNT as usize] = [
    "geq.1", "geq.2", "geq.3", "geq.4", "geq.5", "geq.6", "geq.7", "geq.8", "geq.9", "geq.10",
    "geq.11", "geq.12", "geq.13", "geq.14", "geq.15", "geq.16", "geq.17", "geq.18", "geq.19",
    "geq.20", "geq.21", "geq.22", "geq.23", "geq.24", "geq.25", "geq.26", "geq.27", "geq.28",
    "geq.29", "geq.30", "geq.31",
];

/// Lo que sale por una salida (specs 055 a 057).
#[derive(Debug, Clone, Serialize)]
pub struct RouteDto {
    pub output: &'static str,
    pub number: u8,
    pub source: u8,
}

impl From<Route> for RouteDto {
    fn from(route: Route) -> Self {
        Self {
            output: output_kind_id(route.output().kind()),
            number: route.output().number(),
            source: route.source(),
        }
    }
}

fn output_kind_id(kind: OutputKind) -> &'static str {
    match kind {
        OutputKind::Aux => "aux",
        OutputKind::Main => "main",
        OutputKind::P16 => "p16",
        OutputKind::Usb => "usb",
    }
}

pub fn parse_output_kind(id: &str) -> Result<OutputKind, String> {
    OutputKind::ALL
        .into_iter()
        .find(|&kind| output_kind_id(kind) == id)
        .ok_or_else(|| format!("unknown output: {id}"))
}

/// Nombre de un parametro en el frontend.
pub fn param_id(param: Param) -> &'static str {
    match param {
        Param::UsbInput => "usb.input",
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
            4 => "eq.4.type",
            5 => "eq.5.type",
            _ => "eq.6.type",
        },
        Param::EqFrequency(band) => match band.number() {
            1 => "eq.1.freq",
            2 => "eq.2.freq",
            3 => "eq.3.freq",
            4 => "eq.4.freq",
            5 => "eq.5.freq",
            _ => "eq.6.freq",
        },
        Param::EqGain(band) => match band.number() {
            1 => "eq.1.gain",
            2 => "eq.2.gain",
            3 => "eq.3.gain",
            4 => "eq.4.gain",
            5 => "eq.5.gain",
            _ => "eq.6.gain",
        },
        Param::EqQ(band) => match band.number() {
            1 => "eq.1.q",
            2 => "eq.2.q",
            3 => "eq.3.q",
            4 => "eq.4.q",
            5 => "eq.5.q",
            _ => "eq.6.q",
        },
        Param::EqMode => "eq.mode",
        Param::GeqGain(band) => GEQ_IDS[(band.number() - 1) as usize],
        Param::AutomixOn => "automix.on",
        Param::AutomixGroup => "automix.group",
        Param::AutomixWeight => "automix.weight",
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

/// Los identificadores de cada interruptor del alcance (spec 045).
const SCOPE_ITEMS: [(ScopeItem, &str); 10] = [
    (ScopeItem::Faders, "faders"),
    (ScopeItem::Mutes, "mutes"),
    (ScopeItem::Sends, "sends"),
    (ScopeItem::Eq, "eq"),
    (ScopeItem::Dynamics, "dynamics"),
    (ScopeItem::Effects, "effects"),
    (ScopeItem::Routing, "routing"),
    (ScopeItem::Preamp, "preamp"),
    (ScopeItem::Config, "config"),
    (ScopeItem::Monitors, "monitors"),
];

pub fn parse_scope_item(id: &str) -> Result<ScopeItem, String> {
    SCOPE_ITEMS
        .iter()
        .find(|(_, name)| *name == id)
        .map(|(item, _)| *item)
        .ok_or_else(|| format!("alcance desconocido: {id}"))
}

pub fn parse_scope_preset(id: &str) -> Result<ScopePreset, String> {
    match id {
        "all" => Ok(ScopePreset::Everything),
        "keepmonitors" => Ok(ScopePreset::KeepMonitors),
        "levels" => Ok(ScopePreset::LevelsOnly),
        _ => Err(format!("atajo desconocido: {id}")),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ScopeItemDto {
    pub id: &'static str,
    /// `on`, `partial` u `off`.
    pub state: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecallScopeDto {
    pub items: Vec<ScopeItemDto>,
    /// Hay algo fuera que ningun interruptor ensena.
    pub hidden: bool,
}

impl From<RecallScope> for RecallScopeDto {
    fn from(scope: RecallScope) -> Self {
        let items = SCOPE_ITEMS
            .iter()
            .map(|&(item, id)| ScopeItemDto {
                id,
                state: match scope.coverage(item) {
                    Coverage::All => "on",
                    Coverage::Part => "partial",
                    Coverage::Nothing => "off",
                },
            })
            .collect();
        Self {
            items,
            hidden: scope.hidden_excluded(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ScopeResultDto {
    /// La mesa ha quedado como se le ha pedido.
    pub confirmed: bool,
    pub scope: Option<RecallScopeDto>,
}

/// La carpeta de copias (spec 046).
#[derive(Debug, Clone, Serialize)]
pub struct CopiesDto {
    pub folder: String,
    pub files: Vec<CopyFile>,
    /// Las automaticas (spec 086).
    pub auto: Vec<CopyFile>,
}

/// Una linea del registro (spec 086).
#[derive(Debug, Clone, Serialize)]
pub struct RecordDto {
    pub at: u64,
    /// `app`, `phone` u `other`.
    pub author: &'static str,
    /// La escucha del movil.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<u8>,
    pub what: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Segun `what`: bus, efecto, escena o cuantas tiras.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<usize>,
}

impl From<&Record> for RecordDto {
    fn from(record: &Record) -> Self {
        let (author, phone) = match record.author {
            Author::App => ("app", None),
            Author::Phone(bus) => ("phone", Some(bus.number())),
            Author::Other => ("other", None),
        };
        let strip = |what, channel| (what, Some(channel), None);
        let numbered = |what, channel, n: u8| (what, Some(channel), Some(usize::from(n)));
        let (what, channel, number) = match record.touched {
            Touched::Fader(c) => strip("fader", c),
            Touched::Mute(c) => strip("mute", c),
            Touched::Name(c) => strip("name", c),
            Touched::Color(c) => strip("color", c),
            Touched::Pan(c) => strip("pan", c),
            Touched::Gain(c) => strip("gain", c),
            Touched::Phantom(c) => strip("phantom", c),
            Touched::Link(c) => strip("link", c),
            Touched::Route(o) => (
                match o.kind() {
                    OutputKind::Aux => "route.aux",
                    OutputKind::Main => "route.main",
                    OutputKind::P16 => "route.p16",
                    OutputKind::Usb => "route.usb",
                },
                None,
                Some(usize::from(o.number())),
            ),
            Touched::Insert(c) => strip("insert", c),
            Touched::Send(c, bus) => numbered("send", c, bus.number()),
            Touched::SendTap(c, bus) => numbered("tap", c, bus.number()),
            Touched::FxSend(c, fx) => numbered("fxsend", c, fx.number()),
            Touched::Block(c, block) => strip(block_name(block), c),
            Touched::Fx(fx) => ("fx", None, Some(usize::from(fx.number()))),
            Touched::SceneLoaded(id) => ("sceneload", None, Some(usize::from(id.number()))),
            Touched::SceneSaved(id) => ("scenesave", None, Some(usize::from(id.number()))),
            Touched::CopyRestored => ("copy", None, None),
            Touched::Returned(strips) => ("returned", None, Some(strips)),
        };
        Self {
            at: record.at,
            author,
            phone,
            what,
            id: channel.map(strip_id),
            number,
        }
    }
}

fn block_name(block: ParamBlock) -> &'static str {
    match block {
        ParamBlock::Preamp => "preamp",
        ParamBlock::Gate => "gate",
        ParamBlock::Comp => "comp",
        ParamBlock::Eq => "eq",
        ParamBlock::Geq => "geq",
        ParamBlock::Automix => "automix",
    }
}

/// Lo que conviene saber de una copia antes de ponerla.
#[derive(Debug, Clone, Serialize)]
pub struct CopySummaryDto {
    pub strips: usize,
    /// Si lleva efectos y si lleva routing; las copias antiguas, no.
    pub effects: bool,
    pub routes: bool,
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
        let has = |wanted: fn(&ControlValue) -> bool| desk.values().iter().any(|(_, v)| wanted(v));
        Self {
            effects: has(|v| matches!(v, ControlValue::Effect(_))),
            routes: has(|v| matches!(v, ControlValue::Route(_))),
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

/// Con este nombre van juntas las salidas, que no son de ninguna tira.
pub const OUTPUTS: &str = "routing";

pub fn parse_group(id: &str) -> Result<DeskGroup, String> {
    if id == OUTPUTS {
        Ok(DeskGroup::Outputs)
    } else {
        parse_strip(id).map(DeskGroup::Strip)
    }
}

const fn route_control(kind: OutputKind) -> &'static str {
    match kind {
        OutputKind::Aux => "route.aux",
        OutputKind::Main => "route.main",
        OutputKind::P16 => "route.p16",
        OutputKind::Usb => "route.usb",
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
            ControlValue::SendPan(_, pan) => Self::Number(Some(pan.value())),
            ControlValue::FxSendLevel(_, level) => Self::Number(finite_db(*level)),
            ControlValue::FxSendTap(_, tap) => Self::Number(Some(tap.index().into())),
            ControlValue::InsertSlot(slot) => Self::Number(Some(slot.index().into())),
            ControlValue::InsertOn(on) | ControlValue::Link(on) => Self::Flag(*on),
            ControlValue::Effect(effect) => Self::Number(Some(effect.index().into())),
            ControlValue::EffectParam(_, ParamValue::Level(level)) => Self::Number(Some(*level)),
            ControlValue::EffectParam(_, ParamValue::Choice(choice)) => {
                Self::Text(format!("opción {}", u16::from(*choice) + 1))
            }
            ControlValue::Route(route) => Self::Number(Some(route.source().into())),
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
            Control::SendPan(bus) => ("sendpan", Some(bus.number())),
            Control::FxSendLevel(fx) => ("fxsend", Some(fx.number())),
            Control::FxSendTap(fx) => ("fxtap", Some(fx.number())),
            Control::InsertSlot => ("insert", None),
            Control::InsertOn => ("inserton", None),
            Control::Link => ("link", None),
            Control::Effect => ("effect", None),
            Control::EffectParam(param) => ("fxparam", Some(param.number())),
            Control::Route(output) => (route_control(output.kind()), Some(output.number())),
        };
        Self {
            id: match change.group() {
                DeskGroup::Strip(channel) => strip_id(channel),
                DeskGroup::Outputs => OUTPUTS.to_owned(),
            },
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

/// Un envio que ha cambiado (spec 100).
#[derive(Debug, Clone, Serialize)]
pub struct LevelDto {
    pub id: String,
    pub level: f32,
    pub db: Option<f32>,
}

/// Spec 066: donde esta un canal entre las cuatro cajas.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SurroundDto {
    /// Izquierda / derecha, `0.0..=1.0`.
    pub x: f32,
    /// Cuanto esta delante, `0.0..=1.0`; `null` si el canal no manda nada.
    pub front: Option<f32>,
    pub level_db: Option<f32>,
    pub front_linked: bool,
    pub rear_linked: bool,
}

impl From<SurroundState> for SurroundDto {
    fn from(state: SurroundState) -> Self {
        Self {
            x: state.x.value(),
            front: state.depth.map(|d| d.front),
            level_db: state.depth.map(|d| d.level_db),
            front_linked: state.front_linked,
            rear_linked: state.rear_linked,
        }
    }
}

/// Como ha quedado un envio.
#[derive(Debug, Clone, Serialize)]
pub struct BusLevelDto {
    pub bus: u8,
    pub level: f32,
    pub db: Option<f32>,
}

/// Spec 078: el pico de un canal y la ganancia con la que se ha medido.
#[derive(Debug, Clone, Deserialize)]
pub struct GainReadingDto {
    pub id: String,
    pub peak: f32,
    pub gain: f32,
}

#[derive(Debug, Clone, Serialize)]
pub struct GainAdviceDto {
    pub id: String,
    /// `silent`, `fine`, `change` o `limit`.
    pub kind: &'static str,
    /// dB que hay que sumar; 0 si no es `change`.
    pub delta: f32,
}

impl GainAdviceDto {
    pub fn new(id: String, advice: GainAdvice) -> Self {
        let (kind, delta) = match advice {
            GainAdvice::NoSignal => ("silent", 0.0),
            GainAdvice::Fine => ("fine", 0.0),
            GainAdvice::Change(delta) => ("change", delta),
            GainAdvice::AtLimit => ("limit", 0.0),
        };
        Self { id, kind, delta }
    }
}

/// Resultado de "Mas de mi".
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NudgeDto {
    pub sends: Vec<LevelDto>,
    pub at_ceiling: bool,
}

impl From<&Nudge> for NudgeDto {
    fn from(nudge: &Nudge) -> Self {
        Self {
            sends: nudge
                .sends
                .iter()
                .map(|(channel, level)| LevelDto {
                    id: strip_id(*channel),
                    level: level.value(),
                    db: finite_db(*level),
                })
                .collect(),
            at_ceiling: nudge.at_ceiling,
        }
    }
}

/// Invitacion a una escucha (spec 076).
#[derive(Debug, Clone, Serialize)]
pub struct InviteDto {
    pub bus: u8,
    pub token: String,
}

/// Un paso de una macro (spec 063). Los niveles van en dB; `null` es cerrado.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StepDto {
    Mute {
        id: String,
        muted: bool,
    },
    Fader {
        id: String,
        db: Option<f32>,
    },
    FaderBy {
        id: String,
        db: f32,
    },
    Send {
        id: String,
        bus: u8,
        db: Option<f32>,
    },
    SendBy {
        id: String,
        bus: u8,
        db: f32,
    },
}

fn level_to(db: Option<f32>) -> Result<Level, String> {
    db.map_or(Ok(Fader::MIN), Fader::from_db)
        .map(Level::To)
        .map_err(|e| e.to_string())
}

impl StepDto {
    pub fn parse(self) -> Result<Step, String> {
        Ok(match self {
            Self::Mute { id, muted } => Step::Mute {
                channel: parse_strip(&id)?,
                mute: if muted { Mute::MUTED } else { Mute::UNMUTED },
            },
            Self::Fader { id, db } => Step::Fader {
                channel: parse_strip(&id)?,
                level: level_to(db)?,
            },
            Self::FaderBy { id, db } => Step::Fader {
                channel: parse_strip(&id)?,
                level: Level::By(db),
            },
            Self::Send { id, bus, db } => Step::Send {
                channel: parse_strip(&id)?,
                bus: parse_bus(bus)?,
                level: level_to(db)?,
            },
            Self::SendBy { id, bus, db } => Step::Send {
                channel: parse_strip(&id)?,
                bus: parse_bus(bus)?,
                level: Level::By(db),
            },
        })
    }
}

impl From<Step> for StepDto {
    fn from(step: Step) -> Self {
        let by = |level| match level {
            Level::To(fader) => (finite_db(fader), None),
            Level::By(db) => (None, Some(db)),
        };
        match step {
            Step::Mute { channel, mute } => Self::Mute {
                id: strip_id(channel),
                muted: mute.is_muted(),
            },
            Step::Fader { channel, level } => match by(level) {
                (_, Some(db)) => Self::FaderBy {
                    id: strip_id(channel),
                    db,
                },
                (db, None) => Self::Fader {
                    id: strip_id(channel),
                    db,
                },
            },
            Step::Send {
                channel,
                bus,
                level,
            } => match by(level) {
                (_, Some(db)) => Self::SendBy {
                    id: strip_id(channel),
                    bus: bus.number(),
                    db,
                },
                (db, None) => Self::Send {
                    id: strip_id(channel),
                    bus: bus.number(),
                    db,
                },
            },
        }
    }
}

/// Lo que ha cambiado una macro, para poder deshacerlo.
#[derive(Debug, Clone, Serialize)]
pub struct DoneDto {
    pub before: StepDto,
    pub after: StepDto,
}

#[derive(Debug, Clone, Serialize)]
pub struct RanDto {
    pub done: Vec<DoneDto>,
    /// Por que se ha parado, si no ha llegado al final.
    pub failed: Option<String>,
}

/// Un acople que se oye (spec 064).
#[derive(Debug, Clone, Serialize)]
pub struct HowlDto {
    pub hz: f32,
    pub db: f32,
    pub growing: bool,
    pub urgent: bool,
}

/// Lo que se oye en la senal que se escucha.
#[derive(Debug, Clone, Serialize)]
pub struct HeardDto {
    pub id: String,
    pub howls: Vec<HowlDto>,
}

impl HeardDto {
    pub fn new(channel: ChannelId, howls: &[Howl]) -> Self {
        Self {
            id: strip_id(channel),
            howls: howls
                .iter()
                .map(|h| HowlDto {
                    hz: h.hz,
                    db: h.level_db,
                    growing: h.growing,
                    urgent: h.urgent(),
                })
                .collect(),
        }
    }
}

/// Lo que ha pasado al pedir un corte.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CutDto {
    Done {
        id: String,
        param: &'static str,
        hz: f32,
        before: f32,
        after: f32,
    },
    Refused {
        reason: &'static str,
    },
}

impl From<CutOutcome> for CutDto {
    fn from(outcome: CutOutcome) -> Self {
        match outcome {
            CutOutcome::Done(cut) => Self::Done {
                id: strip_id(cut.channel),
                param: param_id(cut.gain),
                hz: cut.hz,
                before: cut.before_db,
                after: cut.after_db,
            },
            CutOutcome::Refused(why) => Self::Refused {
                reason: match why {
                    Refusal::AtLimit => "at_limit",
                    Refusal::NoFreeBand => "no_free_band",
                    Refusal::EqOff => "eq_off",
                },
            },
        }
    }
}

/// El ecualizador del principal (spec 065).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterEqDto {
    pub on: bool,
    pub mode: u8,
    pub gains: Vec<f32>,
}

impl From<MasterEq> for MasterEqDto {
    fn from(eq: MasterEq) -> Self {
        Self {
            on: eq.on,
            mode: eq.mode,
            gains: eq.gains,
        }
    }
}

impl From<MasterEqDto> for MasterEq {
    fn from(eq: MasterEqDto) -> Self {
        Self {
            on: eq.on,
            mode: eq.mode,
            gains: eq.gains,
        }
    }
}

/// Lo que se propone tras medir: una entrada por banda del grafico.
#[derive(Debug, Clone, Serialize)]
pub struct RoomProposalDto {
    pub hz: Vec<f32>,
    pub gains: Vec<f32>,
    pub response: Vec<Option<f32>>,
}

impl From<RoomProposal> for RoomProposalDto {
    fn from(p: RoomProposal) -> Self {
        Self {
            hz: GeqBand::all().map(GeqBand::frequency).collect(),
            gains: p.gains.to_vec(),
            response: p.response.to_vec(),
        }
    }
}

/// Grupo de canales (spec 061).
#[derive(Debug, Clone, Deserialize)]
pub struct GroupDto {
    pub members: Vec<String>,
    pub linked: Vec<LinkedDto>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LinkedDto {
    Fader,
    Sends,
    Mute,
    Solo,
    Pan,
    Gate,
    Comp,
    Eq,
}

impl GroupDto {
    pub fn parse(self) -> Result<Group, String> {
        Ok(Group {
            members: parse_strips(&self.members)?,
            linked: self
                .linked
                .into_iter()
                .map(|linked| match linked {
                    LinkedDto::Fader => Linked::Fader,
                    LinkedDto::Sends => Linked::Sends,
                    LinkedDto::Mute => Linked::Mute,
                    LinkedDto::Solo => Linked::Solo,
                    LinkedDto::Pan => Linked::Pan,
                    LinkedDto::Gate => Linked::Gate,
                    LinkedDto::Comp => Linked::Comp,
                    LinkedDto::Eq => Linked::Eq,
                })
                .collect(),
        })
    }
}

pub fn parse_strips(ids: &[String]) -> Result<Vec<ChannelId>, String> {
    ids.iter().map(|id| parse_strip(id)).collect()
}

/// Enlace entre escuchas (spec 060). `from` = `null` es la mezcla principal.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct LinkDto {
    pub bus: u8,
    pub from: Option<u8>,
    pub mode: LinkModeDto,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LinkModeDto {
    Exact,
    Relative,
}

pub fn parse_bus(bus: u8) -> Result<BusId, String> {
    BusId::new(bus).map_err(|e| e.to_string())
}

/// `null` es la mezcla principal.
pub fn parse_source(from: Option<u8>) -> Result<MixSource, String> {
    from.map_or(Ok(MixSource::Main), |bus| {
        parse_bus(bus).map(MixSource::Bus)
    })
}

impl LinkDto {
    pub fn parse(self) -> Result<Link, String> {
        Ok(Link {
            bus: parse_bus(self.bus)?,
            from: parse_source(self.from)?,
            mode: match self.mode {
                LinkModeDto::Exact => LinkMode::Exact,
                LinkModeDto::Relative => LinkMode::Relative,
            },
        })
    }
}

/// Aviso de un musico sin atender (spec 101).
#[derive(Debug, Clone, Serialize)]
pub struct NoticeDto {
    pub id: u32,
    pub bus: u8,
    pub kind: Problem,
    /// Milisegundos desde 1970.
    pub at: u64,
}

impl From<&Notice> for NoticeDto {
    fn from(notice: &Notice) -> Self {
        Self {
            id: notice.id,
            bus: notice.bus.number(),
            kind: notice.problem,
            at: notice.at,
        }
    }
}

/// El servidor de musicos en marcha.
#[derive(Debug, Clone, Serialize)]
pub struct ServerDto {
    pub port: u16,
    /// IPs de este equipo, la mas probable primero.
    pub addresses: Vec<String>,
    pub invites: Vec<InviteDto>,
    pub devices: Vec<DeviceDto>,
    pub notices: Vec<NoticeDto>,
}

/// Movil de un musico (spec 077).
#[derive(Debug, Clone, Serialize)]
pub struct DeviceDto {
    pub id: u32,
    pub bus: u8,
    /// "phone", "tablet" o "computer".
    pub kind: &'static str,
    pub connected: bool,
    pub paused: bool,
    pub master: bool,
    /// Tope de sus envios en dB; `null` = sin tope.
    pub ceiling: Option<f32>,
    /// Cuando entro, si es nuevo desde que se sirve (spec 157).
    pub joined: Option<u64>,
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
    Route {
        output: &'static str,
        number: u8,
        source: u8,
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
    FxSend {
        id: String,
        fx: u8,
        level: f32,
        db: Option<f32>,
    },
    FxTap {
        id: String,
        fx: u8,
        tap: u8,
    },
    FxType {
        fx: u8,
        effect: u8,
    },
    FxParam {
        fx: u8,
        param: u8,
        value: ParamValueDto,
    },
    InsertSlot {
        id: String,
        slot: u8,
    },
    InsertOn {
        id: String,
        on: bool,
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
            MixerEvent::StereoLinkChanged { channel, linked } => Self::Link {
                id: strip_id(channel),
                linked,
            },
            MixerEvent::RouteChanged { route } => Self::Route {
                output: output_kind_id(route.output().kind()),
                number: route.output().number(),
                source: route.source(),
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
            MixerEvent::FxSendLevelChanged { channel, fx, level } => Self::FxSend {
                id: strip_id(channel),
                fx: fx.number(),
                level: level.value(),
                db: finite_db(level),
            },
            MixerEvent::FxSendTapChanged { channel, fx, tap } => Self::FxTap {
                id: strip_id(channel),
                fx: fx.number(),
                tap: tap.index(),
            },
            MixerEvent::InsertSlotChanged { channel, slot } => Self::InsertSlot {
                id: strip_id(channel),
                slot: slot.index(),
            },
            MixerEvent::InsertOnChanged { channel, on } => Self::InsertOn {
                id: strip_id(channel),
                on,
            },
            MixerEvent::FxParamChanged { fx, param, value } => Self::FxParam {
                fx: fx.number(),
                param: param.number(),
                value: value.into(),
            },
            MixerEvent::FxTypeChanged { fx, effect } => Self::FxType {
                fx: fx.number(),
                effect: effect.index(),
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
        MeterBlock::Rta => "rta",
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
        MeterPoint::Spectrum => "rta".to_owned(),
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

/// Envio de una tira a un efecto (spec 028).
#[derive(Debug, Clone, Serialize)]
pub struct FxSendDto {
    pub id: String,
    /// `1..=4`.
    pub fx: u8,
    pub level: f32,
    pub db: Option<f32>,
    pub tap: u8,
}

impl From<&FxSendState> for FxSendDto {
    fn from(send: &FxSendState) -> Self {
        Self {
            id: strip_id(send.channel),
            fx: send.fx.number(),
            level: send.level.value(),
            db: finite_db(send.level),
            tap: send.tap.index(),
        }
    }
}

/// Lo que tiene cargado un procesador (spec 036).
#[derive(Debug, Clone, Serialize)]
pub struct EffectDto {
    /// `1..=4`.
    pub fx: u8,
    /// Algoritmo, `0..=60`.
    pub effect: u8,
}

/// El valor de un parametro de efecto (spec 037).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "lowercase")]
pub enum ParamValueDto {
    /// Recorrido de un mando, 0..1.
    Level(f32),
    /// Opcion de una lista o de un interruptor.
    Choice(u8),
}

impl From<ParamValue> for ParamValueDto {
    fn from(value: ParamValue) -> Self {
        match value {
            ParamValue::Level(level) => Self::Level(level),
            ParamValue::Choice(choice) => Self::Choice(choice),
        }
    }
}

impl From<ParamValueDto> for ParamValue {
    /// El rango se comprueba en el caso de uso.
    fn from(value: ParamValueDto) -> Self {
        match value {
            ParamValueDto::Level(level) => Self::Level(level),
            ParamValueDto::Choice(choice) => Self::Choice(choice),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FxParamDto {
    /// `1..=64`.
    pub param: u8,
    pub value: ParamValueDto,
}

/// El insert de una tira (spec 029).
#[derive(Debug, Clone, Serialize)]
pub struct InsertDto {
    pub id: String,
    /// 0 ninguno; ver `InsertSlot`.
    pub slot: u8,
    pub on: bool,
}

/// JSON no tiene -inf: se manda `null`.
pub fn finite_db(fader: Fader) -> Option<f32> {
    let db = fader.to_db();
    db.is_finite().then_some(db)
}

/// Spec 132: la version instalada y, si la hay, la nueva.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDto {
    pub current: String,
    /// Falso en desarrollo o sin clave de firma: no se busca nada.
    pub enabled: bool,
    pub available: Option<String>,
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

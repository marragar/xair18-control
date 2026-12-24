//! Copias de la mesa en archivos (spec 046): el formato JSON y su carpeta.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use xair_domain::{
    BusId, ChannelColor, ChannelId, ChannelName, Control, ControlValue, Desk, EffectType, Fader,
    FxId, FxParam, Gain, InsertSlot, Mute, Output, OutputKind, Pan, ParamValue, Route, SendTap,
    Setting,
};

use crate::dto::{param_id, parse_param, parse_strip, strip_id};

const FORMAT: &str = "xair-control";
/// La 1 no llevaba efectos, routing ni enlaces (spec 164).
const VERSION: u32 = 2;
const EXTENSION: &str = "json";
/// Automaticas que se conservan: cuatro horas cada 5 minutos (spec 086).
const KEEP_AUTO: usize = 48;
const AUTO_PREFIX: &str = "auto-";
const MAX_NAME: usize = 60;
/// Una copia ocupa unos 60 KB. Mas de esto no es una copia.
const MAX_BYTES: u64 = 1_000_000;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeskFile {
    format: String,
    version: u32,
    /// Por identificador de tira (`ch1`, `lr`...).
    strips: BTreeMap<String, StripFile>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct StripFile {
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<u8>,
    /// Recorrido `0..1`, como en la mesa.
    #[serde(skip_serializing_if = "Option::is_none")]
    fader: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    muted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pan: Option<f32>,
    /// dB.
    #[serde(skip_serializing_if = "Option::is_none")]
    gain: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    phantom: Option<bool>,
    /// Por numero de bus.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    sends: BTreeMap<u8, SendFile>,
    /// En la unidad de cada parametro.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    params: BTreeMap<String, f32>,
    /// Por numero de efecto.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    fx: BTreeMap<u8, SendFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    insert: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    insert_on: Option<bool>,
    /// Enlazada con la siguiente.
    #[serde(skip_serializing_if = "Option::is_none")]
    linked: Option<bool>,
    /// Algoritmo, en los retornos de efectos.
    #[serde(skip_serializing_if = "Option::is_none")]
    effect: Option<u8>,
    /// Sus parametros continuos, `0..1`, y los de lista, por numero.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    levels: BTreeMap<u8, f32>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    choices: BTreeMap<u8, u8>,
    /// Indice de la senal de cada salida (`aux/1`, `usb/18`...), en `lr`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    routes: BTreeMap<String, u8>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct SendFile {
    #[serde(skip_serializing_if = "Option::is_none")]
    level: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tap: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pan: Option<f32>,
}

pub fn encode(desk: &Desk) -> Result<String, String> {
    let mut strips: BTreeMap<String, StripFile> = BTreeMap::new();
    for (channel, value) in desk.values() {
        let strip = strips.entry(strip_id(*channel)).or_default();
        match value {
            ControlValue::Fader(fader) => strip.fader = Some(fader.value()),
            ControlValue::Mute(mute) => strip.muted = Some(mute.is_muted()),
            ControlValue::Name(name) => strip.name = Some(name.as_str().to_owned()),
            ControlValue::Color(color) => strip.color = Some(color.index()),
            ControlValue::Pan(pan) => strip.pan = Some(pan.value()),
            ControlValue::Gain(gain) => strip.gain = Some(gain.db()),
            ControlValue::Phantom(on) => strip.phantom = Some(*on),
            ControlValue::SendLevel(bus, level) => {
                strip.sends.entry(bus.number()).or_default().level = Some(level.value());
            }
            ControlValue::SendTap(bus, tap) => {
                strip.sends.entry(bus.number()).or_default().tap = Some(tap.index());
            }
            ControlValue::Param(setting) => {
                let id = param_id(setting.param()).to_owned();
                strip.params.insert(id, setting.value());
            }
            ControlValue::SendPan(bus, pan) => {
                strip.sends.entry(bus.number()).or_default().pan = Some(pan.value());
            }
            ControlValue::FxSendLevel(fx, level) => {
                strip.fx.entry(fx.number()).or_default().level = Some(level.value());
            }
            ControlValue::FxSendTap(fx, tap) => {
                strip.fx.entry(fx.number()).or_default().tap = Some(tap.index());
            }
            ControlValue::InsertSlot(slot) => strip.insert = Some(slot.index()),
            ControlValue::InsertOn(on) => strip.insert_on = Some(*on),
            ControlValue::Link(linked) => strip.linked = Some(*linked),
            ControlValue::Effect(effect) => strip.effect = Some(effect.index()),
            ControlValue::EffectParam(param, ParamValue::Level(level)) => {
                strip.levels.insert(param.number(), *level);
            }
            ControlValue::EffectParam(param, ParamValue::Choice(choice)) => {
                strip.choices.insert(param.number(), *choice);
            }
            ControlValue::Route(route) => {
                let output = output_id(route.output());
                strip.routes.insert(output, route.source());
            }
        }
    }
    serde_json::to_string_pretty(&DeskFile {
        format: FORMAT.to_owned(),
        version: VERSION,
        strips,
    })
    .map_err(|e| e.to_string())
}

const fn output_name(kind: OutputKind) -> &'static str {
    match kind {
        OutputKind::Aux => "aux",
        OutputKind::Main => "main",
        OutputKind::P16 => "p16",
        OutputKind::Usb => "usb",
    }
}

fn output_id(output: Output) -> String {
    format!("{}/{}", output_name(output.kind()), output.number())
}

fn parse_output(id: &str) -> Result<Output, String> {
    OutputKind::ALL
        .into_iter()
        .flat_map(Output::all)
        .find(|o| output_id(*o) == id)
        .ok_or_else(|| format!("salida desconocida: {id}"))
}

/// Comprueba el archivo entero: o vale todo o no vale nada.
pub fn decode(text: &str) -> Result<Desk, String> {
    #[derive(Deserialize)]
    struct Header {
        format: String,
        version: u32,
    }
    let not_a_copy = |_| "este archivo no es una copia de xair-control, o está dañado".to_owned();
    let header: Header = serde_json::from_str(text).map_err(not_a_copy)?;
    if header.format != FORMAT {
        return Err("este archivo no es una copia de xair-control".to_owned());
    }
    if !(1..=VERSION).contains(&header.version) {
        return Err("esta copia es de otra versión de la app".to_owned());
    }
    let file: DeskFile =
        serde_json::from_str(text).map_err(|e| format!("la copia está dañada: {e}"))?;
    let mut desk = Desk::default();
    for (id, strip) in file.strips {
        let channel = parse_strip(&id)?;
        strip
            .add_to(&mut desk, channel)
            .map_err(|e| format!("la copia está dañada en {id}: {e}"))?;
    }
    if desk.values().is_empty() {
        return Err("la copia está vacía".to_owned());
    }
    Ok(desk)
}

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

impl StripFile {
    fn add_to(self, desk: &mut Desk, channel: ChannelId) -> Result<(), String> {
        let mut values = Vec::new();
        if let Some(value) = self.fader {
            values.push(ControlValue::Fader(Fader::new(value).map_err(text)?));
        }
        if let Some(muted) = self.muted {
            values.push(ControlValue::Mute(Mute::new(muted)));
        }
        if let Some(name) = self.name {
            values.push(ControlValue::Name(ChannelName::new(name).map_err(text)?));
        }
        if let Some(index) = self.color {
            values.push(ControlValue::Color(ChannelColor::new(index).map_err(text)?));
        }
        if let Some(value) = self.pan {
            values.push(ControlValue::Pan(Pan::new(value).map_err(text)?));
        }
        if let Some(db) = self.gain {
            values.push(ControlValue::Gain(Gain::from_db(db).map_err(text)?));
        }
        if let Some(on) = self.phantom {
            values.push(ControlValue::Phantom(on));
        }
        for (number, send) in self.sends {
            let bus = BusId::new(number).map_err(text)?;
            if let Some(level) = send.level {
                let level = Fader::new(level).map_err(text)?;
                values.push(ControlValue::SendLevel(bus, level));
            }
            if let Some(tap) = send.tap {
                let tap = SendTap::from_index(tap).map_err(text)?;
                values.push(ControlValue::SendTap(bus, tap));
            }
            if let Some(pan) = send.pan {
                let pan = Pan::new(pan).map_err(text)?;
                values.push(ControlValue::SendPan(bus, pan));
            }
        }
        for (number, send) in self.fx {
            let fx = FxId::new(number).map_err(text)?;
            if send.pan.is_some() {
                return Err("un envío a efectos no tiene paneo".to_owned());
            }
            if let Some(level) = send.level {
                let level = Fader::new(level).map_err(text)?;
                values.push(ControlValue::FxSendLevel(fx, level));
            }
            if let Some(tap) = send.tap {
                let tap = SendTap::from_index(tap).map_err(text)?;
                values.push(ControlValue::FxSendTap(fx, tap));
            }
        }
        if let Some(index) = self.insert {
            values.push(ControlValue::InsertSlot(
                InsertSlot::new(index).map_err(text)?,
            ));
        }
        if let Some(on) = self.insert_on {
            values.push(ControlValue::InsertOn(on));
        }
        if let Some(linked) = self.linked {
            values.push(ControlValue::Link(linked));
        }
        // El algoritmo, antes que sus parametros.
        if let Some(index) = self.effect {
            let effect = EffectType::new(index).map_err(text)?;
            values.push(ControlValue::Effect(effect));
        }
        for (number, level) in self.levels {
            let param = FxParam::new(number).map_err(text)?;
            let level = ParamValue::level(level).map_err(text)?;
            values.push(ControlValue::EffectParam(param, level));
        }
        for (number, choice) in self.choices {
            let param = FxParam::new(number).map_err(text)?;
            values.push(ControlValue::EffectParam(param, ParamValue::Choice(choice)));
        }
        for (id, source) in self.routes {
            let route = Route::new(parse_output(&id)?, source).map_err(text)?;
            values.push(ControlValue::Route(route));
        }
        for (id, value) in self.params {
            let setting = Setting::new(parse_param(channel, &id)?, value).map_err(text)?;
            values.push(ControlValue::Param(setting));
        }
        let known = Control::all(channel);
        for value in values {
            if !known.contains(&value.control()) {
                return Err("tiene controles que esa tira no tiene".to_owned());
            }
            desk.push(channel, value);
        }
        Ok(())
    }
}

/// Un archivo de la carpeta de copias.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CopyFile {
    pub name: String,
    /// Milisegundos desde 1970; 0 si el sistema no lo dice.
    pub modified: u64,
}

/// Carpeta donde se guardan las copias.
#[derive(Debug, Clone)]
pub struct CopyFolder(PathBuf);

impl CopyFolder {
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// La carpeta de las automaticas (spec 086).
    pub fn auto(&self) -> Self {
        Self(self.0.join("automaticas"))
    }

    /// Guarda una automatica, si no es igual que la ultima, y borra las que
    /// sobran. Devuelve si se ha guardado. `at`: milisegundos desde 1970.
    pub fn write_auto(&self, content: &str, at: u64) -> Result<bool, String> {
        // El nombre lleva la hora: ordenadas por nombre, la mas nueva primero.
        let mut names: Vec<_> = self
            .list()?
            .into_iter()
            .map(|file| file.name)
            .filter(|name| {
                name.strip_prefix(AUTO_PREFIX)
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            })
            .collect();
        names.sort_unstable_by(|a, b| b.cmp(a));
        let same = names
            .first()
            .is_some_and(|last| self.read(last).is_ok_and(|old| old == content));
        if same {
            return Ok(false);
        }
        self.write(&format!("{AUTO_PREFIX}{at:013}"), content)?;
        for old in names.iter().skip(KEEP_AUTO - 1) {
            fs::remove_file(self.file(old)?).map_err(text)?;
        }
        Ok(true)
    }

    /// La mas nueva primero.
    pub fn list(&self) -> Result<Vec<CopyFile>, String> {
        let entries = match fs::read_dir(&self.0) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            other => other.map_err(text)?,
        };
        let mut out: Vec<_> = entries
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                let name = path.file_stem()?.to_str()?.to_owned();
                let is_copy = path.extension()? == EXTENSION && check_name(&name).is_ok();
                let modified = entry.metadata().ok()?.modified().ok();
                is_copy.then(|| CopyFile {
                    name,
                    modified: modified
                        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                        .and_then(|d| u64::try_from(d.as_millis()).ok())
                        .unwrap_or(0),
                })
            })
            .collect();
        out.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.name.cmp(&b.name)));
        Ok(out)
    }

    /// Antes de leer la mesa, que tarda: si se podra guardar.
    pub fn check_new(&self, name: &str, overwrite: bool) -> Result<(), String> {
        if !overwrite && self.file(name)?.exists() {
            return Err(format!("ya hay una copia que se llama «{name}»"));
        }
        Ok(())
    }

    /// Escribe aparte y cambia el nombre al final: si falla a medias, la copia
    /// anterior sigue entera.
    pub fn write(&self, name: &str, content: &str) -> Result<(), String> {
        let file = self.file(name)?;
        fs::create_dir_all(&self.0).map_err(text)?;
        let partial = self.0.join(format!("{name}.{EXTENSION}.parcial"));
        fs::write(&partial, content)
            .and_then(|()| fs::rename(&partial, &file))
            .map_err(|e| format!("no se ha podido guardar en {}: {e}", file.display()))
    }

    pub fn read(&self, name: &str) -> Result<String, String> {
        let file = self.file(name)?;
        let too_big = fs::metadata(&file).map_err(text)?.len() > MAX_BYTES;
        if too_big {
            return Err("el archivo es demasiado grande para ser una copia".to_owned());
        }
        fs::read_to_string(&file).map_err(text)
    }

    fn file(&self, name: &str) -> Result<PathBuf, String> {
        check_name(name)?;
        Ok(self.0.join(format!("{name}.{EXTENSION}")))
    }
}

/// Nombres que valen en Linux, Windows, macOS y Android, y que no salen de la
/// carpeta.
fn check_name(name: &str) -> Result<(), String> {
    let odd = |c: char| c.is_control() || r#"/\:*?"<>|"#.contains(c);
    if name.is_empty() || name.trim() != name {
        Err("la copia necesita un nombre".to_owned())
    } else if name.chars().count() > MAX_NAME {
        Err(format!("el nombre no puede pasar de {MAX_NAME} letras"))
    } else if name.contains(odd) || name.starts_with('.') || name.ends_with('.') {
        Err(
            r#"el nombre no puede llevar / \ : * ? " < > | ni empezar o acabar en punto"#
                .to_owned(),
        )
    } else {
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use xair_domain::Param;

    /// Todos los controles de todas las tiras, con valores que no son redondos.
    fn full_desk() -> Desk {
        let mut desk = Desk::default();
        for channel in ChannelId::strips() {
            for control in Control::all(channel) {
                desk.push(
                    channel,
                    match control {
                        Control::Fader => ControlValue::Fader(Fader::new(0.123_456).unwrap()),
                        Control::Mute => ControlValue::Mute(Mute::MUTED),
                        Control::Name => ControlValue::Name(ChannelName::new("Ñu \"2\"").unwrap()),
                        Control::Color => ControlValue::Color(ChannelColor::new(9).unwrap()),
                        Control::Pan => ControlValue::Pan(Pan::new(0.3).unwrap()),
                        Control::Gain => ControlValue::Gain(Gain::from_db(-3.5).unwrap()),
                        Control::Phantom => ControlValue::Phantom(true),
                        Control::SendLevel(bus) => {
                            ControlValue::SendLevel(bus, Fader::new(0.7).unwrap())
                        }
                        Control::SendTap(bus) => ControlValue::SendTap(bus, SendTap::Group),
                        Control::Param(param) => {
                            ControlValue::Param(Setting::at(param, 0.37).unwrap())
                        }
                        Control::SendPan(bus) => ControlValue::SendPan(bus, Pan::new(0.2).unwrap()),
                        Control::FxSendLevel(fx) => {
                            ControlValue::FxSendLevel(fx, Fader::new(0.6).unwrap())
                        }
                        Control::FxSendTap(fx) => ControlValue::FxSendTap(fx, SendTap::PreEq),
                        Control::InsertSlot => {
                            ControlValue::InsertSlot(InsertSlot::new(1).unwrap())
                        }
                        Control::InsertOn => ControlValue::InsertOn(true),
                        Control::Link => ControlValue::Link(true),
                        Control::Effect => ControlValue::Effect(EffectType::new(10).unwrap()),
                        Control::EffectParam(param) => {
                            let value = if param.number() % 2 == 0 {
                                ParamValue::Choice(3)
                            } else {
                                ParamValue::Level(0.25)
                            };
                            ControlValue::EffectParam(param, value)
                        }
                        Control::Route(output) => {
                            ControlValue::Route(Route::new(output, 0).unwrap())
                        }
                    },
                );
            }
        }
        desk
    }

    fn folder(test: &str) -> CopyFolder {
        let name = format!("xair-copias-{}-{test}", std::process::id());
        CopyFolder::new(std::env::temp_dir().join(name))
    }

    #[test]
    fn everything_survives_the_file() {
        let desk = full_desk();
        let back = decode(&encode(&desk).unwrap()).unwrap();
        assert_eq!(back.values().len(), desk.values().len());
        assert_eq!(back.changes_from(&desk), (Vec::new(), 0));
    }

    #[test]
    fn a_bad_file_is_rejected_whole() {
        let good = encode(&full_desk()).unwrap();
        assert!(decode(&good[..good.len() / 2]).is_err());
        assert!(decode("{}").is_err());
        assert!(decode("hola").is_err());
        let of = |version: u32, strips: &str| {
            decode(&format!(
                r#"{{"format":"xair-control","version":{version},"strips":{strips}}}"#
            ))
        };
        assert!(of(1, r#"{"ch1":{"fader":0.5}}"#).is_ok());
        assert!(of(2, r#"{"ch1":{"fader":0.5}}"#).is_ok());
        assert!(of(3, r#"{"ch1":{"fader":0.5}}"#).is_err());
        for bad in [
            "{}",
            r#"{"ch17":{"fader":0.5}}"#,
            r#"{"ch1":{"fader":3}}"#,
            r#"{"ch1":{"fader":0.5,"otro":1}}"#,
            r#"{"ch1":{"sends":{"7":{"level":0.5}}}}"#,
            r#"{"lr":{"params":{"gate.on":1}}}"#,
            r#"{"ch1":{"params":{"eq.1.gain":40}}}"#,
        ] {
            assert!(of(1, bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_strip_only_takes_what_it_has() {
        let text = r#"{"format":"xair-control","version":1,"strips":{"lr":{"gain":10}}}"#;
        assert!(decode(text).is_err());
        assert!(!Control::all(ChannelId::main()).contains(&Control::Param(Param::GateOn)));
    }

    #[test]
    fn copies_are_written_listed_and_read() {
        let folder = folder("lista");
        assert_eq!(folder.list(), Ok(Vec::new()));
        folder.write("Ensayo", "uno").unwrap();
        folder.write("Ensayo", "dos").unwrap();
        fs::write(folder.path().join("nota.txt"), "x").unwrap();
        let names: Vec<_> = folder.list().unwrap().into_iter().map(|c| c.name).collect();
        assert_eq!(names, ["Ensayo"]);
        assert_eq!(folder.read("Ensayo").as_deref(), Ok("dos"));
        assert!(folder.check_new("Ensayo", false).is_err());
        assert!(folder.check_new("Ensayo", true).is_ok());
        assert!(folder.check_new("Otro", false).is_ok());
        fs::remove_dir_all(folder.path()).unwrap();
    }

    #[test]
    fn automatic_copies_are_not_repeated_and_old_ones_go() {
        let base = folder("automaticas");
        base.write("Ensayo", "a mano").unwrap();
        let auto = base.auto();
        assert_eq!(auto.write_auto("uno", 1), Ok(true));
        assert_eq!(auto.write_auto("uno", 2), Ok(false));
        for at in 3..100 {
            assert_eq!(auto.write_auto(&at.to_string(), at), Ok(true));
        }
        let names: Vec<_> = auto.list().unwrap().into_iter().map(|c| c.name).collect();
        assert_eq!(names.len(), KEEP_AUTO);
        assert!(names.contains(&"auto-0000000000099".to_owned()));
        assert!(!names.contains(&"auto-0000000000001".to_owned()));
        // Las hechas a mano no cuentan ni se tocan.
        assert_eq!(base.list().unwrap().len(), 1);
        fs::remove_dir_all(base.path()).unwrap();
    }

    #[test]
    fn names_stay_inside_the_folder() {
        let folder = folder("nombres");
        for bad in ["", " ", "../x", "a/b", r"a\b", ".x", "x.", "a\nb", "C:x"] {
            assert!(folder.write(bad, "x").is_err(), "{bad}");
            assert!(folder.read(bad).is_err(), "{bad}");
        }
        assert!(!folder.path().exists());
    }
}

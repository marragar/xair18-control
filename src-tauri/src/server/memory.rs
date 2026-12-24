//! Lo que se recuerda entre sesiones (spec 160): las invitaciones de cada bus y
//! los moviles con sus permisos, en un archivo JSON. De cada movil solo se guarda
//! el resumen (SHA-256) de su codigo, que no sirve para entrar.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::book::Kind;

const VERSION: u32 = 1;
/// Con 64 moviles ocupa unos 12 KB.
const MAX_BYTES: u64 = 100_000;

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    version: u32,
    /// Por numero de bus.
    pub invites: BTreeMap<u8, String>,
    pub devices: Vec<SavedDevice>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedDevice {
    pub id: u32,
    pub key: String,
    pub kind: Kind,
    pub bus: u8,
    pub master: bool,
    /// Posicion del fader, como en la mesa.
    pub ceiling: f32,
    pub paused: bool,
}

impl Saved {
    pub fn new(invites: BTreeMap<u8, String>, devices: Vec<SavedDevice>) -> Self {
        Self {
            version: VERSION,
            invites,
            devices,
        }
    }
}

/// Con lo que se reconoce un codigo sin guardarlo.
pub fn key(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// `true` si `text` son `len` cifras hexadecimales. Un archivo estropeado o
/// tocado a mano no puede dejar un codigo vacio o facil de adivinar.
pub fn is_hex(text: &str, len: usize) -> bool {
    text.len() == len && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Sin archivo, o si no se entiende, no se recuerda a nadie.
pub fn read(path: &Path) -> Saved {
    let small = fs::metadata(path).is_ok_and(|m| m.len() <= MAX_BYTES);
    small
        .then(|| fs::read_to_string(path).ok())
        .flatten()
        .and_then(|text| serde_json::from_str::<Saved>(&text).ok())
        .filter(|saved| saved.version == VERSION)
        .unwrap_or_default()
}

/// Escribe aparte y cambia el nombre al final. Solo lo lee quien usa el equipo.
pub fn write(path: &Path, saved: &Saved) -> io::Result<()> {
    let text = serde_json::to_string(saved)?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let partial = path.with_extension("parcial");
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&partial)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    fs::rename(&partial, path)
}

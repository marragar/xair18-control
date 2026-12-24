//! Quien puede entrar y con que permisos (specs 076 y 077). El codigo de
//! invitacion de un bus se canjea por uno propio de cada movil, para poder
//! pausarlo o quitarlo sin tocar a los demas. Las invitaciones y los moviles se
//! recuerdan al cerrar la app (spec 160); los avisos no.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tokio::sync::watch;
use xair_application::Grant;
use xair_domain::{BusId, ChannelId, Fader, BUSES};

use super::memory::{self, Saved, SavedDevice};

/// Moviles recordados. Para que un codigo de invitacion no sirva para llenar la
/// memoria.
const MAX_DEVICES: usize = 64;

/// Que parece ser el aparato, segun su navegador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Phone,
    Tablet,
    Computer,
}

impl Kind {
    pub fn from_user_agent(agent: &str) -> Self {
        let android = agent.contains("Android");
        if agent.contains("iPad") || (android && !agent.contains("Mobile")) {
            Self::Tablet
        } else if android || agent.contains("Mobile") || agent.contains("iPhone") {
            Self::Phone
        } else {
            Self::Computer
        }
    }
}

/// Lo que un musico puede avisar con un toque (spec 101).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Problem {
    CantHear,
    Feedback,
    TooLoud,
    Help,
}

/// Un aviso sin atender.
#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub id: u32,
    pub bus: BusId,
    pub problem: Problem,
    /// Milisegundos desde 1970, para ensenar la hora.
    pub at: u64,
    device: u32,
}

#[derive(Debug)]
struct Device {
    id: u32,
    /// Resumen de su codigo; el codigo solo lo tiene el movil.
    key: String,
    kind: Kind,
    grant: Grant,
    paused: bool,
    connections: u32,
    /// Cuando entro por primera vez, si ha sido ahora (spec 157).
    joined: Option<u64>,
}

/// Lo que ve la app de cada movil.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceInfo {
    pub id: u32,
    pub kind: Kind,
    pub grant: Grant,
    pub paused: bool,
    pub connected: bool,
    /// Milisegundos desde 1970; `None` si ya estaba.
    pub joined: Option<u64>,
}

/// Lo que vale ahora mismo para un movil conectado.
#[derive(Debug, Clone, PartialEq)]
pub struct View {
    pub grant: Grant,
    pub paused: bool,
    /// Sus canales, marcados por el tecnico.
    pub own: Vec<ChannelId>,
    /// Con lo que puede volver a entrar.
    pub token: String,
    /// El aviso de su escucha que el tecnico aun no ha visto.
    pub notice: Option<Problem>,
}

#[derive(Debug, Default)]
struct Inner {
    invites: HashMap<BusId, String>,
    devices: Vec<Device>,
    own: HashMap<BusId, Vec<ChannelId>>,
    last_id: u32,
    /// Como mucho uno por bus.
    notices: Vec<Notice>,
    /// Escuchas que copian a otra (spec 060).
    locked: Vec<BusId>,
    last_notice: u32,
    /// Donde se recuerda; sin el, todo vive en memoria.
    file: Option<PathBuf>,
}

impl Inner {
    fn save(&self) -> Result<(), String> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        let invites = self
            .invites
            .iter()
            .map(|(bus, token)| (bus.number(), token.clone()))
            .collect();
        let devices = self
            .devices
            .iter()
            .map(|d| SavedDevice {
                id: d.id,
                key: d.key.clone(),
                kind: d.kind,
                bus: d.grant.bus.number(),
                master: d.grant.master,
                ceiling: d.grant.ceiling.value(),
                paused: d.paused,
            })
            .collect();
        memory::write(file, &Saved::new(invites, devices)).map_err(|e| {
            format!("vale por ahora, pero no se ha podido guardar para la próxima vez: {e}")
        })
    }
}

#[derive(Debug)]
pub struct Book {
    inner: Mutex<Inner>,
    changes: watch::Sender<u64>,
}

impl Default for Book {
    fn default() -> Self {
        Self {
            inner: Mutex::default(),
            changes: watch::Sender::new(0),
        }
    }
}

/// 128 bits al azar en hexadecimal.
fn new_token() -> Result<String, getrandom::Error> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// La conexion de un movil. Al soltarla deja de figurar como conectado.
#[derive(Debug)]
pub struct Connection {
    book: Arc<Book>,
    id: u32,
    token: String,
}

impl Connection {
    /// `None` si se le ha quitado el acceso.
    pub fn view(&self) -> Option<View> {
        let inner = self.book.lock();
        let device = inner.devices.iter().find(|d| d.id == self.id)?;
        Some(View {
            grant: Grant {
                locked: inner.locked.contains(&device.grant.bus),
                ..device.grant
            },
            paused: device.paused,
            own: inner
                .own
                .get(&device.grant.bus)
                .cloned()
                .unwrap_or_default(),
            token: self.token.clone(),
            notice: inner
                .notices
                .iter()
                .find(|n| n.bus == device.grant.bus)
                .map(|n| n.problem),
        })
    }

    /// Deja un aviso, que sustituye al anterior de su escucha; `None` lo retira.
    pub fn notify(&self, problem: Option<Problem>) {
        {
            let mut inner = self.book.lock();
            let Some(bus) = inner
                .devices
                .iter()
                .find(|d| d.id == self.id)
                .map(|d| d.grant.bus)
            else {
                return;
            };
            inner.notices.retain(|n| n.bus != bus);
            if let Some(problem) = problem {
                inner.last_notice += 1;
                let notice = Notice {
                    id: inner.last_notice,
                    bus,
                    problem,
                    at: now(),
                    device: self.id,
                };
                inner.notices.push(notice);
            }
        }
        self.book.changed();
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

impl Drop for Connection {
    fn drop(&mut self) {
        let mut inner = self.book.lock();
        if let Some(device) = inner.devices.iter_mut().find(|d| d.id == self.id) {
            device.connections = device.connections.saturating_sub(1);
        }
    }
}

impl Book {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn changed(&self) {
        self.changes.send_modify(|v| *v = v.wrapping_add(1));
    }

    /// Recupera lo recordado en `file` y desde ahora lo apunta alli.
    pub fn remember_in(&self, file: PathBuf) {
        let saved = memory::read(&file);
        let mut inner = self.lock();
        inner.invites = saved
            .invites
            .into_iter()
            .filter(|(_, token)| memory::is_hex(token, 32))
            .filter_map(|(bus, token)| Some((BusId::new(bus).ok()?, token)))
            .collect();
        inner.devices = saved
            .devices
            .into_iter()
            .filter(|d| memory::is_hex(&d.key, 64))
            .filter_map(|d| {
                Some(Device {
                    id: d.id,
                    key: d.key,
                    kind: d.kind,
                    grant: Grant {
                        master: d.master,
                        ceiling: Fader::new(d.ceiling).ok()?,
                        ..Grant::full(BusId::new(d.bus).ok()?)
                    },
                    paused: d.paused,
                    connections: 0,
                    joined: None,
                })
            })
            .take(MAX_DEVICES)
            .collect();
        inner.last_id = inner.devices.iter().map(|d| d.id).max().unwrap_or(0);
        inner.file = Some(file);
    }

    /// Avisa de cambios en los permisos.
    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.changes.subscribe()
    }

    /// El codigo de cada bus, creando los que falten.
    pub fn invites(&self) -> Result<Vec<(BusId, String)>, getrandom::Error> {
        let mut inner = self.lock();
        let mut out = Vec::new();
        let known = inner.invites.len();
        for bus in (1..=BUSES).filter_map(|n| BusId::new(n).ok()) {
            let token = match inner.invites.get(&bus) {
                Some(token) => token.clone(),
                None => {
                    let token = new_token()?;
                    inner.invites.insert(bus, token.clone());
                    token
                }
            };
            out.push((bus, token));
        }
        if inner.invites.len() != known {
            // Si no se puede guardar, la proxima vez habra codigos nuevos.
            let _ = inner.save();
        }
        Ok(out)
    }

    /// Deja entrar a quien presenta `token`: el suyo propio, o el de invitacion
    /// de un bus, que da de alta un movil nuevo.
    pub fn connect(
        self: &Arc<Self>,
        token: &str,
        kind: Kind,
    ) -> Result<Option<Connection>, getrandom::Error> {
        let mut inner = self.lock();
        let key = memory::key(token);
        let mut new = false;
        let (id, token) = if let Some(device) = inner.devices.iter_mut().find(|d| d.key == key) {
            device.connections += 1;
            (device.id, token.to_owned())
        } else {
            let Some(bus) = inner
                .invites
                .iter()
                .find(|(_, t)| *t == token)
                .map(|(bus, _)| *bus)
            else {
                return Ok(None);
            };
            if inner.devices.len() >= MAX_DEVICES {
                let idle = inner
                    .devices
                    .iter()
                    .position(|d| d.connections == 0 && !d.paused);
                let Some(idle) = idle else {
                    return Ok(None);
                };
                inner.devices.remove(idle);
            }
            let token = new_token()?;
            inner.last_id += 1;
            let id = inner.last_id;
            inner.devices.push(Device {
                id,
                key: memory::key(&token),
                kind,
                // De entrada, como en la maqueta: con volumen general y sin
                // poder pasar de 0 dB.
                grant: Grant {
                    ceiling: Fader::UNITY,
                    ..Grant::full(bus)
                },
                paused: false,
                connections: 1,
                joined: Some(now()),
            });
            new = true;
            // Si no se puede guardar, la proxima vez tendra que volver a entrar.
            let _ = inner.save();
            (id, token)
        };
        drop(inner);
        if new {
            self.changed();
        }
        Ok(Some(Connection {
            book: Arc::clone(self),
            id,
            token,
        }))
    }

    pub fn devices(&self) -> Vec<DeviceInfo> {
        self.lock()
            .devices
            .iter()
            .map(|d| DeviceInfo {
                id: d.id,
                kind: d.kind,
                grant: d.grant,
                paused: d.paused,
                connected: d.connections > 0,
                joined: d.joined,
            })
            .collect()
    }

    /// Los errores de estas tres ordenes avisan de que el cambio vale ahora pero
    /// se perdera al cerrar la app.
    pub fn set_rules(&self, id: u32, master: bool, ceiling: Fader) -> Result<(), String> {
        let saved = {
            let mut inner = self.lock();
            let Some(device) = inner.devices.iter_mut().find(|d| d.id == id) else {
                return Ok(());
            };
            device.grant.master = master;
            device.grant.ceiling = ceiling;
            inner.save()
        };
        self.changed();
        saved
    }

    /// Al pausar se renueva la invitacion del bus: con la vieja no puede volver
    /// a entrar como si fuera otro.
    pub fn set_paused(&self, id: u32, paused: bool) -> Result<(), String> {
        let token = new_token().map_err(|e| e.to_string())?;
        let saved = {
            let mut inner = self.lock();
            let Some(device) = inner.devices.iter_mut().find(|d| d.id == id) else {
                return Ok(());
            };
            device.paused = paused;
            let bus = device.grant.bus;
            if paused {
                inner.invites.insert(bus, token);
            }
            inner.save()
        };
        self.changed();
        saved
    }

    /// Quita el acceso y renueva la invitacion del bus. Los demas siguen dentro.
    pub fn remove(&self, id: u32) -> Result<(), String> {
        let token = new_token().map_err(|e| e.to_string())?;
        let saved = {
            let mut inner = self.lock();
            let Some(at) = inner.devices.iter().position(|d| d.id == id) else {
                return Ok(());
            };
            let bus = inner.devices.remove(at).grant.bus;
            inner.invites.insert(bus, token);
            inner.notices.retain(|n| n.device != id);
            inner.save()
        };
        self.changed();
        saved
    }

    /// Quita el acceso a todos y cambia todas las invitaciones (spec 160).
    pub fn forget_all(&self) -> Result<(), String> {
        let saved = {
            let mut inner = self.lock();
            inner.devices.clear();
            inner.notices.clear();
            // `invites` crea las nuevas cuando se pidan.
            inner.invites.clear();
            inner.save()
        };
        self.changed();
        saved
    }

    /// Los avisos sin atender, el mas antiguo primero.
    pub fn notices(&self) -> Vec<Notice> {
        self.lock().notices.clone()
    }

    /// El tecnico lo ha visto.
    pub fn seen(&self, id: u32) {
        self.lock().notices.retain(|n| n.id != id);
        self.changed();
    }

    /// Al apagar el servidor no queda nadie que espere respuesta, y los que
    /// habia dejan de ser nuevos.
    pub fn clear_notices(&self) {
        {
            let mut inner = self.lock();
            inner.notices.clear();
            inner.devices.iter_mut().for_each(|d| d.joined = None);
        }
        self.changed();
    }

    /// Las escuchas que ahora copian a otra: sus musicos no las tocan.
    pub fn set_locked(&self, buses: Vec<BusId>) {
        self.lock().locked = buses;
        self.changed();
    }

    pub fn set_own(&self, bus: BusId, channels: Vec<ChannelId>) {
        self.lock().own.insert(bus, channels);
        self.changed();
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn invite(book: &Arc<Book>, bus: usize) -> String {
        book.invites().unwrap()[bus - 1].1.clone()
    }

    #[test]
    fn each_bus_has_its_own_stable_code() {
        let book = Arc::new(Book::default());
        let first = book.invites().unwrap();
        assert_eq!(first.len(), 6);
        assert_eq!(book.invites().unwrap(), first);
        assert!(first.iter().all(|(_, t)| t.len() == 32));
        assert!(book.connect("", Kind::Phone).unwrap().is_none());
        assert!(book.connect("0", Kind::Phone).unwrap().is_none());
        assert!(book.devices().is_empty());
    }

    #[test]
    fn the_invite_is_exchanged_for_a_code_of_its_own() {
        let book = Arc::new(Book::default());
        let first = book
            .connect(&invite(&book, 3), Kind::Phone)
            .unwrap()
            .unwrap();
        let view = first.view().unwrap();
        assert_eq!(view.grant.bus.number(), 3);
        assert_eq!(view.grant.ceiling, Fader::UNITY);
        assert_ne!(view.token, invite(&book, 3));

        // Con su codigo vuelve a ser el mismo.
        let again = book.connect(&view.token, Kind::Phone).unwrap().unwrap();
        assert_eq!(book.devices().len(), 1);
        drop(first);
        assert!(book.devices()[0].connected);
        drop(again);
        assert!(!book.devices()[0].connected);
    }

    #[test]
    fn removing_one_renews_the_invite_and_keeps_the_others() {
        let book = Arc::new(Book::default());
        let old = invite(&book, 1);
        let one = book.connect(&old, Kind::Phone).unwrap().unwrap();
        let two = book.connect(&old, Kind::Tablet).unwrap().unwrap();
        book.remove(book.devices()[0].id).unwrap();
        assert!(one.view().is_none());
        assert!(two.view().is_some());
        assert_ne!(invite(&book, 1), old);
        assert!(book.connect(&old, Kind::Phone).unwrap().is_none());
    }

    #[test]
    fn a_paused_one_cannot_come_back_as_new() {
        let book = Arc::new(Book::default());
        let old = invite(&book, 2);
        let phone = book.connect(&old, Kind::Phone).unwrap().unwrap();
        let id = book.devices()[0].id;
        book.set_paused(id, true).unwrap();
        assert!(phone.view().unwrap().paused);
        assert!(book.connect(&old, Kind::Phone).unwrap().is_none());
        book.set_paused(id, false).unwrap();
        assert!(!phone.view().unwrap().paused);
    }

    #[test]
    fn devices_do_not_pile_up_without_end() {
        let book = Arc::new(Book::default());
        let token = invite(&book, 1);
        for _ in 0..MAX_DEVICES + 5 {
            drop(book.connect(&token, Kind::Phone).unwrap());
        }
        assert_eq!(book.devices().len(), MAX_DEVICES);
    }

    #[test]
    fn one_notice_per_bus_until_it_is_seen_or_withdrawn() {
        let book = Arc::new(Book::default());
        let one = book
            .connect(&invite(&book, 4), Kind::Phone)
            .unwrap()
            .unwrap();
        let two = book
            .connect(&invite(&book, 4), Kind::Tablet)
            .unwrap()
            .unwrap();

        one.notify(Some(Problem::CantHear));
        two.notify(Some(Problem::Feedback));
        let notices = book.notices();
        assert_eq!(notices.len(), 1);
        assert_eq!(notices[0].problem, Problem::Feedback);
        assert_eq!(notices[0].bus.number(), 4);
        assert_eq!(one.view().unwrap().notice, Some(Problem::Feedback));

        book.seen(notices[0].id);
        assert!(book.notices().is_empty());
        assert_eq!(one.view().unwrap().notice, None);

        one.notify(Some(Problem::Help));
        one.notify(None);
        assert!(book.notices().is_empty());
    }

    #[test]
    fn a_removed_phone_takes_its_notice_with_it() {
        let book = Arc::new(Book::default());
        let phone = book
            .connect(&invite(&book, 1), Kind::Phone)
            .unwrap()
            .unwrap();
        phone.notify(Some(Problem::TooLoud));
        book.remove(book.devices()[0].id).unwrap();
        assert!(book.notices().is_empty());
        // Y ya sin acceso no puede dejar otro.
        phone.notify(Some(Problem::TooLoud));
        assert!(book.notices().is_empty());
    }

    #[test]
    fn a_linked_mix_locks_its_musicians() {
        let book = Arc::new(Book::default());
        let phone = book
            .connect(&invite(&book, 2), Kind::Phone)
            .unwrap()
            .unwrap();
        assert!(!phone.view().unwrap().grant.locked);
        book.set_locked(vec![BusId::new(2).unwrap()]);
        assert!(phone.view().unwrap().grant.locked);
        book.set_locked(Vec::new());
        assert!(!phone.view().unwrap().grant.locked);
    }

    /// Un registro que recuerda en una carpeta temporal propia de la prueba.
    fn remembering(test: &str) -> (Arc<Book>, PathBuf) {
        let folder = format!("xair-musicos-{}-{test}", std::process::id());
        let file = std::env::temp_dir().join(folder).join("musicos.json");
        let book = Arc::new(Book::default());
        book.remember_in(file.clone());
        (book, file)
    }

    fn reopen(file: &std::path::Path) -> Arc<Book> {
        let book = Arc::new(Book::default());
        book.remember_in(file.to_owned());
        book
    }

    #[test]
    fn phones_and_their_rules_are_still_there_next_time() {
        let (book, file) = remembering("vuelven");
        let codes = book.invites().unwrap();
        let first = book.connect(&codes[2].1, Kind::Phone).unwrap().unwrap();
        let own = first.view().unwrap().token;
        let id = book.devices()[0].id;
        let ceiling = Fader::from_db(-6.0).unwrap();
        book.set_rules(id, false, ceiling).unwrap();
        drop(first);

        let next = reopen(&file);
        assert_eq!(next.invites().unwrap(), codes);
        assert!(!next.devices()[0].connected);
        let again = next.connect(&own, Kind::Phone).unwrap().unwrap();
        let view = again.view().unwrap();
        assert_eq!(view.grant.bus.number(), 3);
        assert_eq!(view.grant.ceiling, ceiling);
        assert!(!view.grant.master);
        assert_eq!(view.token, own);
        assert_eq!(next.devices().len(), 1);
        // Uno nuevo no repite numero.
        let other = next.connect(&codes[0].1, Kind::Tablet).unwrap().unwrap();
        assert_ne!(next.devices()[1].id, id);
        drop((again, other));

        // Lo que se guarda no sirve para entrar como ese movil.
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(!text.contains(&own));
        assert!(next
            .connect(&memory::key(&own), Kind::Phone)
            .unwrap()
            .is_none());
        std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn pauses_removals_and_forgetting_are_remembered_too() {
        let (book, file) = remembering("fuera");
        let code = invite(&book, 1);
        let one = book.connect(&code, Kind::Phone).unwrap().unwrap();
        let two = book.connect(&code, Kind::Phone).unwrap().unwrap();
        let (first, second) = (one.view().unwrap().token, two.view().unwrap().token);
        let ids: Vec<_> = book.devices().iter().map(|d| d.id).collect();
        book.remove(ids[0]).unwrap();
        book.set_paused(ids[1], true).unwrap();

        let next = reopen(&file);
        assert!(next.connect(&first, Kind::Phone).unwrap().is_none());
        assert!(next.connect(&code, Kind::Phone).unwrap().is_none());
        assert!(next.devices()[0].paused);

        let inside = next.connect(&second, Kind::Phone).unwrap().unwrap();
        let fresh = invite(&next, 1);
        next.forget_all().unwrap();
        assert!(inside.view().is_none());
        let last = reopen(&file);
        assert!(last.devices().is_empty());
        assert!(last.connect(&second, Kind::Phone).unwrap().is_none());
        assert!(last.connect(&fresh, Kind::Phone).unwrap().is_none());
        assert_ne!(invite(&last, 1), fresh);
        std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_damaged_file_lets_nobody_in() {
        let (_, file) = remembering("roto");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        for bad in [
            "hola",
            r#"{"version":2,"invites":{"1":"00000000000000000000000000000000"},"devices":[]}"#,
            r#"{"version":1,"invites":{"1":"","9":"00000000000000000000000000000000"},"devices":[]}"#,
        ] {
            std::fs::write(&file, bad).unwrap();
            let book = reopen(&file);
            assert!(book.connect("", Kind::Phone).unwrap().is_none(), "{bad}");
            assert!(book
                .connect("00000000000000000000000000000000", Kind::Phone)
                .unwrap()
                .is_none());
        }
        std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_change_that_cannot_be_saved_says_so_and_still_counts() {
        let (book, file) = remembering("sin-disco");
        let phone = book
            .connect(&invite(&book, 1), Kind::Phone)
            .unwrap()
            .unwrap();
        // Con una carpeta donde iba el archivo no se puede escribir.
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir(&file).unwrap();
        assert!(book.remove(book.devices()[0].id).is_err());
        assert!(phone.view().is_none());
        std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn only_a_phone_never_seen_before_is_new() {
        let (book, file) = remembering("nuevos");
        let mut changes = book.subscribe();
        let code = invite(&book, 1);
        let phone = book.connect(&code, Kind::Phone).unwrap().unwrap();
        assert!(changes.has_changed().unwrap());
        assert!(book.devices()[0].joined.is_some());
        let own = phone.view().unwrap().token;

        changes.mark_unchanged();
        let _again = book.connect(&own, Kind::Phone).unwrap().unwrap();
        assert!(!changes.has_changed().unwrap());

        assert!(reopen(&file).devices()[0].joined.is_none());
        book.clear_notices();
        assert!(book.devices()[0].joined.is_none());
        std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn the_browser_tells_what_it_is() {
        assert_eq!(
            Kind::from_user_agent("Mozilla/5.0 (iPhone; CPU iPhone OS 18_0) Mobile/15E148"),
            Kind::Phone
        );
        assert_eq!(
            Kind::from_user_agent("Mozilla/5.0 (Linux; Android 15; SM-X) Safari/537.36"),
            Kind::Tablet
        );
        assert_eq!(
            Kind::from_user_agent("Mozilla/5.0 (X11; Linux x86_64) Chrome/140"),
            Kind::Computer
        );
    }
}

//! Conexion con un mezclador concreto.
//!
//! Un unico socket UDP "conectado" al mezclador. Una tarea lectora reenvia
//! cada mensaje entrante a un canal `broadcast`; las consultas (`get_*`) se
//! suscriben antes de enviar y esperan la respuesta con la misma direccion, y
//! `next_event` consume el resto como eventos de dominio. Lo que responde a una
//! consulta no es un cambio: si se diera como tal, quien consulta antes de
//! escribir veria volver el valor viejo.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::{Arc, Mutex as Lock, MutexGuard, PoisonError};
use std::time::Duration;

use rosc::{OscMessage, OscType};
use tokio::net::UdpSocket;
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tokio::time::Instant;
use xair_application::{MixerEvent, MixerPort, PortError};
use xair_domain::{
    BusId, ChannelColor, ChannelId, ChannelName, EffectType, Fader, FxId, FxParam, Gain,
    InsertSlot, MeterBlock, MeterFrame, MixerInfo, Mute, Output, Pan, Param, ParamValue,
    RecallScope, Route, SendTap, Setting, SnapshotId, SnapshotName,
};

use crate::address::{self, ChannelParam};
use crate::meters::{self, Subscriptions};
use crate::{codec, io_err, DEFAULT_REQUEST_TIMEOUT, RECV_BUFFER_SIZE, XAIR_PORT};

const INCOMING_CAPACITY: usize = 256;
/// Los medidores van aparte para que nunca desplacen un cambio de parametro.
const METERS_CAPACITY: usize = 16;

/// Veces que se envia una consulta antes de rendirse. Es UDP: al leer toda la
/// mesa son cientos de consultas y basta perder una.
const QUERY_ATTEMPTS: u8 = 3;

/// Separacion minima entre escrituras: la mesa descarta los mensajes en rafaga.
/// Con 30 ms no se pierde ninguno; con menos esta sin medir.
const WRITE_GAP: Duration = Duration::from_millis(10);
/// Cada cuanto se le pregunta a la mesa si ya ha guardado, renombrado o borrado una
/// escena.
const SNAPSHOT_GAP: Duration = Duration::from_millis(200);
/// Lo mas que se espera a ver el nombre nuevo de una escena. La mesa tarda 1,5 s en
/// guardar (medido el 2026-12-24) y mientras tanto contesta con el de antes.
const SNAPSHOT_NAME_WAIT: Duration = Duration::from_secs(3);

/// Un mensaje de la mesa.
#[derive(Debug, Clone)]
struct Incoming {
    msg: OscMessage,
    /// Llego mientras se consultaba esa direccion.
    reply: bool,
}

/// Direcciones con una consulta en curso, una vez por consulta.
type Asked = Arc<Lock<Vec<String>>>;

fn lock(asked: &Asked) -> MutexGuard<'_, Vec<String>> {
    asked.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Apunta una consulta mientras exista.
struct Asking<'a> {
    asked: &'a Asked,
    addr: &'a str,
}

impl<'a> Asking<'a> {
    fn new(asked: &'a Asked, addr: &'a str) -> Self {
        lock(asked).push(addr.to_owned());
        Self { asked, addr }
    }
}

impl Drop for Asking<'_> {
    fn drop(&mut self) {
        let mut asked = lock(self.asked);
        if let Some(at) = asked.iter().position(|a| a == self.addr) {
            asked.swap_remove(at);
        }
    }
}

#[derive(Debug)]
pub struct OscMixer {
    socket: Arc<UdpSocket>,
    incoming: broadcast::Sender<Incoming>,
    events: Mutex<broadcast::Receiver<Incoming>>,
    asked: Asked,
    meters: Mutex<broadcast::Receiver<MeterFrame>>,
    subscriptions: Arc<Subscriptions>,
    reader: JoinHandle<()>,
    renewer: JoinHandle<()>,
    request_timeout: Duration,
    /// Cuando puede salir el siguiente mensaje.
    next_message: Mutex<Instant>,
}

impl OscMixer {
    /// Conecta con el mezclador en `addr` (normalmente `ip:10024`).
    /// Debe llamarse dentro de un runtime tokio.
    pub async fn connect(addr: SocketAddr) -> Result<Self, PortError> {
        Self::connect_from(addr, None).await
    }

    /// Como [`Self::connect`], pero ligando el socket a la IP local `local`
    /// (la interfaz por la que respondio el mezclador al descubrimiento, ver
    /// [`crate::OscDiscovery::local_addr_for`]). Con `None` elige el sistema,
    /// que en Windows puede salir por otra interfaz de la misma subred.
    pub async fn connect_from(addr: SocketAddr, local: Option<IpAddr>) -> Result<Self, PortError> {
        let bind = match local {
            Some(ip) => SocketAddr::new(ip, 0),
            None if addr.is_ipv4() => SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)),
            None => SocketAddr::from((Ipv6Addr::UNSPECIFIED, 0)),
        };
        let socket = UdpSocket::bind(bind).await.map_err(io_err)?;
        socket.connect(addr).await.map_err(io_err)?;
        let socket = Arc::new(socket);

        let (incoming, events) = broadcast::channel(INCOMING_CAPACITY);
        let (meters_tx, meters) = broadcast::channel(METERS_CAPACITY);
        let subscriptions = Arc::new(Subscriptions::default());
        let asked = Asked::default();
        let reader = tokio::spawn(read_loop(
            Arc::clone(&socket),
            incoming.clone(),
            Arc::clone(&asked),
            meters_tx,
            Arc::clone(&subscriptions),
        ));
        let renewer = tokio::spawn(meters::renew_loop(
            Arc::clone(&socket),
            Arc::clone(&subscriptions),
        ));

        Ok(Self {
            socket,
            incoming,
            events: Mutex::new(events),
            meters: Mutex::new(meters),
            subscriptions,
            asked,
            reader,
            renewer,
            request_timeout: DEFAULT_REQUEST_TIMEOUT,
            next_message: Mutex::new(Instant::now()),
        })
    }

    /// Atajo: conecta con un mezclador devuelto por el descubrimiento.
    pub async fn connect_to(info: &MixerInfo) -> Result<Self, PortError> {
        Self::connect(SocketAddr::new(info.ip(), XAIR_PORT)).await
    }

    #[must_use]
    pub fn with_request_timeout(mut self, timeout: Duration) -> Self {
        self.request_timeout = timeout;
        self
    }

    async fn send(&self, addr: &str, args: Vec<OscType>) -> Result<(), PortError> {
        let is_write = !args.is_empty();
        let bytes = codec::encode(addr, args)?;
        // Quien llega mientras se espera, se pone a la cola. Las consultas ya
        // esperan su respuesta: solo guardan distancia con la ultima escritura.
        let mut next = self.next_message.lock().await;
        tokio::time::sleep_until(*next).await;
        if is_write {
            *next = Instant::now() + WRITE_GAP;
        }
        drop(next);
        self.socket.send(&bytes).await.map_err(io_err)?;
        Ok(())
    }

    /// Espera a que el hueco ensene `name`. Si no llega a verse no es un error: quien
    /// llama lee el nombre que ha quedado.
    async fn wait_snapshot_name(
        &self,
        id: SnapshotId,
        name: &SnapshotName,
    ) -> Result<(), PortError> {
        let start = Instant::now();
        loop {
            self.pause(SNAPSHOT_GAP).await;
            if self.get_snapshot_name(id).await? == *name || start.elapsed() > SNAPSHOT_NAME_WAIT {
                return Ok(());
            }
        }
    }

    /// Como con el nombre: se pregunta hasta ver el alcance nuevo. Si no llega a
    /// verse no es un error: quien llama lee el que ha quedado.
    async fn wait_recall_scope(&self, id: SnapshotId, scope: RecallScope) -> Result<(), PortError> {
        let start = Instant::now();
        loop {
            self.pause(SNAPSHOT_GAP).await;
            if self.get_recall_scope(id).await? == Some(scope)
                || start.elapsed() > SNAPSHOT_NAME_WAIT
            {
                return Ok(());
            }
        }
    }

    /// Lo siguiente que se envie espera al menos `time`.
    async fn pause(&self, time: Duration) {
        *self.next_message.lock().await = Instant::now() + time;
    }

    /// Envia `addr` sin argumentos y espera la respuesta con la misma direccion.
    async fn query(&self, addr: &str) -> Result<OscMessage, PortError> {
        let mut rx = self.incoming.subscribe();
        let _asking = Asking::new(&self.asked, addr);
        for _ in 0..QUERY_ATTEMPTS {
            self.send(addr, vec![]).await?;
            let wait = async {
                loop {
                    match rx.recv().await {
                        Ok(Incoming { msg, .. }) if msg.addr == addr => return Ok(msg),
                        Ok(_) | Err(RecvError::Lagged(_)) => continue,
                        Err(RecvError::Closed) => return Err(PortError::NotConnected),
                    }
                }
            };
            if let Ok(reply) = tokio::time::timeout(self.request_timeout, wait).await {
                return reply;
            }
        }
        Err(PortError::Timeout)
    }
}

impl Drop for OscMixer {
    fn drop(&mut self) {
        self.reader.abort();
        self.renewer.abort();
    }
}

async fn read_loop(
    socket: Arc<UdpSocket>,
    tx: broadcast::Sender<Incoming>,
    asked: Asked,
    meters_tx: broadcast::Sender<MeterFrame>,
    subscriptions: Arc<Subscriptions>,
) {
    let mut buf = vec![0_u8; RECV_BUFFER_SIZE];
    loop {
        match socket.recv(&mut buf).await {
            Ok(len) => {
                if let Some((block, bytes)) = meters::split_datagram(&buf[..len]) {
                    // Lo que ya no se quiere sigue llegando hasta caducar.
                    if subscriptions.received(block) {
                        if let Some(frame) = meters::parse(block, bytes) {
                            let _ = meters_tx.send(frame);
                        }
                    }
                    continue;
                }
                if let Ok(messages) = codec::decode(&buf[..len]) {
                    for msg in messages {
                        // Sin receptores no es un error: se descarta.
                        let reply = lock(&asked).contains(&msg.addr);
                        let _ = tx.send(Incoming { msg, reply });
                    }
                }
            }
            // En Windows un ICMP "port unreachable" llega como error de recv
            // en sockets conectados. Pausa breve para no girar en vacio.
            Err(_) => tokio::time::sleep(Duration::from_millis(100)).await,
        }
    }
}

fn no_preamp(channel: ChannelId) -> PortError {
    PortError::Protocol(format!("{channel} has no preamp"))
}

impl MixerPort for OscMixer {
    async fn set_fader(&self, channel: ChannelId, fader: Fader) -> Result<(), PortError> {
        self.send(
            &address::of(channel, ChannelParam::Fader),
            vec![codec::fader_arg(fader)],
        )
        .await
    }

    async fn get_fader(&self, channel: ChannelId) -> Result<Fader, PortError> {
        let reply = self
            .query(&address::of(channel, ChannelParam::Fader))
            .await?;
        codec::parse_fader(&reply)
    }

    async fn set_mute(&self, channel: ChannelId, mute: Mute) -> Result<(), PortError> {
        self.send(
            &address::of(channel, ChannelParam::On),
            vec![codec::on_arg(mute)],
        )
        .await
    }

    async fn get_mute(&self, channel: ChannelId) -> Result<Mute, PortError> {
        let reply = self.query(&address::of(channel, ChannelParam::On)).await?;
        codec::parse_on(&reply)
    }

    async fn set_name(&self, channel: ChannelId, name: ChannelName) -> Result<(), PortError> {
        let arg = OscType::String(name.as_str().to_owned());
        self.send(&address::of(channel, ChannelParam::Name), vec![arg])
            .await
    }

    async fn get_name(&self, channel: ChannelId) -> Result<ChannelName, PortError> {
        let reply = self
            .query(&address::of(channel, ChannelParam::Name))
            .await?;
        codec::parse_name(&reply)
    }

    async fn set_color(&self, channel: ChannelId, color: ChannelColor) -> Result<(), PortError> {
        let arg = OscType::Int(color.index().into());
        self.send(&address::of(channel, ChannelParam::Color), vec![arg])
            .await
    }

    async fn get_color(&self, channel: ChannelId) -> Result<ChannelColor, PortError> {
        let reply = self
            .query(&address::of(channel, ChannelParam::Color))
            .await?;
        codec::parse_color(&reply)
    }

    async fn set_pan(&self, channel: ChannelId, pan: Pan) -> Result<(), PortError> {
        let arg = OscType::Float(pan.value());
        self.send(&address::of(channel, ChannelParam::Pan), vec![arg])
            .await
    }

    async fn get_pan(&self, channel: ChannelId) -> Result<Pan, PortError> {
        let reply = self.query(&address::of(channel, ChannelParam::Pan)).await?;
        codec::parse_pan(&reply)
    }

    async fn set_solo(&self, channel: ChannelId, on: bool) -> Result<(), PortError> {
        let addr = address::solo(channel)
            .ok_or_else(|| PortError::Protocol(format!("{channel} has no solo")))?;
        self.send(&addr, vec![OscType::Int(on.into())]).await
    }

    async fn get_solo(&self, channel: ChannelId) -> Result<bool, PortError> {
        let addr = address::solo(channel)
            .ok_or_else(|| PortError::Protocol(format!("{channel} has no solo")))?;
        codec::parse_switch(&self.query(&addr).await?)
    }

    async fn clear_solos(&self) -> Result<(), PortError> {
        for n in 1..=address::SOLO_SWITCHES {
            self.send(&address::solo_switch(n), vec![OscType::Int(0)])
                .await?;
        }
        Ok(())
    }

    async fn set_route(&self, route: Route) -> Result<(), PortError> {
        let addr = address::route(route.output());
        let source = OscType::Int(route.source().into());
        self.send(&addr, vec![source]).await
    }

    async fn get_route(&self, output: Output) -> Result<Route, PortError> {
        let addr = address::route(output);
        let source = codec::parse_source(&self.query(&addr).await?)?;
        Route::new(output, source).map_err(|e| PortError::Protocol(e.to_string()))
    }

    async fn set_stereo_link(&self, channel: ChannelId, linked: bool) -> Result<(), PortError> {
        let addr = address::stereo_link(channel)
            .ok_or_else(|| PortError::Protocol(format!("{channel} has no stereo pair")))?;
        self.send(&addr, vec![OscType::Int(linked.into())]).await
    }

    async fn get_stereo_link(&self, channel: ChannelId) -> Result<bool, PortError> {
        let addr = address::stereo_link(channel)
            .ok_or_else(|| PortError::Protocol(format!("{channel} has no stereo pair")))?;
        codec::parse_switch(&self.query(&addr).await?)
    }

    async fn get_input_source(&self, channel: ChannelId) -> Result<u8, PortError> {
        let addr = address::input_source(channel).ok_or_else(|| no_preamp(channel))?;
        codec::parse_source(&self.query(&addr).await?)
    }

    async fn set_gain(&self, channel: ChannelId, gain: Gain) -> Result<(), PortError> {
        let addr = address::headamp(channel, "gain").ok_or_else(|| no_preamp(channel))?;
        self.send(&addr, vec![OscType::Float(gain.value())]).await
    }

    async fn get_gain(&self, channel: ChannelId) -> Result<Gain, PortError> {
        let addr = address::headamp(channel, "gain").ok_or_else(|| no_preamp(channel))?;
        codec::parse_gain(&self.query(&addr).await?)
    }

    async fn set_phantom(&self, channel: ChannelId, on: bool) -> Result<(), PortError> {
        let addr = address::headamp(channel, "phantom").ok_or_else(|| no_preamp(channel))?;
        self.send(&addr, vec![OscType::Int(on.into())]).await
    }

    async fn get_phantom(&self, channel: ChannelId) -> Result<bool, PortError> {
        let addr = address::headamp(channel, "phantom").ok_or_else(|| no_preamp(channel))?;
        codec::parse_switch(&self.query(&addr).await?)
    }

    async fn set_send_level(
        &self,
        channel: ChannelId,
        bus: BusId,
        level: Fader,
    ) -> Result<(), PortError> {
        self.send(
            &address::send(channel, bus, "level"),
            vec![codec::fader_arg(level)],
        )
        .await
    }

    async fn get_send_level(&self, channel: ChannelId, bus: BusId) -> Result<Fader, PortError> {
        let reply = self.query(&address::send(channel, bus, "level")).await?;
        codec::parse_fader(&reply)
    }

    async fn set_send_pan(
        &self,
        channel: ChannelId,
        bus: BusId,
        pan: Pan,
    ) -> Result<(), PortError> {
        let arg = OscType::Float(pan.value());
        self.send(&address::send(channel, bus, "pan"), vec![arg])
            .await
    }

    async fn get_send_pan(&self, channel: ChannelId, bus: BusId) -> Result<Pan, PortError> {
        let reply = self.query(&address::send(channel, bus, "pan")).await?;
        codec::parse_pan(&reply)
    }

    async fn set_send_tap(
        &self,
        channel: ChannelId,
        bus: BusId,
        tap: SendTap,
    ) -> Result<(), PortError> {
        let arg = OscType::Int(tap.index().into());
        self.send(&address::send(channel, bus, "tap"), vec![arg])
            .await
    }

    async fn get_send_tap(&self, channel: ChannelId, bus: BusId) -> Result<SendTap, PortError> {
        let reply = self.query(&address::send(channel, bus, "tap")).await?;
        codec::parse_tap(&reply)
    }

    async fn set_param(&self, channel: ChannelId, setting: Setting) -> Result<(), PortError> {
        self.send(
            &address::param(channel, setting.param()),
            vec![codec::setting_arg(setting)],
        )
        .await
    }

    async fn get_param(&self, channel: ChannelId, param: Param) -> Result<Setting, PortError> {
        let reply = self.query(&address::param(channel, param)).await?;
        codec::parse_setting(param, &reply)
    }

    async fn get_snapshot_name(&self, id: SnapshotId) -> Result<SnapshotName, PortError> {
        codec::parse_snapshot_name(&self.query(&address::snapshot_name(id)).await?)
    }

    async fn get_current_snapshot(&self) -> Result<Option<SnapshotId>, PortError> {
        codec::parse_snapshot_index(&self.query(address::SNAPSHOT_INDEX).await?)
    }

    async fn get_recall_scope(&self, id: SnapshotId) -> Result<Option<RecallScope>, PortError> {
        Ok(codec::parse_recall_scope(
            &self.query(&address::snapshot_scope(id)).await?,
        ))
    }

    async fn set_recall_scope(&self, id: SnapshotId, scope: RecallScope) -> Result<(), PortError> {
        let arg = codec::recall_scope_arg(&scope);
        self.send(&address::snapshot_scope(id), vec![arg]).await?;
        self.wait_recall_scope(id, scope).await
    }

    async fn load_snapshot(&self, id: SnapshotId) -> Result<(), PortError> {
        let arg = OscType::Int(id.number().into());
        self.send(address::SNAPSHOT_LOAD, vec![arg]).await
    }

    async fn save_snapshot(&self, id: SnapshotId, name: SnapshotName) -> Result<(), PortError> {
        let arg = OscType::String(name.as_str().to_owned());
        self.send(address::SNAPSHOT_NEXT_NAME, vec![arg]).await?;
        let arg = OscType::Int(id.number().into());
        self.send(address::SNAPSHOT_SAVE, vec![arg]).await?;
        self.wait_snapshot_name(id, &name).await
    }

    async fn rename_snapshot(&self, id: SnapshotId, name: SnapshotName) -> Result<(), PortError> {
        let arg = OscType::String(name.as_str().to_owned());
        self.send(&address::snapshot_name(id), vec![arg]).await?;
        self.wait_snapshot_name(id, &name).await
    }

    async fn delete_snapshot(&self, id: SnapshotId) -> Result<(), PortError> {
        let arg = OscType::Int(id.number().into());
        self.send(address::SNAPSHOT_DELETE, vec![arg]).await?;
        self.wait_snapshot_name(id, &SnapshotName::default()).await
    }

    async fn set_fx_send_level(
        &self,
        channel: ChannelId,
        fx: FxId,
        level: Fader,
    ) -> Result<(), PortError> {
        self.send(
            &address::fx_send(channel, fx, "level"),
            vec![codec::fader_arg(level)],
        )
        .await
    }

    async fn get_fx_send_level(&self, channel: ChannelId, fx: FxId) -> Result<Fader, PortError> {
        let reply = self.query(&address::fx_send(channel, fx, "level")).await?;
        codec::parse_fader(&reply)
    }

    async fn set_fx_send_tap(
        &self,
        channel: ChannelId,
        fx: FxId,
        tap: SendTap,
    ) -> Result<(), PortError> {
        let arg = OscType::Int(tap.index().into());
        self.send(&address::fx_send(channel, fx, "tap"), vec![arg])
            .await
    }

    async fn get_fx_send_tap(&self, channel: ChannelId, fx: FxId) -> Result<SendTap, PortError> {
        let reply = self.query(&address::fx_send(channel, fx, "tap")).await?;
        codec::parse_tap(&reply)
    }

    async fn set_effect_type(&self, fx: FxId, effect: EffectType) -> Result<(), PortError> {
        let arg = OscType::Int(effect.index().into());
        self.send(&address::effect_type(fx), vec![arg]).await
    }

    async fn get_effect_type(&self, fx: FxId) -> Result<EffectType, PortError> {
        codec::parse_effect(&self.query(&address::effect_type(fx)).await?)
    }

    async fn set_effect_param(
        &self,
        fx: FxId,
        param: FxParam,
        value: ParamValue,
    ) -> Result<(), PortError> {
        let arg = match value {
            ParamValue::Level(level) => OscType::Float(level),
            ParamValue::Choice(choice) => OscType::Int(choice.into()),
        };
        self.send(&address::effect_param(fx, param), vec![arg])
            .await
    }

    async fn get_effect_param(&self, fx: FxId, param: FxParam) -> Result<ParamValue, PortError> {
        codec::parse_param(&self.query(&address::effect_param(fx, param)).await?)
    }

    async fn set_insert_slot(&self, channel: ChannelId, slot: InsertSlot) -> Result<(), PortError> {
        let arg = OscType::Int(slot.index().into());
        self.send(&address::insert(channel, "sel"), vec![arg]).await
    }

    async fn get_insert_slot(&self, channel: ChannelId) -> Result<InsertSlot, PortError> {
        codec::parse_slot(&self.query(&address::insert(channel, "sel")).await?)
    }

    async fn set_insert_on(&self, channel: ChannelId, on: bool) -> Result<(), PortError> {
        let arg = OscType::Int(on.into());
        self.send(&address::insert(channel, "on"), vec![arg]).await
    }

    async fn get_insert_on(&self, channel: ChannelId) -> Result<bool, PortError> {
        codec::parse_switch(&self.query(&address::insert(channel, "on")).await?)
    }

    async fn keepalive(&self) -> Result<(), PortError> {
        self.send("/xremote", vec![]).await
    }

    /// Nota: las respuestas a nuestras propias consultas tambien llegan aqui
    /// como eventos (con el valor actual); es inocuo.
    async fn next_event(&self) -> Result<MixerEvent, PortError> {
        let mut rx = self.events.lock().await;
        loop {
            match rx.recv().await {
                Ok(Incoming { reply: true, .. }) => {}
                Ok(Incoming { msg, .. }) => {
                    if let Some(event) = codec::to_event(&msg) {
                        return Ok(event);
                    }
                }
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => return Err(PortError::NotConnected),
            }
        }
    }

    async fn watch_meters(&self, blocks: Vec<MeterBlock>) -> Result<(), PortError> {
        for block in self.subscriptions.replace(&blocks) {
            meters::subscribe(&self.socket, block).await?;
        }
        Ok(())
    }

    async fn set_analyzer(&self, channel: ChannelId) -> Result<(), PortError> {
        let source = OscType::Int(address::rta_source(channel));
        self.send(address::RTA_SOURCE, vec![source]).await
    }

    async fn next_meters(&self) -> Result<MeterFrame, PortError> {
        let mut rx = self.meters.lock().await;
        loop {
            match rx.recv().await {
                Ok(frame) => return Ok(frame),
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => return Err(PortError::NotConnected),
            }
        }
    }
}

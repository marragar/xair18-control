//! Escucha de SOLO LECTURA: imprime todos los mensajes OSC que envia la mesa.
//!
//! Sirve para descubrir o confirmar direcciones: con esto en marcha, mueve un
//! control desde Mixing Station o la app oficial y mira que direccion, tipo y
//! valor llegan. Tambien puede consultar direcciones concretas al arrancar
//! (enviandolas sin argumentos, la mesa responde con el valor actual).
//!
//! Solo envia `/xremote` (cada 8 s) y las consultas pedidas: nunca cambia nada.
//!
//! ```sh
//! cargo run -p xair-infra-osc --example sniff -- [opciones] [direccion...]
//!   --secs N       segundos escuchando (por defecto 60; 0 = sin limite)
//!   --ip A.B.C.D   no buscar la mesa: usar esta IP (sale por la interfaz por
//!                  defecto; con Ethernet y Wi-Fi en la misma subred puede no
//!                  llegar: mejor sin --ip)
//!   --filter TXT   mostrar solo direcciones que contengan TXT
//! ```
//!
//! Ejemplo: `... --example sniff -- --filter /ch/01 /ch/01/mix/pan /headamp/01/gain`
//!
//! Ver la skill `.claude/skills/verificar-con-mesa`.
#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::{Duration, Instant};

use rosc::{OscMessage, OscPacket, OscType};
use tokio::net::UdpSocket;
use xair_application::DiscoveryPort;
use xair_infra_osc::{OscDiscovery, KEEPALIVE_INTERVAL, XAIR_PORT};

/// Pausa entre consultas consecutivas.
const QUERY_GAP: Duration = Duration::from_millis(30);

struct Args {
    secs: u64,
    ip: Option<IpAddr>,
    filter: Option<String>,
    queries: Vec<String>,
}

fn parse_args() -> Args {
    let mut args = Args {
        secs: 60,
        ip: None,
        filter: None,
        queries: Vec::new(),
    };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--secs" => args.secs = it.next().and_then(|s| s.parse().ok()).expect("--secs N"),
            "--ip" => {
                args.ip = Some(
                    it.next()
                        .and_then(|s| s.parse().ok())
                        .expect("--ip A.B.C.D"),
                )
            }
            "--filter" => args.filter = Some(it.next().expect("--filter TXT")),
            q if q.starts_with('/') => args.queries.push(q.to_string()),
            other => panic!(
                "argumento desconocido: {other}
(en Git Bash las direcciones /... se convierten en rutas: usa PowerShell o MSYS_NO_PATHCONV=1)"
            ),
        }
    }
    args
}

fn encode(addr: &str) -> Vec<u8> {
    rosc::encoder::encode(&OscPacket::Message(OscMessage {
        addr: addr.to_string(),
        args: vec![],
    }))
    .expect("codificar OSC")
}

fn fmt_arg(a: &OscType) -> String {
    match a {
        OscType::Int(i) => format!("i:{i}"),
        OscType::Float(f) => format!("f:{f:.4}"),
        OscType::String(s) => format!("s:{s:?}"),
        OscType::Blob(b) => {
            let head: Vec<String> = b.iter().take(16).map(|x| format!("{x:02x}")).collect();
            format!(
                "b:{}B[{}{}]",
                b.len(),
                head.join(" "),
                if b.len() > 16 { " ..." } else { "" }
            )
        }
        other => format!("{other:?}"),
    }
}

fn print_packet(p: &OscPacket, start: Instant, filter: Option<&str>) {
    match p {
        OscPacket::Message(m) => {
            if filter.is_some_and(|f| !m.addr.contains(f)) {
                return;
            }
            let args: Vec<String> = m.args.iter().map(fmt_arg).collect();
            println!(
                "{:>8.3}s  {}  {}",
                start.elapsed().as_secs_f32(),
                m.addr,
                args.join("  ")
            );
        }
        OscPacket::Bundle(b) => b
            .content
            .iter()
            .for_each(|p| print_packet(p, start, filter)),
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let args = parse_args();

    let (mixer_ip, local) = match args.ip {
        Some(ip) => (ip, None),
        None => {
            let discovery = OscDiscovery::broadcast();
            let found = discovery
                .discover(Duration::from_secs(2))
                .await
                .expect("descubrimiento");
            let Some(info) = found.first() else {
                eprintln!("no se ha encontrado ninguna mesa (prueba con --ip)");
                return;
            };
            println!("mesa: {info}");
            (info.ip(), discovery.local_addr_for(info.ip()))
        }
    };

    let bind = SocketAddr::new(local.unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED)), 0);
    let socket = UdpSocket::bind(bind).await.expect("bind UDP");
    let mixer = SocketAddr::new(mixer_ip, XAIR_PORT);
    socket.connect(mixer).await.expect("connect UDP");
    println!(
        "escuchando {mixer} desde {}",
        socket.local_addr().expect("local_addr")
    );

    socket
        .send(&encode("/xremote"))
        .await
        .expect("enviar /xremote");
    // La mesa descarta consultas enviadas en rafaga: espaciarlas.
    for q in &args.queries {
        socket.send(&encode(q)).await.expect("enviar consulta");
        tokio::time::sleep(QUERY_GAP).await;
    }

    let start = Instant::now();
    let deadline = (args.secs > 0).then(|| start + Duration::from_secs(args.secs));
    let mut keepalive = tokio::time::interval(KEEPALIVE_INTERVAL);
    keepalive.tick().await;
    let mut buf = vec![0u8; 65_536];

    loop {
        let remaining = deadline.map(|d| d.saturating_duration_since(Instant::now()));
        if remaining == Some(Duration::ZERO) {
            break;
        }
        let sleep = tokio::time::sleep(remaining.unwrap_or(Duration::from_secs(3600)));
        tokio::select! {
            _ = sleep => if deadline.is_some() { break },
            _ = keepalive.tick() => {
                socket.send(&encode("/xremote")).await.expect("renovar /xremote");
            }
            r = socket.recv(&mut buf) => match r {
                Ok(n) => match rosc::decoder::decode_udp(&buf[..n]) {
                    Ok((_, packet)) => print_packet(&packet, start, args.filter.as_deref()),
                    Err(e) => println!("paquete no OSC ({n} bytes): {e:?}"),
                },
                Err(e) => println!("error de recepcion: {e}"),
            },
        }
    }
}

# Spec 002: Conectar y controlar faders y mutes de las entradas

- Issue: [#2](https://github.com/marragar/xair18-control/issues/2)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: implementada
- Autor: claude-code/opus-5.5
- Fecha: 2026-12-08
- Conocimiento relacionado: [/protocol/channel-addresses.md](../../docs/knowledge/protocol/channel-addresses.md), [/protocol/keepalive.md](../../docs/knowledge/protocol/keepalive.md), [/protocol/fader-curve.md](../../docs/knowledge/protocol/fader-curve.md)
- ADR relacionados: [0002](../../docs/adr/0002-arquitectura-hexagonal-por-crates.md), [0004](../../docs/adr/0004-frontend.md)
- Depende de: [001-discovery](../001-discovery/spec.md)

## Problema

Tras encontrar el mezclador (spec 001), el usuario necesita controlarlo. El
minimo util es mover el fader y el mute de cada entrada y ver los cambios que
otros hagan (la propia mesa, Mixing Station, la app oficial) sin recargar.

## Historias de usuario

- Como tecnico, quiero conectarme a un mezclador de la lista con un clic.
- Como tecnico, quiero ver las 16 entradas con su fader (en dB) y su mute
  tal como estan en la mesa.
- Como tecnico, quiero mover un fader o pulsar mute y que la mesa cambie.
- Como tecnico, quiero que si alguien cambia un fader desde otro dispositivo,
  mi pantalla lo refleje.

## Alcance

### Incluido

- Conectar / desconectar de un mezclador por IP.
- Lectura inicial de fader y mute de las entradas 1..=16.
- Mover fader (valor normalizado) y alternar mute.
- Suscripcion `/xremote` renovada periodicamente y reenvio de eventos de
  fader/mute al frontend.

### Excluido

- Nombres de canal, master LR, buses, aux, retornos de FX (specs futuras).
- Medidores, EQ, dinamica, escenas.
- Reconexion automatica.

## Requisitos funcionales

- **RF-1**: Comando `connect_mixer(ip: String)`: abre la conexion (ligando el
  socket a la interfaz local por la que respondio el mezclador en la busqueda,
  RF-10 de la spec 001; si no se conoce, la que elija el sistema), arranca el
  keepalive y la escucha de eventos. Si ya habia una conexion, la cierra antes.
- **RF-2**: Comando `disconnect_mixer()`: para keepalive y escucha.
- **RF-3**: Comando `get_input_channels() -> ChannelStateDto[]` con
  `{ channel, fader, db, muted }` de las entradas 1..=16 (caso de uso
  `GetChannelState`).
- **RF-4**: Comando `set_fader(channel: u8, value: f32)` (caso de uso
  `SetChannelFader`). Valor fuera de `0..=1` es error.
- **RF-5**: Comando `toggle_mute(channel: u8) -> bool` que devuelve el nuevo
  estado `muted` (caso de uso `ToggleMute`).
- **RF-6**: Los eventos del mezclador se emiten al frontend como evento Tauri
  `mixer-event` con `MixerEventDto` (caso de uso `NextMixerEvent`).
- **RF-7**: Mientras el usuario arrastra un fader, los eventos de ese canal no
  mueven el fader en pantalla.
- **RF-8**: Cualquier comando sin conexion activa devuelve error legible.

## Requisitos no funcionales

- **RNF-1**: Los comandos Tauri solo convierten DTO <-> dominio y llaman a
  casos de uso (CLAUDE.md, regla 5).
- **RNF-2**: Mover un fader no debe bloquear la UI ni acumular latencia
  perceptible.
- **RNF-3**: Casos de uso probados con `infra-fake`.

## Criterios de aceptacion

- **CA-1**: Dado un XR18 descubierto, al pulsar "Conectar" veo 16 tiras con
  los valores que muestra la mesa.
- **CA-2**: Al mover el fader 1 en la app, el fader 1 cambia en la mesa (o en
  Mixing Station) y el valor en dB coincide (+-0.5 dB).
- **CA-3**: Al pulsar mute en la app, el canal se silencia en la mesa.
- **CA-4**: Al mover un fader desde otro dispositivo, la app lo refleja en
  menos de 1 s.
- **CA-5**: Tras 1 minuto sin tocar nada, CA-4 sigue funcionando (keepalive).

## Preguntas abiertas

- Devuelve la mesa eco de nuestros propios `set` estando suscritos? (si es asi,
  puede causar saltos al arrastrar; RF-7 lo mitiga).

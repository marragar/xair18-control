# Plan 002: Conectar y controlar faders y mutes

Spec: [spec.md](spec.md)

## application

- `GetChannelState` -> `ChannelSnapshot { fader, mute }` usando `get_fader` y
  `get_mute` del `MixerPort`.
- `NextMixerEvent` envuelve `MixerPort::next_event` para que la capa Tauri no
  llame puertos directamente.

## app Tauri (`src-tauri/src`, raiz de composicion)

- `state.rs`: `AppState` con `DiscoverMixers<OscDiscovery>` y una sesion
  opcional `Arc<Session>` (mixer + casos de uso + handles de keepalive y
  escucha de eventos). Mutex de tokio solo para cambiar la sesion; los
  comandos clonan el `Arc` y sueltan el lock antes de hablar con la mesa.
- `dto.rs`: DTOs serde (`MixerInfoDto`, `ChannelStateDto`, `MixerEventDto`).
  El dominio no conoce serde.
- `commands.rs`: comandos finos de spec 001 y 002.
- Bucle de eventos: tarea que llama `NextMixerEvent` y emite `mixer-event`.
  Termina con `PortError::NotConnected` o al abortar la sesion.

## frontend (`src/`)

- `lib/mixer-client.ts`: unico sitio que usa `invoke`/`listen`.
- `lib/stores/discovery.svelte.ts` y `lib/stores/mixer.svelte.ts` (runes).
- Componentes: `DiscoveryView`, `MixerView`, `ChannelStrip`.
- El fader es un `<input type="range">` vertical; `dragging` por canal para
  RF-7.

## Riesgos

- Sin compilar todavia (no hay toolchain): esperar ajustes de tipos/lints.
- Eco de nuestros propios mensajes (pregunta abierta de la spec).

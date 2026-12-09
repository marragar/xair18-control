# Tareas 002: Conectar y controlar faders y mutes

Spec: [spec.md](spec.md) | Plan: [plan.md](plan.md)

Nota: escrito **sin compilar** (no habia toolchain). Primero T0 de la spec 001.

## application

- [x] T1: `GetChannelState` + `ChannelSnapshot`.
- [x] T2: `NextMixerEvent`.
- [x] T3: Tests con `FakeMixer` para T1 y T2.

## app Tauri

- [x] T4: `AppState` + `Session` (keepalive + bucle de eventos).
- [x] T5: DTOs y comandos `connect_mixer`, `disconnect_mixer`,
  `get_input_channels`, `set_fader`, `toggle_mute`.
- [x] T6: Emision de `mixer-event`.

## frontend

- [x] T7: `mixer-client.ts` + store `mixer`.
- [x] T8: `MixerView` + `ChannelStrip` con `dragging` (RF-7).

## Verificacion con hardware

- [x] T9: CA-1..CA-5 con un XR18V2 real (fw 1.19), 2026-12-08: verificados
  por un humano con la app y Mixing Station en paralelo.
- [ ] T10: Responder la pregunta del eco y documentarla en
  `docs/knowledge/protocol/keepalive.md` (o un concepto nuevo). No bloquea:
  al arrastrar no se observan saltos.
- [x] T11: Actualizar `docs/knowledge` (status/verified) y `log.md`.
- [x] T12: Cambiar el estado de la spec a "implementada".

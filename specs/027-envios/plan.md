# Plan 027: Envios de canal a buses

Spec: [spec.md](spec.md)

## Enfoque

Dominio `BusId` y `SendTap`; puerto `get/set_send_level` y `get/set_send_tap`; OSC `/ch/NN/mix/0B/level` y `/tap` (verificadas en entradas). Un control horizontal comun (`Level.svelte`) con la misma proteccion que los faders.

## Cambios por capa

- domain: `send.rs`.
- application: puerto, `SetSendLevel`, `SetSendTap`, `GetSends`.
- infra: OSC y fake.
- tauri: `get_channel_sends`, `get_bus_sends`, `set_send_level`, `set_send_tap`; eventos `send` y `tap`.
- frontend: `SendsCard.svelte`, `Level.svelte`, selector en `MixerView.svelte`, `ChannelStrip.svelte`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

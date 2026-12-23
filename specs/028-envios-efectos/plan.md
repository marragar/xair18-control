# Plan 028: Envios de canal a efectos

Spec: [spec.md](spec.md)

## Enfoque

En la mesa son los envios 07..10 de la tira. En el codigo van aparte de los
de buses (`FxId`, no `BusId`): enlazar, copiar o dar una escucha a un musico
solo tiene sentido con un bus, y asi el movil no puede llegar a ellos.

## Cambios por capa

- domain: `FxId`, `ChannelId::has_fx_sends`.
- application: `get/set_fx_send_level` y `get/set_fx_send_tap` en el puerto; `FxSends`; dos eventos.
- infra: OSC (`/mix/07..10/{level,tap}`) y fake.
- tauri: `get_channel_fx_sends`, `get_fx_sends`, `set_fx_send_level`, `set_fx_send_tap`; eventos `fxsend` y `fxtap`.
- frontend: `SendsCard.svelte`, selector «Faders» de `MixerView.svelte`, `ChannelStrip.svelte`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; direcciones OSC en `address.rs`; frontend
  en navegador sin ventana con Tauri simulado (1440 y 390 px).

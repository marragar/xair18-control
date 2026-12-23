# Plan 013: Paneo de las entradas

Spec: [spec.md](spec.md)

## Enfoque

Un `Pan` de dominio (0..1, centro 0.5) por el mismo camino que el fader.

## Cambios por capa

- domain: `Pan`.
- application: puerto y `SetChannelPan`.
- infra-osc: `mix/pan` (ver /protocol/channel-processing.md).
- app: `set_pan`.
- frontend: `PanControl.svelte` y `Panorama.svelte`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

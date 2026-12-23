# Plan 012: Nombre y color de canal

Spec: [spec.md](spec.md)

## Enfoque

El mismo camino que fader y mute: puerto, casos de uso, comandos y store. Las tiras pasan a identificarse por texto (`ch1`) para admitir despues buses, retornos y LR.

## Cambios por capa

- domain: `ChannelColor`; `ChannelName` ya existia.
- application: `MixerPort` lee y escribe nombre y color; `SetChannelName`, `SetChannelColor`.
- infra-osc: `config/name`, `config/color`; las consultas se reintentan.
- app: `get_strips`, `set_name`, `set_color`.
- frontend: cabecera de tira y `ChannelView.svelte`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

# Plan 016: Fader, mute y paneo de los 6 buses

Spec: [spec.md](spec.md)

## Enfoque

Los buses son tiras (`ChannelKind::Bus`); el enlace se lee de `/config/buslink/N-M`.

## Cambios por capa

- domain: `ChannelKind::Bus`.
- application: `get_bus_link`, `BusLinkChanged`.
- infra-osc: prefijo `/bus/N`, `/config/buslink/N-M`.
- frontend: capas en `strips.ts` y selector en `MixerView`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

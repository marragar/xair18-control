# Plan 018: Tiras de aux in y retornos de efectos

Spec: [spec.md](spec.md)

## Enfoque

Las direcciones `/rtn` ya estaban en el adaptador; se anaden a la lista de tiras.

## Cambios por capa

- domain: `ChannelId::strips` incluye aux y FX.
- app: identificadores `aux`, `fx1`..`fx4`.
- frontend: capa «Retornos».

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

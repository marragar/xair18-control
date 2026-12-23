# Plan 014: Solo y quitar todos los solos

Spec: [spec.md](spec.md)

## Enfoque

Interruptores `/-stat/solosw/NN` (verificados para las entradas). El dominio dice que tiras tienen solo.

## Cambios por capa

- domain: `ChannelId::has_solo`.
- application: puerto, `SetSolo`, `ClearSolos`.
- infra-osc: `/-stat/solosw/NN`; quitar todos envia 0 a los indices 01..50 con pausas.
- app: `set_solo`, `clear_solos`.
- frontend: boton en la tira y en la barra superior.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

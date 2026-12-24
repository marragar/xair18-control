# Plan 015: Ganancia de preamp y 48 V

Spec: [spec.md](spec.md)

## Enfoque

El previo de la mesa se numera por entrada fisica (`/headamp/NN`), no por canal. Para no dar 48 V a la entrada equivocada, la app solo actua cuando ambos coinciden.

## Cambios por capa

- domain: `Gain`, `ChannelId::preamp`.
- application: `SetGain`, `SetPhantom`, lectura de `insrc`.
- infra-osc: `/headamp/NN/{gain,phantom}`, `/ch/NN/config/insrc`.
- frontend: `PreampCard.svelte`, aviso en `ChannelStrip`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

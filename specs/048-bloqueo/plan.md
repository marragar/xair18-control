# Plan 048: Modo bloqueado en un bus

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend: `lockedBus` en los ajustes guardados y una pantalla aparte que reutiliza `MonitorMix.svelte`.

## Cambios por capa

- frontend: `LockedView.svelte`, `App.svelte`, `MonitorView.svelte`, `settings.svelte.ts`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

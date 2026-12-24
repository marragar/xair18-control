# Plan 063: Macros

Spec: [spec.md](spec.md)

## Enfoque

Los pasos se ejecutan en `application`, donde esta la curva del fader, y cada
uno devuelve como estaba y como queda para poder deshacerlo. El disparador se
vigila en el frontend, que es quien tiene el estado de las tiras al dia.

## Cambios por capa

- **application**: `macros.rs`.
- **app Tauri**: `run_steps`, `StepDto`.
- **frontend**: `macros.svelte.ts`, `MacrosCard`, `MacroEditor`, `Modal`.

## Pruebas

Casos de uso contra `infra-fake` y navegador sin ventana.

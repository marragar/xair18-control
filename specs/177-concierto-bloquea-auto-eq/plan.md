# Plan 177: El modo concierto bloquea Auto EQ de sala

Spec: [spec.md](spec.md)

## Enfoque

Igual que en la spec 073: comprobacion en el store que escribe en la mesa
(`room.svelte.ts`) y controles desactivados en `AutoEqCard.svelte`. Sin cambios
en Rust.

## Estrategia de pruebas

Navegador sin ventana con Tauri simulado.

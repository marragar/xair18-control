# Plan 181: Recordar la direccion del codigo QR

Spec: [spec.md](spec.md)

## Enfoque

Un ajuste mas (`serveAddress`) en `settings.svelte.ts`, que usa
`MusiciansView.svelte`. Sin cambios en Rust.

## Estrategia de pruebas

Navegador sin ventana con Tauri simulado y dos direcciones.

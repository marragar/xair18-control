# ADR 0001: Tauri 2 como plataforma de la aplicacion

- Estado: aceptado
- Fecha: 2026-12-08

## Contexto

Queremos una app de escritorio multiplataforma (Windows, macOS, Linux) que
hable OSC/UDP con un X Air en la red local, con interfaz rica (faders,
medidores) y binarios pequenos. El protocolo necesita sockets UDP, broadcast y
tareas en segundo plano (keepalive), cosa que un navegador no permite.

## Decision

Usar Tauri 2: backend en Rust (red, protocolo, logica) y frontend web en el
webview del sistema. El frontend solo llama a comandos Tauri; nunca abre
sockets.

## Alternativas consideradas

- Electron: mas pesado (Chromium + Node embebidos), y la logica de red quedaria
  en Node.
- App nativa (egui, Qt): mas trabajo de UI, menos reutilizable.
- Web pura: imposible (sin UDP en el navegador).

## Consecuencias

- Binario pequeno y backend tipado y testeable en Rust.
- Hay que mantener dos toolchains (Rust y Node).
- La frontera backend/frontend son los comandos y eventos Tauri: deben ser
  finos (ver ADR 0002).
- Tauri 2 tambien abre la puerta a movil (iOS/Android) mas adelante.

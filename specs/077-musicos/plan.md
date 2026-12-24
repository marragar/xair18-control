# Plan 077: Músicos conectados: invitar y dar permisos

Spec: [spec.md](spec.md)

## Enfoque

El registro de invitaciones y moviles esta en el adaptador del servidor (`server/book.rs`); las reglas sobre la mesa siguen en `MusicianMix`, que recibe el `Grant` de cada movil. El QR se genera en Rust como SVG.

## Cambios por capa

- **app**: `server/book.rs` (moviles, permisos, pausa), protocolo (`hello` repetido, `denied`), comandos `server_qr`, `musician_rules`, `musician_pause`, `musician_remove`, `musician_own`.
- **frontend**: vista "Musicos", avisos de permisos en el movil, ajuste `ownChannels`, boton en "Escuchas".

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

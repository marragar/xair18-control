# Plan 101: Avisos del musico al tecnico

Spec: [spec.md](spec.md)

## Enfoque

El aviso vive en el registro del servidor (`server/book.rs`), junto a los moviles. El movil lo manda con la orden `notify` y lo ve de vuelta en el `hello`. La ventana se entera con el evento `musicians-changed`.

## Cambios por capa

- **app**: `Problem` y `Notice` en `server/book.rs`, orden `notify`, comando `notice_seen`, evento `musicians-changed`.
- **frontend**: `NotifyTech.svelte`, boton en `TopBar`, lista en `MusiciansView`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

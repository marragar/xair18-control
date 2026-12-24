# Plan 086: Copias automaticas y registro de cambios

Spec: [spec.md](spec.md)

## Enfoque

El registro vive en el backend: el hub de la spec 076 ya sabe de quien es cada cambio.
Las copias automaticas las pide la ventana con un temporizador y usan la lectura y el
formato de la spec 046.

## Cambios por capa

- application: `journal.rs` con `Journal`, que junta los cambios seguidos y las cargas.
- tauri: el hub distingue lo que la app cambia sola (`LINKED`) y en bloque (`BULK`), y
  recuerda la escucha de cada movil; `read_copy`, `save_auto_copy` y `get_journal`.
- frontend: `CopiesCard` con el intervalo y las automaticas, `JournalCard.svelte`,
  temporizador en `App.svelte`, ajuste `autoCopy`.

## Estrategia de pruebas

- `Journal` y la carpeta con tests; navegador simulado a 1440 y 390 px.

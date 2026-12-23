# Plan 100: Mas de mi en la escucha del musico

Spec: [spec.md](spec.md)

## Enfoque

`MusicianMix::more_of_me` lee los envios de su bus y escribe los que cambian, con el mismo `Grant` que el resto de ordenes del musico. El movil usa la orden `more_of_me` del servidor y el modo bloqueado del ordenador, el comando del mismo nombre.

## Cambios por capa

- **application**: `MusicianMix::more_of_me` y `Nudge`.
- **app**: comando `more_of_me`, orden del servidor y `NudgeDto`.
- **frontend**: `MoreOfMe.svelte` en `LockedView`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

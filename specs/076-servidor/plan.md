# Plan 076: Servir la escucha de cada músico desde el ordenador

Spec: [spec.md](spec.md)

## Enfoque

El servidor es un adaptador de entrada en la app de Tauri (axum): convierte mensajes y llama a los casos de uso. Las reglas viven en `application` (`MusicianMix`). `Observed` envuelve el puerto y avisa de las escrituras, porque la mesa no devuelve eco a quien escribe; un `Hub` reparte los avisos a la ventana y a los moviles. En el frontend, el segundo transporte queda dentro de `mixer-client.ts`.

## Cambios por capa

- **application**: `Observed`, `Grant`, `MusicianMix`, `StripLabel`.
- **app**: `hub.rs`, `server/` (protocolo, invitaciones, direcciones, ficheros), sesion compartida y comandos `server_start`, `server_stop`, `server_status`.
- **frontend**: `remote.ts`, `RemoteView`, `MusiciansView`, stores `remote` y `server`; `setSendLevel` devuelve lo que se ha puesto.
- **docs**: ADR 0006 (propuesto).

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

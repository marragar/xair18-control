# Plan 060: Copiar, reiniciar y enlazar escuchas

Spec: [spec.md](spec.md)

## Enfoque

La regla vive en `application/src/mixes.rs`: `Links` guarda los enlaces y `TechnicianMix` escribe y los propaga. Los faders y envios de la ventana pasan por ahi, de uno en uno. Lo que cambia solo se escribe con origen "mesa", para que la ventana tambien lo reciba. Los enlaces se guardan en los ajustes y se mandan a la app al arrancar.

## Cambios por capa

- **application**: `Links`, `TechnicianMix`, `Grant::locked`.
- **app**: comandos `set_links`, `copy_mix` y `reset_mix`; `locked` en el `hello`.
- **frontend**: `CopyMixes.svelte`, `ToolsView.svelte`, `LinkBanner.svelte`, store `links`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

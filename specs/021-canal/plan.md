# Plan 021: Vista de detalle de canal

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend. La lista de bloques por tipo de tira vive en `strips.ts` y el bloque abierto en el store de navegacion.

## Cambios por capa

- frontend: `ChannelView.svelte`, `strips.ts` (`stripBlocks`), `nav.svelte.ts`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

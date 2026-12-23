# Plan 047: Vista de un bus con sus envios

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend, sobre los envios de la spec 027. La mezcla del bus es un componente aparte (`MonitorMix.svelte`) para reutilizarlo en el modo bloqueado.

## Cambios por capa

- frontend: `MonitorView.svelte`, `MonitorMix.svelte`, `strips.ts` (`displayName`), `nav.svelte.ts`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

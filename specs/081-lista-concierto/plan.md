# Plan 081: Lista del concierto

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend: la mesa ya sabe cargar escenas (spec 043) y la lista es de este
dispositivo.

## Cambios por capa

- frontend: `stores/setlist.svelte.ts` (lista en `localStorage`), `ConcertList.svelte`,
  `ToolsView.svelte` con menu (`nav.tool`), y `scenes.load` admite cargar en concierto y
  dice si ha cargado.

## Estrategia de pruebas

- Navegador simulado a 1440 y 390 px.

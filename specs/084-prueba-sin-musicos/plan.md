# Plan 084: Prueba sin musicos

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend: la fuente de cada canal ya es un parametro (spec 054).

## Cambios por capa

- **frontend**: `params.applyMany` (lo que hacia `apply`, para varias tiras),
  `stores/virtual-check.svelte.ts` (lo anotado, en `localStorage`) y
  `VirtualCheckCard.svelte`.

## Estrategia de pruebas

Navegador con una mesa simulada, incluida una recarga a media prueba; y los
presets, que comparten `applyMany`.

## Riesgos y alternativas

- Lo anotado vive en un dispositivo: apagar la prueba desde otro deja todo en
  analogica.

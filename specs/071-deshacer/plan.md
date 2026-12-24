# Plan 071: Deshacer cambios

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend. Los dos stores que cambian la mesa apuntan cada cambio en
`stores/history.svelte.ts`: como estaba, como queda y como volver. Al deshacer se
compara lo que hay ahora con lo que se dejo; si no coincide, lo ha tocado otro.
Se compara con algo de margen, porque la mesa redondea.

## Cambios por capa

- `stores/history.svelte.ts` (nuevo), `mixer.svelte.ts` y `params.svelte.ts`.
- `TopBar.svelte`, `EqCurve.svelte`, `EqCard.svelte`, `shortcuts.ts`.

## Estrategia de pruebas

- Navegador simulado: criterios de aceptacion, tambien con cambios de otro
  dispositivo y con la mesa rechazando el cambio, a 1440 y 390 px.

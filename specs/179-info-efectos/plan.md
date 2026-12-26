# Plan 179: Informacion y dibujo de cada efecto

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend. `effect-info.ts` con los textos, `effect-art.ts` con los dibujos en
SVG (sustituye a `effectDrawing`) y `EffectArt.svelte` para pintarlos.

## Cambios por capa

- **frontend**: catalogo (boton de informacion y ficha), `EffectsView` (ficha del
  cargado).

## Conocimiento

`protocol/effects.md`: en que equipo se inspira cada algoritmo (`draft`).

## Estrategia de pruebas

Navegador sin ventana con la mesa simulada: los 61 dibujos y textos, la ficha,
modo concierto y 390 px.

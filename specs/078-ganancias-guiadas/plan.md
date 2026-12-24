# Plan 078: Ganancias guiadas

Spec: [spec.md](spec.md)

## Enfoque

La regla (cuanto subir o bajar) es del dominio; los picos los junta el frontend
con los medidores de las tiras, que ya llegan.

## Cambios por capa

- domain: `Gain::advise` y `GainAdvice`.
- app: comando `advise_gains`.
- frontend: `gain-guide.svelte.ts` y `GainGuideCard.svelte`.
- application e infra: nada.

## Conocimiento (docs/knowledge)

- `/meters/1` se toma antes del fader; sin verificar si tambien antes del mute y
  del gate.

## Estrategia de pruebas

Dominio y navegador sin ventana. Con la mesa, ver tareas.

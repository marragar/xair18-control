# Plan 024: Compresor de canal

Spec: [spec.md](spec.md)

## Enfoque

Diecisiete parametros mas ([ADR 0007](../../docs/adr/0007-parametros-genericos.md)).
La curva se calcula en el frontend: es un dibujo, no cambia lo que se envia.

## Cambios por capa

- domain: `ParamBlock::Comp` y sus parametros.
- infra-osc: `/ch/NN/dyn/...`.
- tauri: nombres `comp.*`.
- frontend: `dynamics.ts` (`compressorOutput`), `CompCurve.svelte`,
  `CompCard.svelte`.

## Estrategia de pruebas

- Dominio: escalas. Navegador simulado a 1440 y 390 px, con los puntos de la
  curva comprobados.

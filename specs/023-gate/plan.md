# Plan 023: Gate

Spec: [spec.md](spec.md)

## Enfoque

Doce parametros mas ([ADR 0007](../../docs/adr/0007-parametros-genericos.md)) y su
tarjeta. La grafica usa los medidores que ya llegan (`strips`); se guarda el
historial solo mientras se ve.

## Cambios por capa

- domain: `ParamBlock::Gate` y sus parametros.
- infra-osc: `/ch/NN/gate/...`.
- tauri: nombres `gate.*`.
- frontend: `GateCard.svelte`, `LevelHistory.svelte`, `ParamSelect.svelte` y
  `KeyFilter.svelte` (los tres ultimos los usa tambien el compresor).

## Estrategia de pruebas

- Dominio: escalas. Navegador simulado a 1440 y 390 px.

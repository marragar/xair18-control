# Plan 035: Reduccion de ganancia de gate y compresor

Spec: [spec.md](spec.md)

## Enfoque

Un bloque de medidores mas, `/meters/6`, por el camino de la spec 030. No se sabe
si la mesa manda la reduccion en negativo o en positivo: se usa el valor
absoluto, que vale para los dos casos.

## Cambios por capa

- domain: `MeterBlock::Dynamics`, `MeterPoint::{Gate, Comp}`.
- infra-osc: `/meters/6`.
- tauri: bloque `dynamics`, puntos `gate:ch1`, `comp:bus1`...
- frontend: `meters.reduction`, `ReductionBar.svelte`, `LevelHistory.svelte`.

## Estrategia de pruebas

- Dominio: reparto del bloque. Navegador simulado, midiendo la barra y la carga
  del hilo principal.

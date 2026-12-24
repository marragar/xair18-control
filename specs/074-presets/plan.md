# Plan 074: Presets de canal y comparar antes y ahora

Spec: [spec.md](spec.md)

## Enfoque

Un preset es una lista de valores por parametro ([ADR 0007](../../docs/adr/0007-parametros-genericos.md)),
asi que aplicar, deshacer y comparar es lo mismo: dejar un conjunto de valores. Va
en el frontend; en la mesa solo se escribe lo que cambia.

## Cambios por capa

- infra-osc: `OscMixer::send` espacia los envios.
- frontend: `presets.ts` (los de la app), `stores/presets.svelte.ts` (propios y
  aplicar), `stores/compare.svelte.ts`, `PresetBar.svelte`; `params.apply`.

## Estrategia de pruebas

- infra-osc: loopback, midiendo que veinte envios a la vez salen separados.
- Navegador simulado: criterios de aceptacion a 1440 y 390 px.

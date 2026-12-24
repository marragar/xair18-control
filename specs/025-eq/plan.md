# Plan 025: EQ parametrica de canal con curva

Spec: [spec.md](spec.md)

## Enfoque

Parametros genericos ([ADR 0007](../../docs/adr/0007-parametros-genericos.md)); los
de una banda llevan su `EqBand`. La curva es la suma de filtros analogicos de
segundo orden y se calcula en el frontend desde la posicion de cada control, que
es lo que sigue al dedo.

## Cambios por capa

- domain: `EqBand`, `ParamBlock::Eq` y sus parametros.
- infra-osc: `/eq/on` y `/eq/N/{type,f,g,q}`.
- tauri: nombres `eq.on` y `eq.N.{type,freq,gain,q}`.
- frontend: `eq.ts` (respuesta), `EqCurve.svelte`, `EqCard.svelte`.

## Estrategia de pruebas

- Dominio: escalas (el Q va al reves) y que tiras lo tienen. Navegador simulado a
  1440 y 390 px, arrastrando con raton.

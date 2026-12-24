# Plan 026: EQ de 6 bandas, grafico y compresor de buses y LR

Spec: [spec.md](spec.md)

## Enfoque

Mas parametros genericos ([ADR 0007](../../docs/adr/0007-parametros-genericos.md)):
dos bandas mas de EQ, `eq.mode`, las 31 ganancias del grafico y el compresor en
tiras que no lo tenian. Copias, deshacer y diferencias los recorren solos.

## Cambios por capa

- domain: `EqBand` de 1 a 6 (entradas y retornos, las 4 primeras), `Param::EqMode`,
  `Param::GeqGain(GeqBand)` y `ParamBlock::Geq`.
- infra-osc: `/eq/mode`, `/eq/5..6/...` y `/geq/{20..20k}` en `/bus/N` y `/lr`.
- tauri: nombres `eq.mode` y `geq.1`..`geq.31`; bloque `geq`.
- frontend: `EqCard` con 4 o 6 bandas y selector, `GeqEditor.svelte`,
  `CompCard` sin escucha en el principal, textos en `controls.ts`.

## Conocimiento (docs/knowledge)

- `channel-processing.md`: nombres y escala del grafico, `eq/mode`. Sigue `draft`.

## Estrategia de pruebas

- Dominio: que tiene cada tira. infra-osc: direcciones de ida y vuelta. Copia de
  la mesa contra `infra-fake`. Navegador simulado a 1440 y 390 px.

## Riesgos y alternativas

- Las direcciones salen de un programa de la comunidad y no se han probado. Lo que
  la mesa no conteste se omite (spec 022).
- Leer la mesa entera (copias y «que ha cambiado») tarda mas: unos 500 valores mas.

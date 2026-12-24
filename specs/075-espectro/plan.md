# Plan 075: Espectro de la senal en el canal

Spec: [spec.md](spec.md)

## Enfoque

Un bloque de medidores mas, `/meters/4`, por el camino de la spec 030, y una
orden nueva para elegir que analiza la mesa (`/-stat/rta/source`).

## Cambios por capa

- domain: `MeterBlock::Rta` y `MeterPoint::Spectrum` (100 valores).
- application: puerto `set_analyzer` y `AnalyzeStrip`.
- infra-osc: `/meters/4` y `/-stat/rta/source` con el numero de cada tira.
- infra-fake: recuerda la tira analizada.
- tauri: comando `set_analyzer`, bloque `rta`.
- frontend: `Spectrum.svelte` (la forma), `SpectrumPanel.svelte` (Previo y Gate),
  ajuste `spectrum`.

## Conocimiento (docs/knowledge)

- `meters.md`: direccion de la fuente del analizador y su numeracion. Sigue `draft`.

## Estrategia de pruebas

- Dominio: reparto del bloque. infra-osc: un numero distinto por tira. Navegador
  simulado a 1440 y 390 px, mandando tramas.

## Riesgos y alternativas

- La numeracion solo la ha comprobado un tercero para las 16 entradas. Si falla en
  el resto, se cambia una funcion.
- Elegir la fuente cambia tambien lo que ensena otra app abierta.

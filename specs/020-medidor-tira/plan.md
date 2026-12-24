# Plan 020: Medidor de nivel en cada tira

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend. `Meter.svelte` pinta barras a partir de los dB; `ChannelStrip`
pide el bloque `strips` mientras esta montada. Para hacerle sitio, el recorrido
del fader se desplaza 10 px a la derecha.

La barra es un degradado fijo que se recorta (`clip-path`), para no recalcular la
disposicion 20 veces por segundo en cada tira.

## Cambios por capa

- frontend: `meter.ts` (escala), `Meter.svelte`, `ChannelStrip.svelte`.

## Estrategia de pruebas

- Navegador con Tauri simulado (1440 y 390 px).

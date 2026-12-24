# Plan 034: Picos y saturacion

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend. Los picos se calculan en el store de medidores al llegar cada
lectura, no en cada componente: asi son los mismos en la tira y en Niveles, y no
se pierden al cambiar de seccion.

## Cambios por capa

- frontend: `meters.svelte.ts` (`reading` con niveles, picos y saturacion),
  `Meter.svelte`, `MetersView.svelte`, ajuste `peakHold`.

## Estrategia de pruebas

- Navegador simulado: golpe corto y tiempos de retencion, a 1440 y 390 px.

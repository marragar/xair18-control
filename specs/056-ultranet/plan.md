# Plan 056: Ultranet

Spec: [spec.md](spec.md)

## Enfoque

Un tipo de salida mas sobre lo de la [spec 055](../055-salidas/plan.md).

## Cambios por capa

- domain: `OutputKind::P16`, con las mismas senales que las aux.
- infra: `/routing/p16/NN/src`.
- frontend: pestana «Ultranet».

## Riesgos

- La tabla de senales es de la comunidad y la escritura no esta probada.

## Estrategia de pruebas

- Direccion en `address.rs`; frontend en navegador sin ventana (1440 y 390 px).

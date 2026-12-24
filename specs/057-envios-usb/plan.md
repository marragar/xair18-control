# Plan 057: Envios USB

Spec: [spec.md](spec.md)

## Enfoque

Un tipo de salida mas sobre lo de la [spec 055](../055-salidas/plan.md).

## Cambios por capa

- domain: `OutputKind::Usb`, con 38 senales (sin los USB).
- infra: `/routing/usb/NN/src`.
- frontend: pestana «USB».

## Riesgos

- La tabla de senales es de la comunidad y la escritura no esta probada.

## Estrategia de pruebas

- Dominio y direccion; frontend en navegador sin ventana (1440 y 390 px).

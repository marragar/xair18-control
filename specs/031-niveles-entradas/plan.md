# Plan 031: Pantalla de niveles: entradas

Spec: [spec.md](spec.md)

## Enfoque

Un bloque mas en el dominio (`MeterBlock::Inputs`, 36 valores) y una pantalla
hecha de grupos: cada grupo es una lista de puntos. Las specs 032 y 033 solo
anaden grupos.

## Cambios por capa

- domain: `MeterBlock::Inputs`, puntos `Input`, `AuxInput` y `UsbInput`.
- infra-osc: `/meters/2`.
- tauri: identificadores `in1..16`, `inaux`, `usb1..18`.
- frontend: `meter-groups.ts`, `MetersView.svelte`, `AppShell.svelte`.

## Estrategia de pruebas

- Dominio: reparto de los 36 valores. Navegador simulado a 1440 y 390 px.

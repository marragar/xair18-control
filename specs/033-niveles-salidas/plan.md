# Plan 033: Pantalla de niveles: mixes y salidas

Spec: [spec.md](spec.md)

## Enfoque

Bloque `MeterBlock::Outputs` (44 valores) y grupos nuevos en `meter-groups.ts`.
Cada medidor dice de que bloque es, porque en la #32 un grupo mezcla dos.

## Cambios por capa

- domain: `Outputs`, puntos `AuxOutput`, `MainOutput`, `P16Output`,
  `UsbOutput` y `Phones`.
- infra-osc: `/meters/5`.
- tauri: `auxout1..6`, `mainout`, `p16-1..16`, `usbout1..18`, `phones`.
- frontend: `meter-groups.ts`, `MetersView.svelte`.

## Estrategia de pruebas

- Dominio: reparto de los 44 valores. Navegador simulado a 1440 y 390 px.

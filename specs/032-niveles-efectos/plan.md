# Plan 032: Pantalla de niveles: efectos

Spec: [spec.md](spec.md)

## Enfoque

Bloque `MeterBlock::Effects` (56 valores) y un grupo mas, que mezcla dos bloques.

## Cambios por capa

- domain: `Effects`, puntos `EffectInput`, `EffectDetail` (los 10 valores sin
  explicar, para no descolocar el resto) y `EffectOutput`.
- infra-osc: `/meters/3`.
- tauri: `fxin1..4`, `fxdetail1..4`, `fxout1..4`.
- frontend: `meter-groups.ts`.

## Estrategia de pruebas

- Dominio: reparto de los 56 valores. Navegador simulado a 1440 y 390 px.

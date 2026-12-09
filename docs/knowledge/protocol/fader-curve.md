---
type: protocol
title: Curva del fader
description: Conversion lineal a tramos entre el valor OSC normalizado del fader y decibelios.
tags: [fader, db, curva]
status: stable
generated:
  by: claude-code/opus-5.5
  at: 2026-12-08T10:00:00Z
verified:
  - {by: "human:ramos", at: 2026-12-08T17:29:00Z}
x-xair-hardware-verified: true
x-xair-code: src-tauri/crates/domain/src/fader.rs
---

# Curva del fader

Por OSC el fader es un float normalizado `0.0..1.0`. La mesa lo muestra en dB
con una curva lineal a cuatro tramos, la misma que el X32:

| Valor normalizado f | dB            | f -> dB           | dB -> f             |
|---------------------|---------------|-------------------|---------------------|
| 0.0                 | -inf          | -                 | -                   |
| (0, 0.0625)         | -90 .. -60    | `f * 480 - 90`    | `(dB + 90) / 480`   |
| [0.0625, 0.25)      | -60 .. -30    | `f * 160 - 70`    | `(dB + 70) / 160`   |
| [0.25, 0.5)         | -30 .. -10    | `f * 80 - 50`     | `(dB + 50) / 80`    |
| [0.5, 1.0]          | -10 .. +10    | `f * 40 - 30`     | `(dB + 30) / 40`    |

Puntos de referencia: `0.0625` = -60 dB, `0.25` = -30 dB, `0.5` = -10 dB,
`0.75` = **0 dB (ganancia unitaria)**, `1.0` = +10 dB.

## Decisiones en el dominio

- `0.0` se trata como -inf dB; cualquier valor `<= -90 dB` se convierte en `0.0`.
- Valores por encima de +10 dB se recortan a `1.0`; NaN es error.
- El tipo `Fader` garantiza `0.0..=1.0`.

## Pendiente de verificar

- El X32 cuantiza el fader a 1024 pasos (`n / 1023`). No sabemos si el X Air
  hace lo mismo; si es asi, leer de vuelta un valor escrito puede devolver uno
  ligeramente distinto.
- Que el primer tramo del X Air empiece realmente en -90 dB.

Relacionado: [Direcciones de canal](/protocol/channel-addresses.md).

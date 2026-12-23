---
type: protocol
title: Direcciones de canal
description: Rutas OSC para fader, mute y nombre de canales de entrada y retornos del X Air 18.
tags: [osc, canales, fader, mute]
status: stable
generated:
  by: claude-code/opus-5.5
  at: 2026-12-08T17:10:00Z
verified:
  - {by: "human:ramos", at: 2026-12-08T17:12:00Z}
  - {by: "claude-code/opus-5.5", at: 2026-12-08T17:12:00Z}
x-xair-hardware-verified: true
x-xair-code: src-tauri/crates/infra-osc/src/address.rs
---

# Direcciones de canal

## Prefijos por tipo de canal

| Canal (dominio)        | Prefijo OSC     | Notas                               |
|------------------------|-----------------|-------------------------------------|
| Entrada 1..16          | `/ch/NN`        | `NN` con dos digitos: `01`..`16`    |
| Entrada auxiliar 17/18 | `/rtn/aux`      | Estereo                             |
| Retorno FX 1..4        | `/rtn/N`        | `N` sin cero a la izquierda         |
| Master L/R             | `/lr`           | Sin verificar (spec 017)            |
| Bus 1..6               | `/bus/N`        | Sin cero a la izquierda. Sin verificar (spec 016). Enlace por pares en `/config/buslink/1-2`, `3-4`, `5-6` |

## Parametros soportados

| Sufijo         | Tipo | Rango / valores                         |
|----------------|------|-----------------------------------------|
| `/mix/fader`   | `f`  | 0.0..1.0, ver [curva](/protocol/fader-curve.md) |
| `/mix/on`      | `i`  | `1` = canal encendido (suena), `0` = mute |
| `/mix/pan`     | `f`  | 0.0..1.0, centro 0.5 |
| `/config/name` | `s`  | Nombre del canal, hasta 12 caracteres   |
| `/config/color` | `i` | Color, 0..15 (ver [procesado de canal](/protocol/channel-processing.md)) |

Ejemplos:

- `/ch/01/mix/fader ,f 0.75` pone el canal 1 a 0 dB.
- `/ch/05/mix/on ,i 0` mutea el canal 5.
- `/rtn/aux/mix/on` sin argumentos consulta el estado del aux.

## Ojo con `mix/on`

El parametro es "on", no "mute": **1 significa NO muteado**. El dominio modela
`Mute` y la inversion se hace solo en `infra-osc` (`codec::on_arg`,
`codec::parse_on`).

## Pendiente de verificar

- Que los retornos FX del XR18 sean `/rtn/1`..`/rtn/4` y el aux `/rtn/aux`.
- Longitud maxima real del nombre y juego de caracteres admitido.
- Si `mix/on` en los retornos se comporta igual que en las entradas.

Relacionado: [Glosario](/glossary.md).

## Verificado con hardware (2026-12-08)

XR18V2, firmware 1.19: `/ch/01..16/mix/fader` responde `,f` con el valor
normalizado y `/ch/01..16/mix/on` responde `,i` (1 = suena). Un canal sin
nombre devuelve `/ch/NN/config/name` con un string vacio. Las direcciones de
retornos (`/rtn/...`) siguen sin verificar.

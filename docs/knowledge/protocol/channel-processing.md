---
type: protocol
title: Procesado de canal
description: Rutas OSC de preamp, filtro low-cut, gate, compresor, EQ, insert, panorama y grupos de las entradas, y que tiene cada tipo de tira.
tags: [osc, eq, compresor, gate, preamp, lowcut, panorama]
status: draft
generated:
  by: claude-code/opus-5.5
  at: 2026-12-09T10:00:00Z
sources:
  - id: xair-api
    resource: https://github.com/onyx-and-iris/xair-api-python
    title: xair-api-python (strip.py, shared.py, bus.py, lr.py, rtn.py, util.py)
x-xair-hardware-verified: false
---

# Procesado de canal

Fuente: una libreria de la comunidad[^xair-api], no el documento oficial (el
`Parameters.txt` oficial no esta publicado). Todo `draft` hasta probarlo.

Regla general del protocolo: los float van normalizados `0.0..1.0` y la mesa
aplica una escala por parametro, lineal (`min + (max-min)*v`) o logaritmica
(`min * (max/min)^v`). Los booleanos son enteros 0/1. Los enumerados, enteros.

## Entradas `/ch/01..16`

| Bloque | Direccion | Valor |
|---|---|---|
| Nombre | `config/name` | string |
| Color | `config/color` | entero (tabla de colores sin confirmar) |
| Fuente | `config/insrc`, `config/rtnsrc` | entero |
| Trim USB | `preamp/rtntrim` | lineal -18..+18 dB |
| Entrada USB | `preamp/rtnsw` | 0/1 |
| Polaridad | `preamp/invert` | 0/1 |
| Low-cut on | `preamp/hpon` | 0/1 |
| Low-cut frecuencia | `preamp/hpf` | log 20..400 Hz |
| Gate | `gate/on`, `mode` (gate, exp2, exp3, exp4, duck), `thr` (-80..0 dB), `range` (3..60), `attack` (0..120), `hold` (log 0.02..2000), `release` (log 5..4000), `keysrc`, `filter/on`, `filter/type`, `filter/f` (log 20..20000 Hz) | |
| Compresor | `dyn/on`, `mode` (comp, exp), `det` (peak, rms), `env` (lin, log), `thr` (-60..0 dB), `ratio` (indice de 1.1, 1.3, 1.5, 2, 2.5, 3, 4, 5, 7, 10, 20, 100), `knee` (0..5), `mgain` (0..24 dB), `attack`, `hold`, `release`, `mix` (0..100 %), `keysrc`, `auto`, `filter/...` | |
| EQ | `eq/on`, `eq/mode` (peq, geq, teq), bandas `eq/1..4/` con `type`, `f` (log 20..20000 Hz), `g` (-15..+15 dB), `q` (log 0.3..10) | 4 bandas |
| Insert | `insert/on`, `insert/sel` | |
| Mezcla | `mix/on`, `mix/fader`, `mix/lr` (asignado a LR) | ver [canales](/protocol/channel-addresses.md) |
| Grupos | `grp/dca`, `grp/mute` | entero |
| Automix | `automix/group`, `automix/weight` (-12..+12 dB) | |

## Diferencias por tipo de tira

| Tira | Que tiene |
|---|---|
| `/rtn/aux`, `/rtn/1..4` | config, preamp, EQ de 4 bandas, mezcla, grupos. Sin gate ni compresor |
| `/bus/1..6` | config, compresor, insert, GEQ, EQ de **6 bandas**, mezcla, grupos. Sin preamp ni gate |
| `/fxsend/1..4` | config, mezcla y grupos |
| `/lr` | config, compresor, insert, GEQ, EQ de 6 bandas, mezcla |

## Sin confirmar (hay que mirarlo en la mesa)

- **Ganancia del preamp**: probablemente `/headamp/01..16/gain` y
  `/headamp/01..16/phantom`; rango y escala desconocidos.
- **Panorama**: probablemente `/ch/NN/mix/pan`.
- **Envios a buses**: probablemente `/ch/NN/mix/01..06/level` (y pan de envio
  en buses enlazados), y el punto pre/post (tap).
- **Solo**: probablemente `/-stat/solosw/NN`.
- Tablas de colores, de tipos de banda de EQ y de fuentes de key.
- La escala de la libreria para `gate/range`, `attack` y `hold` no indica
  unidades.

Truco para confirmarlo: con la mesa conectada, consultar cada direccion sin
argumentos y ver que devuelve; tambien mover el control en Mixing Station
con `/xremote` activo y apuntar que direccion llega.

Relacionado: [Direcciones de canal](/protocol/channel-addresses.md), [Medidores](/protocol/meters.md).

[^xair-api]: onyx-and-iris, `xair-api-python`.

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
  - id: xair-scene
    resource: https://github.com/pmaillot/X32-Behringer/blob/master/XAirSetSceneParse.c
    title: XAirSetScene.h y XAirSetSceneParse.c, P.-G. Maillot y Ken Mitchell (listas y pasos)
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
| Gate | `gate/on`, `mode` (ver listas), `thr` (-80..0 dB), `range` (3..60), `attack` (0..120), `hold` (log 0.02..2000), `release` (log 5..4000), `keysrc`, `filter/on`, `filter/type`, `filter/f` (log 20..20000 Hz) | |
| Compresor | `dyn/on`, `mode` (comp, exp), `det` (peak, rms), `env` (lin, log), `thr` (-60..0 dB), `ratio` (indice de 1.1, 1.3, 1.5, 2, 2.5, 3, 4, 5, 7, 10, 20, 100), `knee` (0..5), `mgain` (0..24 dB), `attack`, `hold`, `release`, `mix` (0..100 %), `keysrc`, `auto`, `filter/...` | |
| EQ | `eq/on`, `eq/mode` (peq, geq, teq), bandas `eq/1..4/` con `type`, `f` (log 20..20000 Hz), `g` (-15..+15 dB), `q` (log 0.3..10) | 4 bandas |
| Insert | `insert/on` (0/1), `insert/sel` (entero) | ver [Insert](#insert) |
| Mezcla | `mix/on`, `mix/fader`, `mix/lr` (asignado a LR) | ver [canales](/protocol/channel-addresses.md) |
| Grupos | `grp/dca`, `grp/mute` | entero |
| Automix | `automix/group` (0 fuera, 1 X, 2 Y), `automix/weight` (-12..+12 dB) | el grupo se enciende en `/config/amixenable/X` e `Y` (0/1) |

## Pasos y listas

De un programa que carga escenas en el X Air[^xair-scene]. Coincide con lo medido
en la mesa en lo que se ha podido comparar (low-cut, puntos de envio, fuente de
las salidas), pero sin probar uno a uno:

- **Pasos**: umbrales 0,5 dB; trim 0,25 dB; ganancia de EQ 0,25 dB; ganancia del
  compresor 0,5 dB; ataque 1 ms; rango del gate 1 dB; `knee` 1. Los logaritmicos
  tienen 100 pasos, salvo frecuencias de EQ y filtros (200) y Q (71).
- **Q del EQ**: va al reves, `0.0` = Q 10 y `1.0` = Q 0,3.
- `gate/mode`: 0 exp 2:1, 1 exp 3:1, 2 exp 4:1, 3 gate, 4 ducker. Es el orden de
  `xair-api-python` y del X32. En la mesa el valor de fabrica es `3` (leido el
  2026-12-24), lo que descarta el orden de la otra fuente, con el gate en el 0. Falta
  verlo escrito en otra app.
- `dyn/mode`: 0 compresor, 1 expansor. `dyn/det`: 0 pico, 1 RMS. `dyn/env`: 0
  lineal, 1 logaritmica.
- `dyn/ratio`: 1.1, 1.3, 1.5, 2, 2.5, 3, 4, 5, 7, 10, 20, 100.
- `keysrc` (gate y compresor): 0 el propio canal, 1..16 canales, 17..22 buses 1..6.
- `filter/type`: 0 LC6, 1 LC12, 2 HC6, 3 HC12 (corte de graves o agudos, dB por
  octava) y 4..8 paso banda de Q 1, 2, 3, 5 y 10.
- `eq/N/type`: 0 LCut, 1 LShv, 2 PEQ, 3 VEQ, 4 HShv, 5 HCut.
- `config/insrc`: 0..15 entradas 1..16, 16 apagado. `config/rtnsrc`: 0..17 USB 1..18.

## Buses y LR: EQ y compresor

`/bus/1..6` y `/lr` (la app, spec 026), **sin probar con la mesa**:

- `eq/mode`: 0 PEQ (las 6 bandas), 1 GEQ, 2 TEQ (True EQ). Solo actua uno.
- `eq/1..6/{type,f,g,q}`: como en las entradas.
- `geq/{20, 25, 31.5, 40, 50, 63, 80, 100, 125, 160, 200, 250, 315, 400, 500, 630,
  800, 1k, 1k25, 1k6, 2k, 2k5, 3k15, 4k, 5k, 6k3, 8k, 10k, 12k5, 16k, 20k}`:
  lineal -15..+15 dB en pasos de 0,5.
- `dyn/...`: como en las entradas; `/lr` no tiene `dyn/keysrc`.

Fuente: `XAirSetSceneParse.c`[^xair-scene].

## Insert

Canales y buses insertan un lado de un procesador: `sel` 0..8 = `OFF, FX1A,
FX1B, FX2A, FX2B, FX3A, FX3B, FX4A, FX4B`. El master inserta uno entero:
`/lr/insert/sel` 0..4 = `OFF, FX1..FX4`. Listas de `XAirSetScene.h` de
P.-G. Maillot; **sin verificar**, y que los buses usen lados A/B es una
suposicion. La app lo lee y lo escribe asi (spec 029).

## Diferencias por tipo de tira

| Tira | Que tiene |
|---|---|
| `/rtn/aux`, `/rtn/1..4` | config, preamp, EQ de 4 bandas, mezcla, grupos. Sin gate ni compresor |
| `/bus/1..6` | config, compresor, insert, GEQ, EQ de **6 bandas**, mezcla, grupos. Sin preamp ni gate |
| `/fxsend/1..4` | config, mezcla y grupos |
| `/lr` | config, compresor, insert, GEQ, EQ de 6 bandas, mezcla |

## Escritura verificada con la mesa (2026-12-24, XR18V2 fw 1.19)

En la entrada 16, los 49 parametros de la app (previo, gate, compresor y EQ de 4
bandas) se escriben y se releen bien en todas las opciones de lista y en seis puntos de
cada escala continua. Un valor entre dos pasos de una escala logaritmica se queda en el
**paso de abajo**, no en el mas cercano (Q pedido 6,50, queda en 6,74), asi que la app
redondea al paso antes de escribir. Recorridos todos los pasos: 100 en low-cut, hold y
release, 200 en frecuencias de EQ y filtros y 71 en Q.

## Verificado con la mesa (2026-12-09, XR18V2 fw 1.19)

Con el ejemplo `sniff`: consultas sin argumentos y cambios hechos desde
Mixing Station.

| Control | Direccion | Valor comprobado |
|---|---|---|
| Ganancia de preamp | `/headamp/01..16/gain` | **lineal -12..+60 dB**, pasos de 0,5 dB (v = k/144). `0.4444` = +20 dB, comprobado en Mixing Station |
| Phantom | `/headamp/01..16/phantom` | entero 0/1 (existe; no se ha conmutado) |
| Panorama | `/ch/NN/mix/pan` | 0..1, centro `0.5`, extremos `0.0` y `1.0` |
| Envio a bus | `/ch/NN/mix/01..06/level` | 0..1 (llega a `1.0` en el maximo) |
| Envio a efecto | `/ch/NN/mix/07..10/level` | envios a FX 1..4 |
| Punto de envio | `/ch/NN/mix/01..10/tap` | entero **0 In, 1 Pre EQ, 2 Post EQ, 3 Pre fader, 4 Post fader, 5 Group** (recorrido en orden en Mixing Station) |
| Envio por grupo | `/ch/NN/mix/01..06/grpon` | 0/1 (aparece al elegir tap Group) |
| Pan de envio | `/ch/NN/mix/01..06/pan` | existe (para buses enlazados) |
| Color | `/ch/NN/config/color` | **entero 0..15** (16 colores); recorriendolos en Mixing Station llegan 1..15 y vuelve a 0. Nombres sin confirmar (en X32: off, rojo, verde, amarillo, azul, magenta, cian, blanco y sus 8 inversos) |
| Low-cut | `/ch/NN/preamp/hpon`, `/ch/NN/preamp/hpf` | 0/1; `hpf` ~0.53 ≈ 98-100 Hz, coherente con log 20..400 Hz |
| Entrada USB | `/ch/NN/preamp/rtnsw` | 0 analogica / 1 USB. Tambien existe en `/rtn/aux/preamp/rtnsw` (aux in por USB) |
| Solo | `/-stat/solosw/NN` | 0/1, **se notifica** por `/xremote`. Ademas `/-stat/solo` (0/1) indica si hay algun solo activo: sirve para el boton global "quitar solos" |

Existen tambien (responden a consulta): `config/insrc`, `config/rtnsrc`,
`preamp/rtntrim` (`0.5` = 0 dB), `preamp/invert`, `grp/dca`, `grp/mute`.

## Sin confirmar

- Automix (spec 080). `xair-api-python` y el X32 dan `automix/weight` de -12 a
  +12 dB; el cargador de escenas de Maillot[^xair-scene] lo escribe como -24 a +12.
  La app usa -12..+12, lineal en pasos de 0,5. Los grupos (`OFF`, `X`, `Y`) y
  `/config/amixenable/X` son de esa segunda fuente. Falta ver con la mesa el
  rango, que `/xremote` avise de `amixenable` y que canales admiten automix (la
  app ofrece los 16).
- Con dos buses enlazados, la app (spec 066) escribe el paneo en el bus impar
  (`/ch/NN/mix/01/pan` para la pareja 1-2) y el nivel en los dos buses.
- A que numero de `headamp` corresponde cada canal cuando el routing no es el
  de fabrica. La app (spec 015) solo toca `/headamp/NN` si
  `/ch/NN/config/insrc` vale `NN-1`.
- Tabla de nombres de colores.
- Numeracion de `/-stat/solosw/NN` para buses, retornos y LR. La app solo pone
  solo en entradas y para quitarlos todos envia 0 a `01..50` (spec 014).
- Gate, compresor y EQ: falta contrastar en otra app los nombres de las listas y los
  valores con unidades. Los buses y el master no se han escrito.
- Envios de `/rtn/aux` y `/rtn/1..4` (`mix/0B/level` y `mix/0B/tap`): la app
  los usa por analogia con las entradas (spec 027).
- Que la ley de `mix/0B/level` sea la misma que la del fader: la app pinta sus
  dB con [esa curva](/protocol/fader-curve.md).
- Que `mix/07..10` sean FX1-FX4 en ese orden, y que `/rtn/aux` tambien los
  tenga: la app (spec 028) lo da por hecho.
- Si al escribir el envio a un bus enlazado la mesa mueve tambien el de su
  pareja.

Relacionado: [Direcciones de canal](/protocol/channel-addresses.md), [Medidores](/protocol/meters.md).

[^xair-api]: onyx-and-iris, `xair-api-python`.
[^xair-scene]: P.-G. Maillot y K. Mitchell, `X32-Behringer`.

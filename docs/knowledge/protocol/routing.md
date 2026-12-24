---
type: protocol
title: Routing de entradas y salidas
description: Que se puede enrutar en el XR18 (fuente de cada canal, USB, salidas aux, Ultranet/P16, enlaces estereo) y lo que falta confirmar del arbol OSC.
tags: [osc, routing, usb, salidas, configuracion]
status: draft
generated:
  by: claude-code/opus-5.5
  at: 2026-12-09T11:00:00Z
sources:
  - id: xair-api
    resource: https://github.com/onyx-and-iris/xair-api-python
    title: xair-api-python (config/insrc, config/rtnsrc, preamp/rtnsw)
  - id: forum
    resource: https://behringer.world/viewtopic.php?p=5234
    title: behringer.world, XR18 routing USB to FX returns
  - id: official
    resource: https://cdn-media.empowertribe.com/fa303061bf2f48a7b07eba14e1c82271/X%20AIR%20Remote%20Control%20Protocol.pdf
    title: X AIR Mixer Series Remote Control Protocol (fw 1.11)
  - id: xair-scene
    resource: https://github.com/pmaillot/X32-Behringer/blob/master/XAirSetScene.h
    title: XAirSetScene.h, P.-G. Maillot y Ken Mitchell
x-xair-hardware-verified: false
---

# Routing de entradas y salidas

## Entradas ("input matrix")

- Cada canal elige entre su entrada **analogica** o el **retorno USB**:
  `/ch/NN/preamp/rtnsw` (0/1)[^xair-api].
- Fuente analogica del canal: `/ch/NN/config/insrc` (entero; por ejemplo
  In01..In16, Aux L/R u Off).
- Fuente USB del canal: `/ch/NN/config/rtnsrc` (entero).
- La app lee y escribe `preamp/rtnsw` (spec 054). La escritura desde la app\n  esta **sin verificar**; `insrc` y `rtnsrc` no los cambia.\n- Segun el foro[^forum], el XR18 no deja asignar una fuente a los retornos de
  efectos.

## Salidas ("output matrix")

Lo que la mesa puede enrutar (por el documento oficial de medidores[^official],
que enumera 6 aux, LR, 16 P16, 18 USB y auriculares):

- 6 salidas aux fisicas.
- Main LR.
- 16 canales Ultranet (P16) para monitores personales.
- 18 envios USB al ordenador (grabacion).
- Auriculares / monitor.

## Verificado con la mesa (2026-12-09, XR18V2 fw 1.19)

Responden a consulta (valores de la mesa de prueba):

| Direccion | Valor |
|---|---|
| `/ch/01/config/insrc` | `0` |
| `/ch/01/config/rtnsrc` | `0` |
| `/ch/01/preamp/rtnsw` | `0` analogica / `1` USB (conmutado desde Mixing Station) |
| `/routing/main/01` | `0` |
| `/routing/aux/01/src` | `26` |
| `/routing/aux/01/pos` | `10` |
| `/routing/p16/01/src` | `0` |
| `/routing/usb/01/src` | `0` |
| `/config/chlink/1-2` | `0` (pares de canales enlazados) |
| `/config/buslink/1-2` | `0` (pares de buses enlazados) |

## Tablas de fuentes (de la comunidad)

De `XAirSetScene.h`[^xair-scene]. Explican los valores leidos en la mesa: `26` en
`aux/01/src` seria Bus 1 y `10` en `pos`, despues del fader.

- `/routing/aux/NN/src`: 0..15 canales, 16-17 aux L/R, 18..25 FX 1..4 L/R, 26..31
  buses 1..6, 32..35 envios a efectos, 36 L, 37 R, 38..55 USB 1..18.
- `/routing/usb/NN/src`: lo mismo hasta 37.
- `pos`: 0 AIN, 2 IN, 4 PREEQ, 6 POSTEQ, 8 PRE, 10 POST; los impares, lo mismo
  contando el mute.

De la misma herramienta: `/routing/p16/NN/src` usa la tabla de las aux, y la
principal (`main/01`) y los auriculares (`main/02`) eligen entre `0` LR, `1`
monitor y `2`..`10` los pares USB 1-2 a 17-18.

La app lee y escribe `aux/NN/src` y `main/01` (spec 055) y `p16/NN/src` (spec
056) y `usb/NN/src` (spec 057), sin probar la escritura. Para la principal usa la direccion que contesto en la mesa
(`/routing/main/01`); `XAirSetScene` escribe `/routing/main/01/src`.

## Enlaces estereo

Entradas: `/config/chlink/1-2`, `3-4` ... `15-16`. Buses: `/config/buslink/1-2`,
`3-4`, `5-6`. Entero 0/1. La app los lee y los escribe (spec 058) y vuelve a
leer las tiras despues; la escritura y lo que la mesa copia al enlazar estan
**sin verificar**.

## Pendiente de confirmar en la mesa

- Tablas de fuentes de cada salida (que significa `26` en `aux/01/src`) y de
  `pos` (punto de toma). Cambiar la fuente de Aux 1 desde Mixing Station no
  genero eventos en la primera sesion: repetir.
- Tablas de valores de `insrc` y `rtnsrc`.

Como averiguarlo: con el ejemplo `sniff` (`cargo run -p xair-infra-osc --example sniff`,
ver la skill `verificar-con-mesa`) en marcha, cambiar el routing en Mixing Station
o en la app oficial y apuntar las direcciones que llegan.

[^xair-api]: onyx-and-iris, `xair-api-python`.
[^forum]: behringer.world.
[^xair-scene]: P.-G. Maillot y K. Mitchell, `X32-Behringer`.
[^official]: Music Group, *X AIR Mixer Series Remote Control Protocol* (fw 1.11).

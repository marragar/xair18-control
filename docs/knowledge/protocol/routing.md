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
x-xair-hardware-verified: false
---

# Routing de entradas y salidas

## Entradas ("input matrix")

- Cada canal elige entre su entrada **analogica** o el **retorno USB**:
  `/ch/NN/preamp/rtnsw` (0/1)[^xair-api].
- Fuente analogica del canal: `/ch/NN/config/insrc` (entero; por ejemplo
  In01..In16, Aux L/R u Off).
- Fuente USB del canal: `/ch/NN/config/rtnsrc` (entero).
- Segun el foro[^forum], el XR18 no deja asignar una fuente a los retornos de
  efectos.

## Salidas ("output matrix")

Lo que la mesa puede enrutar (por el documento oficial de medidores[^official],
que enumera 6 aux, LR, 16 P16, 18 USB y auriculares):

- 6 salidas aux fisicas.
- Main LR.
- 16 canales Ultranet (P16) para monitores personales.
- 18 envios USB al ordenador (grabacion).
- Auriculares / monitor.

## Pendiente de confirmar en la mesa

- El arbol OSC exacto de las salidas (probablemente bajo `/routing/...`: main,
  aux, p16, usb) y la lista de fuentes de cada una.
- Enlace estereo de pares de canales y buses (probablemente `/config/chlink`
  y `/config/buslink`).
- Tablas de valores de `insrc` y `rtnsrc`.

Como averiguarlo: con el ejemplo `sniff` (`cargo run -p xair-infra-osc --example sniff`,
ver la skill `verificar-con-mesa`) en marcha, cambiar el routing en Mixing Station
o en la app oficial y apuntar las direcciones que llegan.

[^xair-api]: onyx-and-iris, `xair-api-python`.
[^forum]: behringer.world.
[^official]: Music Group, *X AIR Mixer Series Remote Control Protocol* (fw 1.11).

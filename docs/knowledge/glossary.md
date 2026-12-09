---
type: glossary
title: Glosario
description: Terminos del dominio de mezcla y del protocolo X Air usados en el proyecto.
tags: [glosario]
status: draft
generated:
  by: claude-code/opus-5.5
  at: 2026-12-08T10:00:00Z
---

# Glosario

- **X Air / XR18**: familia de mezcladores digitales de Behringer sin
  superficie fisica, controlados por app. El XR18 tiene 16 entradas mono, una
  entrada auxiliar estereo y 4 procesadores de efectos.
- **OSC (Open Sound Control)**: protocolo de mensajes con direccion tipo ruta
  y argumentos tipados. Ver [Transporte OSC](/protocol/osc-transport.md).
- **Canal (ChannelId)**: tira de mezcla direccionable. En el dominio: entrada
  1..16, retorno auxiliar o retorno FX 1..4. Ver
  [Direcciones de canal](/protocol/channel-addresses.md).
- **Fader**: control de nivel de un canal; en OSC un float 0..1, en pantalla
  dB. Ver [Curva del fader](/protocol/fader-curve.md).
- **Ganancia unitaria (0 dB)**: fader en 0.75; la senal pasa sin cambio de
  nivel.
- **Mute**: silenciar un canal. En OSC se expresa al reves, como `mix/on`.
- **Retorno FX (FX return)**: canal que devuelve a la mezcla la salida de un
  procesador de efectos.
- **Aux in / retorno aux**: entrada estereo 17/18 del XR18 (`/rtn/aux`).
- **Descubrimiento**: busqueda de mezcladores en la LAN con
  [/xinfo](/protocol/discovery.md).
- **Keepalive / suscripcion**: envio periodico de
  [/xremote](/protocol/keepalive.md) para recibir cambios.
- **Puerto (hexagonal)**: trait de `xair-application` que define lo que la
  aplicacion necesita del exterior (`MixerPort`, `DiscoveryPort`).
- **Adaptador**: implementacion de un puerto (`infra-osc`, `infra-fake`).
- **Caso de uso**: accion de la aplicacion (`DiscoverMixers`,
  `SetChannelFader`, `ToggleMute`).

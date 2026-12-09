---
type: protocol
title: Keepalive con /xremote
description: Suscripcion a cambios del mezclador y su renovacion periodica.
tags: [osc, suscripcion, keepalive]
status: stable
generated:
  by: claude-code/opus-5.5
  at: 2026-12-08T17:10:00Z
verified:
  - {by: "human:ramos", at: 2026-12-08T17:12:00Z}
  - {by: "claude-code/opus-5.5", at: 2026-12-08T17:12:00Z}
x-xair-hardware-verified: true
x-xair-code: src-tauri/crates/infra-osc/src/keepalive.rs
---

# Keepalive con /xremote

## Que hace

Al recibir `/xremote` (sin argumentos), el mezclador envia al cliente, durante
unos **10 segundos**, todos los cambios de parametros que ocurran (hechos desde
otra app, otra tablet o la propia mesa). Pasado ese tiempo deja de enviarlos.

## Como usarlo

- Enviar `/xremote` al conectar y despues **cada menos de 10 s**.
  `xair-control` usa 8 s (`KEEPALIVE_INTERVAL`).
- Los cambios llegan como mensajes normales, p. ej. `/ch/03/mix/fader ,f 0.5`,
  al mismo socket que envio `/xremote`.
- El mezclador no reenvia al cliente los cambios que ese cliente hizo.

## En el codigo

- Puerto: `MixerPort::keepalive()` y `MixerPort::next_event()`.
- La periodicidad es de infraestructura: `infra_osc::spawn_keepalive`.
- Las respuestas a nuestras propias consultas tambien llegan como eventos; es
  inocuo porque traen el valor actual.

## Pendiente de verificar

- Duracion exacta de la suscripcion en el firmware actual del XR18.
- Si el X Air tambien acepta `/xremotenfb` u otras variantes como el X32.
- Comportamiento con muchos clientes suscritos a la vez.

Relacionado: [Transporte OSC](/protocol/osc-transport.md),
[Direcciones de canal](/protocol/channel-addresses.md).

## Verificado con hardware (2026-12-08)

XR18V2, firmware 1.19, en modo punto de acceso:

- Tras `/xremote`, los cambios hechos desde otro cliente (Mixing Station en un
  movil) llegan como mensajes `/ch/NN/mix/fader` y `/ch/NN/mix/on` y la app los
  refleja.
- Las respuestas a nuestras propias consultas (`get_fader`, `get_mute`) tambien
  llegan al flujo de eventos con el valor actual. Es inocuo, pero hay que
  tenerlo en cuenta al interpretar eventos.
- Renovar cada 8 s mantiene la suscripcion durante sesiones de varios minutos.
- Pendiente: si la mesa devuelve eco de nuestros propios `set` (spec 002).

## Verificado con hardware (2026-12-09)

- Durante una sesion con `sniff`, **cada cambio hecho desde Mixing Station
  llego dos veces** (mismo mensaje, mismo instante). Los consumidores de
  eventos deben ser idempotentes. Sin confirmar si es por haber dos clientes
  conectados o es siempre asi.
- Mixing Station envia `/-action/setclock` al conectar; llega como evento.

---
type: protocol
title: Descubrimiento con /xinfo
description: Localizar mezcladores X Air enviando /xinfo por broadcast desde cada interfaz o a una IP concreta.
tags: [osc, descubrimiento, broadcast, windows]
status: stable
generated:
  by: claude-code/opus-5.5
  at: 2026-12-08T17:10:00Z
verified:
  - {by: "claude-code/opus-5.5", at: 2026-12-08T17:12:00Z}
  - {by: "human:ramos", at: 2026-12-08T17:12:00Z}
x-xair-hardware-verified: true
x-xair-code: src-tauri/crates/infra-osc/src/discovery.rs
x-xair-spec: specs/001-discovery/spec.md
---

# Descubrimiento con /xinfo

## Peticion

Mensaje OSC `/xinfo` sin argumentos, enviado por UDP al puerto **10024**:

- a la direccion de broadcast (`255.255.255.255` o la de la subred, p. ej.
  `192.168.1.255`) para buscar todos los mezcladores, o
- a una IP concreta para comprobar que hay un mezclador alli.

El socket necesita `SO_BROADCAST` activado.

## Respuesta

Cada mezclador responde al origen con `/xinfo` y cuatro strings (`,ssss`).
Ejemplo real (XR18V2, firmware 1.19, modo punto de acceso):

| # | Contenido        | Ejemplo real      |
|---|------------------|-------------------|
| 0 | IP del mezclador | `192.168.1.1`     |
| 1 | Nombre de red    | `XR18-EF-51-8F`   |
| 2 | Modelo           | `XR18V2`          |
| 3 | Firmware         | `1.19`            |

Ojo: el modelo de las unidades nuevas es `XR18V2`, no `XR18`. No comparar el
modelo con igualdad exacta.

`xair-control` usa la IP de origen del datagrama en lugar del argumento 0, por
ser mas fiable (NAT, varias interfaces).

## Varias interfaces de red (verificado en Windows)

En modo punto de acceso el XR18 usa `192.168.1.1`, que coincide con la puerta
de enlace tipica de un router domestico. Con Ethernet (al router) y Wi-Fi (a
la mesa) en la misma subred `192.168.1.x`:

- `/xinfo` a `255.255.255.255` desde un socket SIN ligar sale solo por la
  interfaz de menor metrica (Ethernet) y la mesa no responde.
- Desde un socket ligado a la IP de la Wi-Fi responden tanto
  `255.255.255.255`, como `192.168.1.255`, como el unicast a `192.168.1.1`.
- La conexion posterior tambien debe ligarse a esa IP local; si no, el trafico
  a `192.168.1.1` va al router.

Por eso `xair-control` envia `/xinfo` desde un socket por cada interfaz IPv4 no
loopback y recuerda por cual respondio cada mezclador
(`OscDiscovery::local_addr_for`, usado por `OscMixer::connect_from`).

## Estrategia en xair-control

- Enviar una vez por interfaz y escuchar durante un timeout (2 s por defecto,
  ver la spec 001).
- Deduplicar por IP y ordenar por IP.
- Ignorar datagramas que no sean `/xinfo` validos.
- Solo es error si fallan todas las interfaces.

Sin broadcast ([spec 052](https://github.com/marragar/xair18-control/blob/master/specs/052-conexion-manual/spec.md)):

- Cada busqueda envia ademas `/xinfo` por unicast a `192.168.1.1`, la IP de la
  mesa en modo punto de acceso, desde los mismos sockets.
- Con la IP escrita a mano se envia `/xinfo` a esa IP desde cada interfaz y
  desde un socket sin ligar (para IPs alcanzables por una ruta), y vale la
  primera respuesta. Sin respuesta en 2 s se considera que no hay mesa.

## Pendiente de verificar

- Firewalls: en esta prueba no hizo falta abrir nada, pero Windows puede pedir
  permiso la primera vez que arranca la app compilada.
- Comportamiento con la mesa conectada a un router (modo cliente) y en macOS
  y Linux.
- El envio a una IP concreta de la spec 052 solo se ha probado con una mesa
  simulada. En Linux y macOS, con dos interfaces en la misma subred, ligar el
  socket a una puede no bastar para que el paquete salga por ella.

Relacionado: [Transporte OSC](/protocol/osc-transport.md).

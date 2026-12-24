---
type: protocol
title: Transporte OSC sobre UDP
description: Como viajan los mensajes OSC entre la app y el X Air (puerto, formato, consultas).
tags: [osc, udp, red]
status: draft
generated:
  by: claude-code/opus-5.5
  at: 2026-12-08T10:00:00Z
x-xair-hardware-verified: false
x-xair-code: src-tauri/crates/infra-osc/src/codec.rs
---

# Transporte OSC sobre UDP

## Puerto

- El X Air escucha OSC en **UDP 10024** (el X32 usa 10023; no confundir).
- El mezclador responde a la IP y puerto de **origen** del datagrama. Por eso
  el cliente usa un puerto local efimero y recibe en el mismo socket.
- No hay TCP ni autenticacion: cualquiera en la LAN puede controlar la mesa.

## Formato de mensaje (OSC 1.0)

Cada datagrama UDP lleva un paquete OSC: un mensaje o un bundle.

1. **Direccion**: cadena ASCII que empieza por `/`, terminada en `\0` y
   rellenada con `\0` hasta multiplo de 4 bytes.
2. **Type tags**: cadena que empieza por `,` seguida de un caracter por
   argumento, tambien rellenada a multiplo de 4.
3. **Argumentos** en big-endian:
   - `i` int32
   - `f` float32 IEEE 754
   - `s` string (con `\0` y relleno a 4)
   - `b` blob (los [medidores](/protocol/meters.md))

Ejemplo, fader del canal 1 a 0.75: direccion `/ch/01/mix/fader`, tags `,f`,
argumento `0x3F400000`.

## Consultas y escrituras

- **Escritura**: direccion + valor (p. ej. `,f 0.75`). El mezclador no
  confirma; no reenvia el cambio al mismo cliente que lo hizo.
- **Consulta**: la direccion sin argumentos (tags `,`). El mezclador responde
  con un mensaje a la misma direccion y el valor actual.
- Es UDP: puede haber perdidas. Las consultas usan timeout (500 ms por defecto
  en `infra-osc`).

## Notas de implementacion

- Se usa la libreria `rosc` (codificacion) y `tokio::net::UdpSocket`.
- El socket de control se "conecta" a la IP del mezclador para filtrar
  datagramas de otros origenes.
- En Windows, un ICMP "port unreachable" puede aparecer como error en `recv`;
  el adaptador lo ignora y sigue escuchando.

## Pendiente de verificar

- Si el X Air envia bundles o solo mensajes sueltos.
- Tamano maximo de respuesta (el buffer actual es de 4096 bytes).

Relacionado: [Descubrimiento](/protocol/discovery.md),
[Keepalive](/protocol/keepalive.md),
[Direcciones de canal](/protocol/channel-addresses.md).

## Verificado con hardware (2026-12-09)

- **La mesa descarta consultas enviadas en rafaga**: 46 consultas seguidas sin
  pausa solo obtuvieron respuesta a la ultima. Con 30 ms entre consultas
  respondieron todas. Al leer el estado inicial de muchos parametros hay que
  espaciar las peticiones o limitar las que estan en vuelo.
- **Escrituras** seguidas: sin perdidas en una prueba corta (abajo). La app las
  separa 10 ms (`WRITE_GAP` en `infra-osc`) y, tras un preset, relee y repite lo
  que falte.

## Rafagas de escritura (2026-12-24)

Por la wifi de la mesa, con un solo canal: cuatro rafagas de 49 valores con la pausa de
10 ms (0,54 s cada una) y otras de 28 valores con 0, 2, 5 y 10 ms, sin ninguna perdida.
La pausa de 10 ms se mantiene por prudencia: la prueba es corta y con buena senal.

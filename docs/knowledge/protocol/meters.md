---
type: protocol
title: Medidores (/meters)
description: Suscripcion a bloques de medidores que la mesa envia como blobs binarios de enteros de 16 bits en 1/256 dB.
tags: [osc, medidores, blob]
status: draft
generated:
  by: claude-code/opus-5.5
  at: 2026-12-09T10:00:00Z
sources:
  - id: official
    resource: https://cdn-media.empowertribe.com/fa303061bf2f48a7b07eba14e1c82271/X%20AIR%20Remote%20Control%20Protocol.pdf
    title: X AIR Mixer Series Remote Control Protocol (fw 1.11), Music Group
x-xair-hardware-verified: false
---

# Medidores (/meters)

Fuente: documento oficial[^official]. Sin probar todavia con la mesa.

## Suscripcion

Se envia `/meters ,si <id> [<chnmeterid>]`, por ejemplo
`/meters ,si "/meters/0" 8`. La mesa responde periodicamente a la direccion
`<id>` con un unico blob: un entero de tamano y despues N valores `int16`
con signo, resolucion **1/256 dB** (dB = valor / 256).

Igual que `/xremote`, la suscripcion caduca (el documento oficial da 10 s para
`/xremote`; para `/meters` no lo indica: hay que medirlo con la mesa).

## Bloques disponibles

| Id | Contenido | Valores |
|---|---|---|
| `/meters/0 <canal>` | Un canal: pre-fader L/R, reduccion de gate y comp, post-fader L/R, key de gate, key de comp | 8 |
| `/meters/1` | Todos los canales: 16 mono + 5x2 fx/aux + 6 bus + 4 fx send (pre) + 2 st (post) + 2 monitor | 40 |
| `/meters/2` | Todas las entradas: 16 mic, 2 aux, 18 usb | 36 |
| `/meters/3` | Efectos: 4 x (2 entrada, 10 retorno, 2 salida) | 56 |
| `/meters/4` | RTA de 100 bandas | 100 |
| `/meters/5` | Todas las salidas: 6 aux, LR, 16 p16, 18 usb, auriculares | 44 |
| `/meters/6` | Dinamica: 16 gate, 16 comp de canal, 6 comp de bus, comp de LR | 39 |
| `/meters/7` | Ganancias del automixer | 16 |
| `/meters/8` | DCA | 4 |
| `/meters/9` | Grabador: 2 rec, 2 play | 4 |

## Fuente del analizador (RTA)

`/-stat/rta/source` (entero) elige que senal analiza `/meters/4`. La direccion la
usa un proyecto de terceros probado en un XR18V2 (fw 1.25)[^xair-mixer], que da
por comprobados los valores `0..16`; el resto, no. La app (spec 075), **sin probar
con la mesa**, manda: 0..15 entradas, 16 aux in, 17..20 retornos FX, 21..26 buses
y 31 LR (27..30 serian los envios a efectos).

Tambien se supone que las 100 bandas van de 20 Hz a 20 kHz en escala logaritmica.

## Como lo usa la app (spec 030)

De `/meters/6` se ensena el valor absoluto (spec 035): falta confirmar si la
reduccion llega en negativo, como parece por el formato en dB.

Pide solo los bloques que se estan viendo, con `/meters ,s "/meters/N"`, los
renueva cada 8 s, con 30 ms entre peticiones, y si uno deja de llegar durante 1 s, lo vuelve a pedir. Todo
esto son **suposiciones sin probar con la mesa**:

- El bloque empieza por el entero de tamano. El orden de bytes se deduce de el:
  en el orden equivocado saldria un numero enorme.
- En `/meters/1`, tras las 16 entradas van aux in (L, R) y los retornos FX 1..4
  (L, R cada uno). El documento solo dice "5x2 fx/aux".
- En `/meters/2`, el orden es el del documento: 16 micros, aux (L, R) y 18 USB.
- `/meters/5` y `/meters/3`, en el orden del documento. En `/meters/3` no se sabe
  que son los 10 valores "fx return" de cada efecto: la app no los ensena, y como
  retorno usa el de la tira en `/meters/1`.
- `lr` se mide despues del fader; el resto de tiras, antes ("all pre").

`rosc` 0.10 rechaza los blobs cuyo tamano es multiplo de 4 (pide un relleno que
no existe), como los 84 bytes de `/meters/1`: la app los lee a mano.

Para mirarlo con la mesa: `cargo run -p xair-infra-osc --example sniff -- --secs 5 --meters 1 --filter /meters`.

## Verificado con la mesa (2026-12-24, XR18V2 fw 1.19)

- El entero de tamano y los `int16` van en **little-endian**; el resto del protocolo, no.
- Una trama cada **50 ms**. La suscripcion caduca a los **10 s**.
- `/meters/6` llega en **negativo** (`-60` = baja 60 dB).
- Los bloques 1, 2, 3, 5 y 6 traen los valores de la tabla y llegan a la vez sin perderse.
- Los 10 valores "fx return" de `/meters/3` estaban a `0` en los cuatro efectos.

## Pendiente de verificar

- Si el valor de una entrada en `/meters/1` se toma antes del mute y de la puerta
  (la spec 078 lo usa para proponer la ganancia y la 083 para avisar de un
  canal que suena en mute: si se mide despues, ese aviso no saldra nunca).
- Si `/meters/1` sigue llegando sin cortes mientras la mesa esta viva, tambien
  en silencio: la spec 102 la da por perdida tras 3 s sin el.
- Orden exacto de los 40 valores de `/meters/1`: dando senal a un solo canal cada
  vez, ver que posicion se mueve.

Relacionado: [Keepalive](/protocol/keepalive.md).

[^xair-mixer]: MarvelousSciacca, `xair-mixer`, <https://github.com/MarvelousSciacca/xair-mixer>.
[^official]: Music Group, *X AIR Mixer Series Remote Control Protocol* (fw 1.11).

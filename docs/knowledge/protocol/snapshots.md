---
type: protocol
title: Escenas (/snap)
description: Los 64 snapshots internos de la mesa: guardar, cargar, borrar, nombre y alcance de recuperacion.
tags: [osc, escenas, snapshots]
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

# Escenas (/snap)

Fuente: documento oficial[^official]. La mesa guarda **64 snapshots** internos.

## Comandos

| Direccion | Valor | Efecto |
|---|---|---|
| `/-snap/name` | string (31) | Nombre para el proximo guardado / nombre del ultimo cargado |
| `/-snap/index` | 1..64 | Ultimo snapshot cargado o guardado |
| `/-snap/load` | 1..64 | Carga el snapshot |
| `/-snap/save` | 1..64 | Guarda el estado actual en ese hueco |
| `/-snap/delete` | 1..64 | Borra el snapshot |
| `/-snap/01..64/name` | string (31) | Cambia el nombre al instante, sin guardar |
| `/-snap/01..64/scope` | string (59) | Alcance de recuperacion, al instante |

Ojo: el documento escribe la raiz como `/snap/`, pero en la familia X32/X Air
estos comandos cuelgan de `/-snap/`, que es la que acepta el XR18.
La app (spec 043) usa `/-snap/`, da por vacio un hueco sin nombre y, al cargar,
espera 300 ms y vuelve a leer la mesa entera. Tras guardar, renombrar o borrar deja
200 ms entre preguntas hasta ver el nombre nuevo.

Verificado con la mesa (2026-12-24, XR18V2 fw 1.19): existen `/-snap/index` y
`/-snap/01..64/name`. Ojo: `index` valia 1 con los 64 nombres vacios, asi que un hueco
sin nombre puede ser el ultimo usado. Leer los 1292 valores de la app tarda 2,6 s.
Probado en un hueco vacio:

- **Guardar** usa el nombre mandado antes. La mesa tarda hasta 1,5 s en darlo por hecho y
  mientras contesta con el nombre anterior, tambien al renombrar: hay que preguntar hasta
  ver el nuevo, no esperar un tiempo fijo.
- **Cargar** se nota en 30-55 ms. La mesa avisa a los demas clientes con `/-snap/load` y
  con cada valor que cambia.
- **Borrar** deja el nombre vacio, pero `index` se queda en el hueco borrado.
- Tres cargas seguidas: los 1292 valores vuelven y no quedan diferencias.

## Alcance (scope)

59 caracteres, uno por bloque, `+` = se recupera y `-` = no. Orden:
ch1..16, aux 17-18, fxreturn1..4, busmaster1..6, fxsendmaster1..4, main lr,
dca1..4, fx1..4, source, input, config, eq, dyn, bussend1..6, fxsend1..4,
fader-pan, mute, routing, console configuration.

Indices (desde 0) que usa la app (spec 045), **sin probar con la mesa**:

| Marcas | Bloque |
|---|---|
| 0..35 | tiras; los masters de bus (las escuchas) son 21..26 |
| 36..39 | `fx1..4` |
| 40, 41 | `source`, `input` (la app los junta como ganancia, phantom y fuente) |
| 42 | `config` (la app lo da por nombres y colores) |
| 43, 44 | `eq`, `dyn` |
| 45..54 | `bussend1..6`, `fxsend1..4` |
| 55, 56, 57 | `fader-pan`, `mute`, `routing` |
| 58 | console configuration |

Falta ver que contesta una escena recien guardada, si guardar encima cambia el alcance y
en que marca van la ganancia y el 48 V.

## Para la epica de escenas

Hay dos caminos, compatibles entre si:

1. Usar los 64 huecos internos (`/-snap/...`): rapido y funciona sin la app.
2. Guardar escenas como archivos en el ordenador/movil leyendo todos los
   parametros: se pueden versionar y compartir, pero requiere conocer todo el
   arbol de parametros. La app lo hace desde la spec 046 con lo que sabe leer (unos
   1300 valores, de uno en uno, y unos 500 mas desde que entra el procesado de buses y
   LR, spec 026, sin medir); efectos, routing y enlaces no entran. Ademas guarda una
   copia sola cada pocos minutos (spec 086). Probado con 7 valores
   cambiados: 2,5 s y vuelven todos (casi todo es leer la mesa).

## Leer una escena sin cargarla

El documento oficial no tiene ninguna direccion para ello. La app (spec 085) recuerda como
esta la mesa justo despues de cargar o guardar una escena y compara con eso. Esa
lectura tarda 2,6 s; falta ver si se nota en otra app conectada a la vez.

## Lo que no se sabe de una carga hecha por otra app

El registro de cambios (spec 086) da por parte de la escena lo que llegue de la mesa
desde 1 s antes hasta 3 s despues del aviso de escena. Sin medir.

Relacionado: [Procesado de canal](/protocol/channel-processing.md), [Efectos](/protocol/effects.md).

[^official]: Music Group, *X AIR Mixer Series Remote Control Protocol* (fw 1.11).

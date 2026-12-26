---
type: protocol
title: Efectos (/fx)
description: Los 4 procesadores de efectos del XR18, los 61 algoritmos de /fx/N/type y por que cada uno necesita su propio mapa de parametros.
tags: [osc, efectos, fx, reverb, delay]
status: draft
generated:
  by: claude-code/opus-5.5
  at: 2026-12-09T10:00:00Z
sources:
  - id: maillot
    resource: https://github.com/pmaillot/X32-Behringer/blob/master/XAir_fxparse1.c
    title: XAir_fxparse1.c, Patrick-Gilles Maillot (enum de tipos y parametros por algoritmo)
  - id: xair-api
    resource: https://github.com/onyx-and-iris/xair-api-python
    title: xair-api-python (fx.py, kinds.py)
  - id: official
    resource: https://cdn-media.empowertribe.com/fa303061bf2f48a7b07eba14e1c82271/X%20AIR%20Remote%20Control%20Protocol.pdf
    title: X AIR Mixer Series Remote Control Protocol (fw 1.11), Music Group
  - id: wiki
    resource: https://redtide.github.io/wiki-x-air/en/10_-_effect_descriptions
    title: Wiki X AIR (comunidad), descripcion de los efectos
x-xair-hardware-verified: false
---

# Efectos (/fx)

## Estructura

- El XR18 tiene **4 procesadores de efectos** (`/fx/1..4`) y 4 retornos
  estereo (`/rtn/1..4`)[^xair-api].
- Cada procesador se alimenta de su bus de envio `/fxsend/1..4` (envio a efecto
  clasico) o se usa como **insert** en un canal o bus (`/ch/NN/insert/sel`).
- `/fx/N/type`: entero **0..60**, el algoritmo cargado (tabla abajo)[^maillot].
- `/fx/N/par/01..NN`: los parametros del algoritmo. **Su numero, tipo,
  rango y escala cambian con cada algoritmo**: el `par/01` de un Hall es el
  pre-delay y el de un delay estereo es otra cosa. Hay algoritmos de 5
  parametros y otros de 64 (los EQ graficos dobles).
- Los valores siguen la regla general: float `0..1` con escala lineal o
  logaritmica propia, o entero para listas y conmutadores.

## Algoritmos (`/fx/N/type`)

| # | Codigo | Algoritmo | Params |
|---|---|---|---|
| 0 | HALL | Hall reverb | 12 |
| 1 | AMBI | Ambience | 10 |
| 2 | RPLT | Rich plate | 16 |
| 3 | ROOM | Room | 16 |
| 4 | CHAM | Chamber | 16 |
| 5 | PLAT | Plate | 12 |
| 6 | VREV | Vintage reverb | 10 |
| 7 | VRM | Vintage room | 13 |
| 8 | GATE | Gated reverb | 10 |
| 9 | RVRS | Reverse reverb | 9 |
| 10 | DLY | Stereo delay | 12 |
| 11 | 3TAP | 3-tap delay | 15 |
| 12 | 4TAP | 4-tap delay | 15 |
| 13 | CRS | Stereo chorus | 11 |
| 14 | FLNG | Stereo flanger | 12 |
| 15 | PHAS | Stereo phaser | 12 |
| 16 | DIMC | Dimensional chorus | 7 |
| 17 | FILT | Mood filter | 14 |
| 18 | ROTA | Rotary speaker | 8 |
| 19 | PAN | Tremolo / panner | 9 |
| 20 | SUB | Sub octaver | 10 |
| 21 | D_RV | Delay / chamber | 12 |
| 22 | CR_R | Chorus / chamber | 12 |
| 23 | FL_R | Flanger / chamber | 12 |
| 24 | D_CR | Delay / chorus | 12 |
| 25 | D_FL | Delay / flanger | 12 |
| 26 | MODD | Modulation delay | 13 |
| 27 | GEQ2 | Dual graphic EQ | 64 |
| 28 | GEQ | Stereo graphic EQ | 32 |
| 29 | TEQ2 | Dual TruEQ | 64 |
| 30 | TEQ | Stereo TruEQ | 32 |
| 31 | DES2 | Dual de-esser | 6 |
| 32 | DES | Stereo de-esser | 6 |
| 33 | P1A | Stereo program EQ | 11 |
| 34 | P1A2 | Dual program EQ | 2x11 |
| 35 | PQ5 | Stereo midrange EQ | 9 |
| 36 | PQ5S | Dual midrange EQ | 2x9 |
| 37 | WAVD | Wave designer | 6 |
| 38 | LIM | Precision limiter | 8 |
| 39 | CMB | Stereo combinator | 29 |
| 40 | CMB2 | Dual combinator | 2x29 |
| 41 | FAC | Stereo fair compressor | 7 |
| 42 | FAC1M | M/S fair compressor | 2x7 |
| 43 | FAC2 | Dual fair compressor | 2x7 |
| 44 | LEC | Stereo leisure compressor | 5 |
| 45 | LEC2 | Dual leisure compressor | 2x5 |
| 46 | ULC | Stereo ultimo compressor | 6 |
| 47 | ULC2 | Dual ultimo compressor | 2x6 |
| 48 | ENH2 | Dual enhancer | 2x9 |
| 49 | ENH | Stereo enhancer | 9 |
| 50 | EXC2 | Dual exciter | 2x7 |
| 51 | EXC | Stereo exciter | 7 |
| 52 | IMG | Stereo imager | 7 |
| 53 | EDI | Edison EX1 | 8 |
| 54 | SON | Sound maxer | 8 |
| 55 | AMP2 | Dual guitar amp | 2x9 |
| 56 | AMP | Stereo guitar amp | 9 |
| 57 | DRV2 | Dual tube stage | 2x10 |
| 58 | DRV | Stereo tube stage | 10 |
| 59 | PIT2 | Dual pitch | 2x6 |
| 60 | PIT | Stereo pitch | 6 |

Los nombres comerciales exactos que muestra la mesa pueden variar; los
codigos y el orden salen del codigo de Maillot[^maillot] y el rango `0..60`
encaja con el del arbol de parametros. Las cuentas de parametros son las de
sus comentarios (algunos marcados "2x" son dobles: dos juegos independientes).

## En que equipos se inspira cada uno

Segun la wiki de la comunidad[^wiki]; lo que no sale aqui no dice imitar ningun
equipo. No hay ninguno que imite un amplificador Marshall.

| Algoritmos | Equipo |
|---|---|
| 0-4 reverbs | Lexicon 480L |
| 5 plate, 21-23 (la reverb chamber) | Lexicon PCM 70 |
| 6 vintage reverb | EMT 250 |
| 7 vintage room | Quantec QRS |
| 8-9 gated y reverse | Lexicon 300/480L |
| 17 mood filter | MiniMoog |
| 18 rotary | altavoz Leslie |
| 24-25 delay con chorus o flanger | TC Electronic D-Two |
| 33-36 EQ de programa y de medios | Pultec (EQP-1A y MEQ5) |
| 37 wave designer | SPL Transient Designer |
| 41-43 fair | Fairchild 670 |
| 44-45 leisure | Teletronix LA-2A |
| 46-47 ultimo | Urei 1176LN |
| 48-49 enhancer | SPL Vitalizer |
| 50-51 exciter | Aphex Aural Exciter |
| 52 imager | Behringer Edison |
| 54 sound maxer | BBE Sonic Maximizer 482i |
| 55-56 guitar amp | Tech 21 SansAmp |

Para 16 (dimensional chorus) la wiki no nombra equipo; el nombre y las listas de
tiendas apuntan al Roland Dimension D.

La app lo ensena en `src/lib/effect-info.ts` (spec 179).

[^wiki]: redtide, wiki-x-air, «Effect descriptions».

## Por que los efectos son lo mas costoso

- 61 algoritmos, cada uno con su lista de parametros, nombres, unidades y
  escalas. Hacer una pantalla a mano por algoritmo no es viable.
- Propuesta: describir cada algoritmo como **datos** (un archivo por algoritmo
  o una tabla: parametro, nombre, tipo, min, max, escala, unidades, lista de
  opciones) y tener **una sola vista generica** que pinte mandos a partir de
  esos datos. Se empieza por los 5-6 mas usados (Hall, Plate, Room, Stereo
  delay, Chorus) y se amplia la tabla poco a poco, sin tocar codigo.
- Mientras un algoritmo no este descrito, la vista puede mostrar sus
  parametros como deslizadores `0..1` sin nombre.
- Hecho: los 61 estan descritos (ver abajo), sin comprobar con la mesa.

## Parametros en la app (spec 037)

Cada algoritmo descrito es un JSON en `src/lib/effect-params/` con sus
parametros en el orden de `par/01..`: nombre, `linear`, `log` o `list`, rango,
unidad y opciones. Con `linear` el valor es `min + v*(max-min)`; con `log`,
`min*(max/min)^v`, siendo `v` el float de la mesa[^maillot]. Descritos: las
los 61 algoritmos (specs 037 a 042). Si lo que manda la mesa no cuadra con la
descripcion (un entero donde se espera un recorrido), ese parametro se ensena en
crudo.

En el combinator, los nombres de la medicion llegan de dos formas (GR/SBC/PEAK y
GRA/GRB/PEAKA); la app usa la primera.

En los GEQ y TruEQ la fuente solo dice que hay 32 valores de -15 a 15 dB por
juego: la app supone 31 tercios de octava (20 Hz a 20 kHz) y un nivel general en
el 32. En el EQ de programa, Maillot escribe «0» como primera frecuencia de
graves; la app pone 20 Hz.

En «3-tap delay» Maillot comenta «dry» en el primer parametro pero lo convierte
como un tiempo de 1..3000 ms; la app lo trata como tiempo. En «Modulation delay»
el tipo de reverb aparece como AMB/CLUB/HALL y como AMB/SML/LRG.

En «Vintage reverb» (modulacion) y «Vintage room» (tamano, primeras reflexiones
y reflexiones izquierda y derecha) los comentarios de Maillot dan un rango y su
codigo otro (por ejemplo 0..10 y 0..100). La app sigue el codigo.

## Pendiente de verificar con la mesa

- Que `/fx/N/type` devuelve un entero 0..60 y que coincide con esta tabla.
  La app (spec 036) lo lee y lo escribe asi.
- Si cambiar el tipo reinicia los parametros a sus valores por defecto, y si
  la mesa contesta ya con los nuevos justo despues.
- Los rangos de Hall y Stereo delay contra la pantalla de la mesa.
- «Mood filter»: el comentario de Maillot dice 8 parametros, pero su codigo
  (`XFILT`, en `XAir_fxparse.c`) escribe 14. La app usa 14.
- Direcciones exactas de envio a efectos desde cada canal (probablemente
  `/ch/NN/mix/07..10/level`) y de los retornos `/rtn/1..4/mix/...`.
- Si todos los algoritmos caben en los 4 huecos o hay restricciones. La app
  ofrece todos en cualquiera.

[^maillot]: Patrick-Gilles Maillot, `XAir_fxparse1.c`.
[^xair-api]: onyx-and-iris, `xair-api-python`.

Relacionado: [Procesado de canal](/protocol/channel-processing.md), [Medidores](/protocol/meters.md).

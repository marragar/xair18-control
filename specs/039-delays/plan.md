# Plan 039: Parametros de los delays

Spec: [spec.md](spec.md)

## Enfoque

Solo datos: un JSON por algoritmo, con lo que dice `XAir_fxparse1.c`.

## Cambios por capa

- frontend: 3 archivos JSON.

## Riesgos

- Nada comprobado con la mesa. En «3-tap delay» la fuente llama «dry» al primer
  parametro pero lo convierte como un tiempo 1..3000: se toma como tiempo.
- En «Modulation delay» la fuente da dos juegos de nombres para el tipo de
  reverb (AMB/CLUB/HALL y AMB/SML/LRG).

## Estrategia de pruebas

- Contraste con la fuente por script y recorrido en navegador (1440 y 390 px).

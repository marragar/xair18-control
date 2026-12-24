# Plan 053: Interfaz tactil y adaptable

Spec: [spec.md](spec.md)

## Enfoque

Solo CSS. Las reglas de tamano que ya se aplican por debajo de 700 px pasan a
aplicarse tambien con `(pointer: coarse)`. La disposicion (barra inferior, ancho
de las tiras) sigue dependiendo solo del ancho.

## Cambios por capa

### frontend

- `app.css`: botones, campos y segmentados; seleccion y doble toque.
- Componentes que fijan su propio tamano: tiras, paneo, nivel horizontal y los
  que senale la comprobacion.

## Conocimiento (docs/knowledge)

- Nada nuevo del mezclador.

## Estrategia de pruebas

- Navegador sin ventana en modo tactil: medir los controles de cada pantalla en
  390x844, 844x390 y 1180x820, y gestos de dedo sobre la escucha.
- Falta probarlo en moviles y tablets de verdad, sobre todo iPhone.

## Riesgos y alternativas

- Un portatil con pantalla tactil solo cambia si su puntero principal es el
  dedo: con raton o panel tactil se queda como estaba.

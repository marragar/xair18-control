# Plan 041: Parametros de los efectos de dinamica y ecualizacion

Spec: [spec.md](spec.md)

## Enfoque

Solo datos: un JSON por algoritmo, con lo que hacen `XAir_fxparse1.c` y `XAir_fxparse.c`.

## Cambios por capa

- frontend: 19 archivos JSON.

## Riesgos

- Nada comprobado con la mesa.
- La fuente solo dice que un GEQ tiene 32 valores de -15 a 15: que son 31 tercios de octava y un nivel general es una suposicion.
- En el EQ de programa la fuente escribe «0» como primera frecuencia de graves: se toma por 20 Hz.

## Estrategia de pruebas

- La prueba `tests/effect_params.rs` comprueba que cada descripcion tiene tantos
  parametros como dice el dominio.
- Contraste de rangos y tipos con la fuente por script (leida como texto).
- Recorrido en navegador con la mesa simulada (1440 y 390 px).

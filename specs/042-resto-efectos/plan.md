# Plan 042: Parametros del resto de efectos

Spec: [spec.md](spec.md)

## Enfoque

Solo datos: un JSON por algoritmo, con lo que hacen `XAir_fxparse1.c` y `XAir_fxparse.c`.

## Cambios por capa

- frontend: 20 archivos JSON.
- app: la prueba de las descripciones exige los 61.

## Riesgos

- Nada comprobado con la mesa.
- La medicion del combinator tiene dos juegos de nombres en la fuente.

## Estrategia de pruebas

- La prueba `tests/effect_params.rs` comprueba que cada descripcion tiene tantos
  parametros como dice el dominio.
- Contraste de rangos y tipos con la fuente por script (leida como texto).
- Recorrido en navegador con la mesa simulada (1440 y 390 px).

# Plan 040: Parametros de los efectos de modulacion

Spec: [spec.md](spec.md)

## Enfoque

Solo datos: un JSON por algoritmo, con lo que hacen `XAir_fxparse1.c` y `XAir_fxparse.c`.

## Cambios por capa

- domain: el mood filter pasa a 14 parametros.
- frontend: igual en la lista de `effects.ts`; una prueba la compara con el dominio.
- frontend: 8 archivos JSON.

## Riesgos

- Nada comprobado con la mesa.
- En el mood filter el comentario de la fuente dice 8 parametros y su codigo escribe 14: se sigue el codigo.

## Estrategia de pruebas

- La prueba `tests/effect_params.rs` comprueba que cada descripcion tiene tantos
  parametros como dice el dominio.
- Contraste de rangos y tipos con la fuente por script (leida como texto).
- Recorrido en navegador con la mesa simulada (1440 y 390 px).

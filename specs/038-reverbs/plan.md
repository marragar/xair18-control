# Plan 038: Parametros de las reverbs

Spec: [spec.md](spec.md)

## Enfoque

Solo datos: un JSON por algoritmo en `src/lib/effect-params/`. Nombres, orden,
rangos y escalas salen de `XAir_fxparse1.c` de P.-G. Maillot.

## Cambios por capa

- frontend: 9 archivos JSON.
- tauri: prueba `tests/effect_params.rs`.

## Riesgos

- Nada comprobado con la mesa. En «Vintage reverb» (modulacion) y «Vintage room»
  (tamano, primeras reflexiones y reflexiones izquierda y derecha) el comentario
  de la fuente no coincide con su codigo: se sigue el codigo.

## Estrategia de pruebas

- Los rangos se contrastan con un script contra el archivo fuente; la pantalla
  se recorre en navegador sin ventana (1440 y 390 px).

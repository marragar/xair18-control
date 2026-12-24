# Plan 082: Tempo para el delay

Spec: [spec.md](spec.md)

## Enfoque

Solo interfaz: se escribe el parametro de tiempo con lo que ya hay (spec 037).
Cual es ese parametro lo dice la descripcion del algoritmo (`"tempo": true`),
asi que un efecto descrito despues lo hereda sin tocar codigo.

## Cambios por capa

- frontend: `tempo.ts`, `TempoCard.svelte`, `setDelayTime` en el store, marca `tempo` en 4 JSON.

## Riesgos

- El tiempo sale bien solo si el rango 1..3000 ms de la fuente es el de la mesa.
- Las figuras propias del efecto (izquierda, derecha, toques) multiplican el tiempo.

## Estrategia de pruebas

- Frontend en navegador sin ventana con Tauri simulado (1440 y 390 px).

# Plan 173: marcar «Lo suyo» sin servir las escuchas

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend. `musician_own` y los ajustes ya funcionan con el servidor
apagado; lo único que lo impedía era la condición de `MusiciansView.svelte`.

## Cambios por capa

### frontend

- `MusiciansView.svelte`: la lista de escuchas y «Lo suyo» salen siempre; el
  resto de tarjetas, solo con el servidor encendido.

## Estrategia de pruebas

- `npm run check`, `cargo test` y recorrido en navegador sin ventana con la mesa
  simulada del manual (`tools/manual`).

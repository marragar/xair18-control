# Plan 079: Choques de frecuencias

Spec: [spec.md](spec.md)

## Enfoque

Solo pantalla: se usa el analizador que ya llega (spec 075).

## Cambios por capa

- frontend: `clashes.ts` (donde chocan), `clashes.svelte.ts` (medicion) y
  `ClashCard.svelte`.
- domain, application, infra y comandos: nada.

## Conocimiento (docs/knowledge)

Nada nuevo: depende de que las 100 bandas vayan de 20 Hz a 20 kHz, ya anotado.

## Estrategia de pruebas

Navegador sin ventana. Con la mesa, ver tareas.

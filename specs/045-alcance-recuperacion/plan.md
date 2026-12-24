# Plan 045: Que recupera cada escena

Spec: [spec.md](spec.md)

## Enfoque

El dominio sabe que marcas cubre cada interruptor; la mesa guarda el alcance. La app
lee, modifica solo lo pedido y escribe.

## Cambios por capa

- domain: `scope.rs` con `RecallScope`, `ScopeItem`, `ScopePreset` y `Coverage`.
- application: `get_recall_scope` y `set_recall_scope` en el puerto; `GetRecallScope` y
  `SetRecallScope`.
- infra-osc: `/-snap/NN/scope`, cadena de 59 `+`/`-`; al escribir se pregunta hasta ver
  el valor nuevo, como con el nombre.
- infra-fake: lo guarda por hueco. No lo aplica al cargar.
- tauri: `get_recall_scope`, `set_recall_scope` y `apply_scope_preset`.
- frontend: `scenes` guarda el alcance de la escena elegida; `ScopeCard.svelte` en
  `ScenesView`.

## Conocimiento

- [Escenas](../../docs/knowledge/protocol/snapshots.md): correspondencia de los
  interruptores. Sigue en `draft`.

## Estrategia de pruebas

- Dominio (indices y atajos), casos de uso con el fake, loopback en infra-osc y
  navegador simulado a 1440 y 390 px.

# Plan 044: Renombrar y borrar escenas

Spec: [spec.md](spec.md)

## Cambios por capa

- application: `RenameSnapshot` y `DeleteSnapshot`.
- infra-osc: escribir `/-snap/NN/name` y `/-snap/delete`. infra-fake: lo mismo.
- tauri: `rename_snapshot`, `delete_snapshot`.
- frontend: `scenes.rename`, `scenes.remove` y sus botones en `ScenesView`.

## Estrategia de pruebas

- Casos de uso con el fake y navegador simulado a 1440 y 390 px.

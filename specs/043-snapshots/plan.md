# Plan 043: Listar, cargar y guardar escenas de la mesa

Spec: [spec.md](spec.md)

## Enfoque

La mesa hace el trabajo; la app manda `/-snap/load` y `/-snap/save` y vuelve a leer.
Las respuestas a nuestras consultas llegan tambien como eventos: un aviso de escena
con el mismo numero justo despues de preguntarlo no cuenta como una carga.

## Cambios por capa

- domain: `SnapshotId` (1..64) y `SnapshotName` (31).
- application: `GetSnapshots`, `GetCurrentSnapshot`, `LoadSnapshot`, `SaveSnapshot`;
  eventos `SnapshotChanged` y `SnapshotRenamed`.
- infra-osc: `/-snap/{index,load,save,name}` y `/-snap/NN/name`.
- infra-fake: guarda y recupera faders, mutes y parametros.
- tauri: `get_snapshots`, `get_current_snapshot`, `load_snapshot`, `save_snapshot`.
- frontend: `stores/scenes.svelte.ts`, `ScenesView.svelte`, `TopBar.svelte`. Al
  cambiar de escena, `mixer.generation` monta de nuevo la pantalla y cada bloque
  lee lo suyo.

## Conocimiento

- [Escenas](../../docs/knowledge/protocol/snapshots.md) sigue en `draft`.

## Estrategia de pruebas

- Dominio, casos de uso con el fake, direcciones en infra-osc y navegador simulado a
  1440 y 390 px.

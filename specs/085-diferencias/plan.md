# Plan 085: Que ha cambiado desde la escena

Spec: [spec.md](spec.md)

## Cambios por capa

- application: `CompareDesk` recuerda la referencia y usa `ReadDesk` y `ApplyDesk` de la
  spec 046. `ReadDesk` lee primero lo basico de todas las tiras.
- tauri: `remember_desk`, `get_differences` y `restore_strips`. La referencia vive en la
  sesion: al cambiar de mesa se olvida sola.
- frontend: `controls.ts` (nombres y formato), `stores/differences.svelte.ts`,
  `DifferencesCard.svelte` y `ToolsView.svelte`.

## Estrategia de pruebas

- `CompareDesk` con el fake y navegador simulado a 1440 y 390 px.

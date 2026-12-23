# Plan 072: Atajos de teclado

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend. Un unico oyente de teclado en `AppShell`, asi que con la pantalla
bloqueada o la de conexion no hay atajos. Los controles que usan una tecla la
marcan con `preventDefault` y el atajo la respeta.

## Cambios por capa

- `shortcuts.ts`: acciones, teclas de fabrica y como se escribe una combinacion.
- `stores/keyboard.svelte.ts`: que hace cada accion.
- `stores/nav.svelte.ts`: si la tira elegida esta marcada.
- `stores/settings.svelte.ts`: `shortcuts` y `useShortcuts`.
- `ShortcutsCard.svelte`, `SettingsView.svelte`, `ChannelStrip.svelte`.

## Estrategia de pruebas

- Navegador simulado: criterios de aceptacion, a 1440 px; a 390 px no hay
  pestana.

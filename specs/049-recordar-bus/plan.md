# Plan 049: Recordar el bus por dispositivo

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend: la IP, el rol y el bus en los ajustes guardados; la entrada en una mesa pasa a `session.svelte.ts`, que usan la pantalla de conexion y el arranque.

## Cambios por capa

- frontend: `session.svelte.ts`, `App.svelte`, `DiscoveryView.svelte`, `MonitorView.svelte`, `SettingsView.svelte`, `settings.svelte.ts`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

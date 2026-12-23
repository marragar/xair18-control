# Plan 019: Navegacion por capas de tiras

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend. Los ajustes van en `localStorage`.

## Cambios por capa

- frontend: `settings.svelte.ts`, `SettingsView.svelte`, capa «Mi capa» en `MixerView`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

# Plan 070: Ajustes de la app y temas

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend: variables CSS por atributos en la raiz y eventos de puntero para el arrastre relativo.

## Cambios por capa

- frontend: `settings.svelte.ts`, `SettingsView.svelte`, temas en `app.css`, arrastre en `ChannelStrip.svelte`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

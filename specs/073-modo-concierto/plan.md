# Plan 073: Modo concierto

Spec: [spec.md](spec.md)

## Enfoque

Es un seguro contra toques accidentales en este dispositivo, asi que vive en el frontend: un ajuste guardado y una comprobacion en el store, que es el unico sitio que escribe en la mesa. Los moviles de los musicos ya solo pueden tocar envios y su volumen.

## Cambios por capa

- **frontend**: ajuste `concert`, guarda en `mixer.svelte.ts`, `ConcertToggle`, controles desactivados.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

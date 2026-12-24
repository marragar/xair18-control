# Plan 064: Detector de acoples

Spec: [spec.md](spec.md)

## Enfoque

Reconocer el pico es del `domain`; escuchar y elegir la banda, de `application`.
La app pasa las tramas del analizador al detector y avisa a la ventana. El
frontend decide que senal se escucha (los turnos), y cuando cortar.

## Cambios por capa

- **domain**: `feedback.rs`, `GeqBand::nearest`.
- **application**: `FeedbackWatch`, `FeedbackCut`.
- **app Tauri**: `listen_feedback`, `cut_feedback`, `restore_cut`, evento `feedback`.
- **frontend**: `feedback.svelte.ts`, `FeedbackCard`, aviso en `TopBar`.

## Riesgos

Los umbrales estan puestos a ojo: hay que ajustarlos con la mesa y un micro. La
escala de frecuencias de las 100 bandas del analizador es una suposicion
(spec 075); si no es esa, se cortaria al lado.

## Pruebas

Detector y casos de uso contra `infra-fake`, y navegador sin ventana.

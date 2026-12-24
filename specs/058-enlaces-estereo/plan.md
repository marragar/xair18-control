# Plan 058: Enlaces estereo

Spec: [spec.md](spec.md)

## Enfoque

Se amplia el enlace de buses que ya se leia (spec 016) a las entradas y se
anade la escritura. La pareja se nombra por su tira impar.

## Cambios por capa

- domain: `ChannelId::stereo_pair`.
- application: `get/set_stereo_link` en el puerto; `SetStereoLink`; evento `StereoLinkChanged`.
- infra: `/config/chlink/N-M` y `/config/buslink/N-M`; la mesa falsa guarda el enlace por pareja.
- tauri: `set_stereo_link`.
- frontend: `RoutingView.svelte`.

## Riesgos

- Escribir el enlace no se ha probado con la mesa, ni que copia al enlazar.
- La app lee 16 direcciones mas al conectar.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; direcciones OSC en `address.rs`; frontend
  en navegador sin ventana con Tauri simulado (1440 y 390 px).

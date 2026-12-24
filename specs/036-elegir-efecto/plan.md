# Plan 036: Elegir el tipo de efecto

Spec: [spec.md](spec.md)

## Enfoque

La mesa guarda un numero 0..60 en `/fx/N/type`. El dominio solo valida el
rango; nombres, familias y dibujos son de la interfaz (`effects.ts`).

## Cambios por capa

- domain: `EffectType`.
- application: `get/set_effect_type` en el puerto; `FxRack`; evento de cambio.
- infra: OSC y fake.
- tauri: `get_effects`, `set_effect`; evento `fxtype`.
- frontend: `effects.ts`, `EffectsView.svelte`, `EffectMix.svelte`, `EffectCatalog.svelte`; ajuste `favoriteFx`.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; direcciones OSC en `address.rs`; frontend
  en navegador sin ventana con Tauri simulado (1440 y 390 px).

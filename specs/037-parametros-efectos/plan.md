# Plan 037: Parametros de efecto descritos como datos

Spec: [spec.md](spec.md)

## Enfoque

La mesa guarda cada parametro como float 0..1 o como entero. El dominio solo
sabe eso y cuantos tiene cada algoritmo. Nombres, rangos, escalas y opciones son
de la interfaz: un JSON por algoritmo en `src/lib/effect-params/`, con `params`
en el orden de `/fx/N/par/01..`. La posicion del mando es el propio valor de la
mesa; el rango solo sirve para escribir el texto.

## Cambios por capa

- domain: `FxParam`, `ParamValue`, `EffectType::param_count`.
- application: `get/set_effect_param` en el puerto; `FxRack::params` y `set_param`; evento.
- infra: OSC y fake (cargar un algoritmo olvida sus parametros).
- tauri: `get_effect_params`, `set_effect_param`; evento `fxparam`.
- frontend: `effect-params.ts` y sus JSON, `EffectParams.svelte`.

## Riesgos

- Rangos y cuentas salen de `XAir_fxparse1.c` de P.-G. Maillot, sin comprobar con
  la mesa. En «Mood filter» ese archivo se contradice (dice 8 parametros y su
  lista de tipos tiene 14).

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; direcciones OSC en `address.rs`; frontend
  en navegador sin ventana con Tauri simulado (1440 y 390 px).

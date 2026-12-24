# Plan 029: Insert de efectos

Spec: [spec.md](spec.md)

## Enfoque

La mesa guarda `insert/sel` (entero) e `insert/on` (0/1). El entero es el
indice de su lista: en canales y buses `OFF, FX1A, FX1B ... FX4B`; en el master
`OFF, FX1 ... FX4`. El dominio valida el rango segun la tira.

## Cambios por capa

- domain: `InsertSlot`, `ChannelId::insert_slots`.
- application: `get/set_insert_slot` y `get/set_insert_on` en el puerto; `Inserts`; eventos.
- infra: OSC y fake.
- tauri: `get_inserts`, `set_insert_slot`, `set_insert_on`; eventos `insertslot`, `inserton`.
- frontend: bloque `insert`, `InsertCard.svelte`.

## Riesgos

- Los valores salen de las listas de `XAirSetScene.h` (P.-G. Maillot), sin
  comprobar con la mesa. Que los buses usen lados A/B es una suposicion.
- Para saber que huecos estan ocupados se leen las 23 tiras al abrir la tarjeta.

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; direcciones OSC en `address.rs`; frontend
  en navegador sin ventana con Tauri simulado (1440 y 390 px).

# Tareas 001: Descubrir el mezclador en la red local

Spec: [spec.md](spec.md) | Plan: [plan.md](plan.md)

Nota: las tareas marcadas se escribieron en el esqueleto inicial **sin
compilar** (no habia toolchain de Rust en la maquina). T0 es lo primero.

## Verificacion del esqueleto

- [x] T0: Instalar Rust stable y dejar `cargo test --workspace` y
  `cargo clippy --workspace --all-targets -- -D warnings` en verde; corregir lo
  que falle.

## domain

- [x] T1: `MixerInfo` con ip, name, model, firmware y `Display`.

## application

- [x] T2: Puerto `DiscoveryPort`.
- [x] T3: Caso de uso `DiscoverMixers` (timeout cero invalido, orden por IP,
  dedupe).
- [x] T4: Tests de integracion con `FakeDiscovery` (CA-3, CA-4, CA-5 a nivel
  de caso de uso, RF-6).

## infra

- [x] T5: `FakeDiscovery` con `set_offline` y `with_sample`.
- [x] T6: `codec::parse_xinfo` + tests unitarios (CA-6).
- [x] T7: `OscDiscovery` con broadcast y timeout.
- [x] T8: Test loopback de `OscDiscovery`.
- [x] T9: Probado con XR18V2 fw 1.19 en modo AP (192.168.1.1): `255.255.255.255`
  sin ligar NO basta si Ethernet esta en la misma subred (RF-10).
- [x] T9b: Busqueda por interfaz (RF-10) + tests loopback.

## app Tauri / frontend

- [x] T10: Crear el crate de la app Tauri (hecho junto con la spec 002, sin
  spec de arranque aparte).
- [x] T11: Comando `discover_mixers` + `MixerInfoDto` (RF-9).
- [x] T12: Modulo cliente `discoverMixers` y store `discovery` en Svelte.
- [x] T13: Vista de lista con estados buscando / vacio / error y boton
  "Buscar de nuevo"; busqueda automatica al iniciar (RF-1, RF-7, CA-1, CA-2).

## Conocimiento y cierre

- [x] T14: Actualizar `docs/knowledge/protocol/discovery.md` con lo verificado,
  pasar a `stable` con `verified` y anotar en `docs/knowledge/log.md`.
- [x] T15: Cambiar el estado de la spec a "implementada".

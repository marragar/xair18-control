# Plan 001: Descubrir el mezclador en la red local

Spec: [spec.md](spec.md)

## Enfoque

Caso de uso `DiscoverMixers` sobre el puerto `DiscoveryPort`. El adaptador
`OscDiscovery` envia `/xinfo` por broadcast y recoge respuestas hasta el
timeout. Un comando Tauri fino expone el caso de uso; el frontend (Svelte)
muestra la lista mediante el modulo cliente y un store.

## Cambios por capa

### domain

- `MixerInfo { ip, name, model, firmware }` con getters. Sin validaciones
  extra: lo que llega del mezclador se muestra tal cual.

### application

- Puerto `DiscoveryPort::discover(timeout) -> Result<Vec<MixerInfo>, PortError>`.
- Caso de uso `DiscoverMixers::execute(timeout)`:
  - rechaza `Duration::ZERO` con `AppError::InvalidInput` (RF-6);
  - ordena por IP y deduplica (RF-4), aunque el adaptador ya deduplique, para
    no depender de el.

### infra-osc

- `OscDiscovery` (`discovery.rs`): socket en `0.0.0.0:0` con broadcast, envia
  `/xinfo` a `255.255.255.255:10024` (configurable con `with_target`), escucha
  con `tokio::time::timeout` hasta la fecha limite, ignora errores puntuales de
  `recv` y datagramas invalidos (RF-5).
- `codec::parse_xinfo`: exige 4 strings; usa la IP de origen.

### infra-fake

- `FakeDiscovery`: lista fija, `set_offline(true)` para simular errores,
  `with_sample()` para desarrollo de UI sin mesa.

### app Tauri (comandos)

- Comando `discover_mixers(timeout_ms: u32)`:
  - construye `Duration`, llama a `DiscoverMixers::execute`;
  - convierte `MixerInfo` en `MixerInfoDto { ip: String, name, model, firmware }`
    (serde vive aqui, no en el dominio);
  - errores como `String` legible.
- Seleccion de adaptador: `OscDiscovery` por defecto; `FakeDiscovery` con una
  feature o variable de entorno para desarrollo (a decidir al crear el crate).

### frontend (Svelte 5)

- Modulo cliente: `discoverMixers(timeoutMs)` envuelve `invoke`.
- Store `discovery`: estado `idle | searching | done | error`, lista, error.
- Componente de lista con estados vacio/error y boton "Buscar de nuevo"
  deshabilitado durante la busqueda (RF-7). Busqueda automatica al montar (RF-1).

## Conocimiento (docs/knowledge)

- `/protocol/discovery.md` ya existe en `draft`. Tras la prueba con hardware:
  confirmar formato de respuesta, comportamiento multi-interfaz e IP en modo AP;
  pasar a `stable` con `verified`; anotar en `log.md`.

## Estrategia de pruebas

- application (`tests/use_cases.rs`): orden + dedupe, lista vacia, timeout
  cero, error de puerto.
- infra-osc: unitarias de `parse_xinfo`; integracion en loopback con un
  respondedor UDP (`tests/loopback.rs`).
- Manual: XR18 real en la LAN, en Windows y otro SO.

## Riesgos y alternativas

- Broadcast limitado por interfaz: alternativa enumerar interfaces y enviar a
  cada broadcast de subred (requeriria un crate extra en infra-osc).
- Firewall: documentar en README si hace falta abrir el puerto.
- Si el broadcast falla, la spec futura de IP manual cubre el hueco.

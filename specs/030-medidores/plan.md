# Plan 030: Suscripcion y decodificacion de medidores

Spec: [spec.md](spec.md)

## Enfoque

El dominio describe que puntos trae cada bloque y en que orden; la
infraestructura solo parte el binario segun esa tabla. Los niveles van por un
canal propio, aparte de los cambios de parametros.

## Cambios por capa

- domain: `meter.rs` (`MeterLevel`, `MeterPoint`, `MeterBlock`, `MeterReading`,
  `MeterFrame`).
- application: puerto `watch_meters` y `next_meters`; `WatchMeters` y
  `NextMeters`.
- infra-osc: `meters.rs` (descifrado y tarea de renovacion). El orden de bytes
  se deduce del entero de tamano que abre el bloque: es pequeno, asi que solo
  uno de los dos ordenes da un numero razonable.
- infra-fake: niveles puestos a mano con `simulate_meters`.
- tauri: comando `watch_meters` y evento `mixer-meters`.
- frontend: `stores/meters.svelte.ts`. Quien pinta niveles pide su bloque al
  montarse y lo suelta al desmontarse.

## Conocimiento (docs/knowledge)

- `meters.md` sigue en `draft`: se anade lo que supone la app.

## Estrategia de pruebas

- Dominio y descifrado con bloques hechos a mano en los dos ordenes de bytes;
  casos de uso contra `infra-fake`; peticion, renovacion y reintento en loopback.

## Riesgos y alternativas

- Si el orden de aux y retornos fuese el contrario, se cambia una linea de
  `MeterBlock::points`.
- Renovar con el mismo temporizador que `/xremote` era mas simple, pero al
  perderse un paquete no habria niveles en 8 s.

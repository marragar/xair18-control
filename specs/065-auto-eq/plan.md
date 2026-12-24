# Plan 065: Auto EQ de sala

Spec: [spec.md](spec.md)

## Enfoque

El frontend dirige la medicion: genera el ruido con Web Audio y promedia en
potencia las tramas del analizador. El calculo de la correccion es del `domain`;
leer y escribir el ecualizador del principal, de `application`.

## Cambios por capa

- **domain**: `room.rs`, `GeqBand::frequency`.
- **application**: `RoomEq`.
- **app Tauri**: `get_master_eq`, `switch_master_eq`, `set_master_eq`, `propose_room_eq`.
- **frontend**: `room.svelte.ts`, `noise.ts`, `AutoEqCard`.

## Riesgos

Depende de que las 100 bandas del analizador vayan de 20 Hz a 20 kHz como se
supone (spec 075) y de que el analizador sea de ancho proporcional, para que el
ruido rosa se vea plano. Las dos cosas hay que comprobarlas con la mesa.

## Pruebas

Calculo y caso de uso contra `infra-fake`, y navegador sin ventana.

# Plan 061: Grupos de canales

Spec: [spec.md](spec.md)

## Enfoque

La logica va en `application`, como los enlaces de escuchas: asi vale igual para
los faders, el teclado y deshacer, y la curva del fader no se repite en el
frontend. Se recuerdan los dB que se querian poner a quien va detras, para no
perder la diferencia al recortar o redondear.

## Cambios por capa

- **application**: `groups.rs` (`Groups`, `GroupedMix`), que envuelve a
  `TechnicianMix` para que las escuchas enlazadas sigan funcionando.
- **app Tauri**: `set_groups`, `move_group`, `set_group_mute`, `set_group_solo`;
  `set_fader` y los envios reciben `gesture`, que distingue un arrastre del
  siguiente.
- **frontend**: `groups.svelte.ts`, `GroupStrip`, `GroupEditor`, capa «Grupos»,
  `FaderKnob` (sale de `ChannelStrip`).

## Pruebas

Casos de uso contra `infra-fake` y navegador sin ventana.

## Riesgos

- Arrastrar un grupo grande son dos mensajes por canal y paso; con la mesa real
  puede ir con retraso. Sin medir.

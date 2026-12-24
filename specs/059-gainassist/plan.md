# Plan 059: GainAssist

Spec: [spec.md](spec.md)

## Enfoque

Un caso de uso, `AssistedGain`, lee todo lo que depende de la ganancia, calcula
los valores nuevos y los escribe. Recuerda en memoria los dB que queria poner,
porque la mesa redondea y recorta; si al volver lo que hay no es lo que escribio,
alguien lo ha tocado y parte de lo que hay.

## Cambios por capa

- **domain**: `SendTap::before_fader`.
- **application**: `gain_assist.rs`.
- **app Tauri**: `set_gain` recibe `assist` y devuelve la ganancia y si algo no
  ha cabido. Lo compensado sale con el origen de «lo que cambia solo», para que
  la ventana y los moviles lo pinten.
- **frontend**: ajuste `gainAssist`, `GainAssistCard`, nota en el previo.

## Pruebas

Casos de uso contra `infra-fake` y navegador sin ventana.

## Riesgos

- Con muchos envios son unas veinte lecturas por cambio de ganancia; con la mesa
  real puede notarse al arrastrar. Sin medir.
- No se sabe si en una pareja estereo la mesa copia la ganancia al otro canal.

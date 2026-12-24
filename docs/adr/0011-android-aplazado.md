# ADR 0011: La app Android queda aplazada; los musicos usan el navegador

- Estado: aceptado
- Fecha: 2026-12-24
- Epica: [#9](https://github.com/marragar/xair18-control/issues/9)
- Aplaza: [ADR 0005](0005-movil-android-primero.md) y la via directa a la mesa
  del [ADR 0006](0006-acceso-de-los-musicos.md)

## Contexto

La app movil se planteo para que cada musico ajustase su escucha desde el
telefono. Eso ya lo hace el ordenador, que sirve la escucha al navegador
(specs 076 y 077), tambien en iPhone, aunque falta probarlo en aparatos reales.

Una app Android anadiria entorno de compilacion (SDK y NDK), el permiso de red
local de Android 17, firma, reparto y pruebas en aparatos, y dejaria fuera a
quien tenga iPhone.

## Decision

No se hace por ahora. #9, #50 y #51 quedan abiertas con la etiqueta `backlog`.

La interfaz tactil (#53) si se hace: sirve para el navegador del movil y para
ordenadores con pantalla tactil.

## Consecuencias

- Los musicos dependen de que el ordenador este encendido y con la app abierta.
- Quien quiera hablar directamente con la mesa desde el movil tiene las apps de
  Behringer o Mixing Station, sin los limites de esta app.
- Se retoma si hace falta ajustar con el ordenador apagado, o si se quiere la
  consola completa en una tablet sin ordenador.
- El codigo sigue sin cerrar la puerta a Android (ADR 0005).

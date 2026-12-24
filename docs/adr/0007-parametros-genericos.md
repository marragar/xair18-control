# ADR 0007: Los parametros de procesado comparten un unico camino

- Estado: propuesto (turno de noche del 2026-12-23; falta el visto bueno del equipo)
- Fecha: 2026-12-23

## Contexto

Nombre, fader, mute, paneo o ganancia tienen cada uno su tipo, sus dos metodos
en `MixerPort`, sus casos de uso, su comando y su evento. Son pocos y cada uno
tiene reglas propias.

El procesado de canal (low-cut, gate, compresor, EQ) son unos 50 parametros por
tira que solo se diferencian en la direccion, el rango y la escala. Con el mismo
patron serian mas de 200 funciones iguales. Ademas, copiar canales, los presets,
deshacer y las escenas en archivo necesitan recorrerlos todos.

## Decision

- El dominio tiene un enum `Param` con todos ellos. `Param::scale` da rango,
  escala y paso; `Param::in_block`, que parametros tiene cada tira.
- Un valor valido es un `Setting` (parametro + valor en su unidad). Solo se
  construye dentro de rango.
- `MixerPort` tiene `set_param` y `get_param`, y un evento `ParamChanged`.
- La direccion OSC de cada uno vive en `infra-osc` (`address::param_suffix`).
- El frontend recibe de cada parametro el valor, la posicion `0..1` y el rango:
  no reimplementa las escalas.
- Lo que ya existe (fader, mute, ganancia...) se queda como esta.

## Consecuencias

- Anadir un parametro son tres lineas: variante, escala y direccion.
- El compilador no impide pedir un parametro a una tira que no lo tiene: se
  comprueba en el caso de uso.
- Hay dos estilos en el puerto. Si se unifican, sera hacia este.

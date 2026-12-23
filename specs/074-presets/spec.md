# Spec 074: Presets de canal y comparar antes y ahora

- Issue: [#74](https://github.com/marragar/xair18-control/issues/74)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [022](../022-low-cut/spec.md), [023](../023-gate/spec.md), [024](../024-compresor/spec.md), [025](../025-eq/spec.md)

## Problema

Empezar el procesado de cada canal desde cero es lento, y cuesta saber si un cambio
mejora el sonido.

## Historias de usuario

- Como tecnico, quiero partir de un preset de bombo y retocarlo.
- Como tecnico, quiero guardar lo que me ha funcionado para otro dia.
- Como tecnico, quiero oir como estaba el canal antes de tocarlo y volver.

## Alcance

### Incluido

- Presets de la app por instrumento y propios, para el bloque que se ve o para el
  canal entero.
- «Antes / Ahora» del procesado del canal.

### Excluido

- Ganancia, 48 V, fader y envios: dependen del micro y de la mezcla, no del
  instrumento.
- Compartir presets entre dispositivos. Presets de buses.

## Requisitos funcionales

- **RF-1**: Un preset lleva low-cut, gate, EQ y compresor. No lleva lo que es de cada
  montaje: trim de USB, polaridad y a quien escucha el gate o el compresor.
- **RF-2**: En la pestana de un bloque se elige aplicar solo ese bloque o todo el
  canal; en General, todo el canal.
- **RF-3**: El preset que corresponde al simbolo del canal (#103) se ofrece primero.
- **RF-4**: Los propios se guardan en el dispositivo con nombre. Uno con el mismo
  nombre se sustituye; borrar pide confirmacion.
- **RF-5**: Aplicar un preset se deshace de una vez (#71).
- **RF-6**: Tras aplicarlo se vuelve a leer la mesa y se repite lo que falte; si aun
  asi falta algo, se avisa.
- **RF-7**: «Antes» es como estaba el procesado al abrir el canal por primera vez en
  esta sesion, o cuando se pulso «Fijar como antes». Se puede retocar en los dos
  lados: cada uno recuerda lo suyo y no se pierde nada.
- **RF-8**: Los presets de la app no suben el volumen (ganancia del compresor a 0).

## Requisitos no funcionales

- **RNF-1**: Las escrituras se separan 10 ms: la mesa descarta los mensajes en
  rafaga.

## Criterios de aceptacion

- **CA-1**: Aplico «Bombo» al canal 1 desde EQ con «Solo EQ»: cambia el EQ y no el
  compresor. Deshacer lo devuelve de una vez.
- **CA-2**: Guardo «Mi voz», lo aplico en otro canal y queda igual. Sigue ahi al
  reabrir la app.
- **CA-3**: Cambio el EQ, pulso «Antes»: la mesa vuelve a lo de antes; pulso
  «Ahora»: vuelve mi cambio.

## Preguntas abiertas

- Los valores de los presets son un punto de partida sin escuchar: hay que
  validarlos con la mesa.

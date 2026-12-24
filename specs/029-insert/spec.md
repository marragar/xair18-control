# Spec 029: Insert de efectos en canales y buses

- Issue: [#29](https://github.com/marragar/xair18-control/issues/29)
- Epica: [#4](https://github.com/marragar/xair18-control/issues/4)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83). No dibuja el insert: se disena aqui.
- Depende de: [021-canal](../021-canal/spec.md), [036-elegir-efecto](../036-elegir-efecto/spec.md)

## Problema

No se puede insertar un efecto en un canal o bus.

## Historias de usuario

- Como tecnico, quiero insertar un procesador en una tira y quitarlo sin salir de «Canal».

## Diseno

Un bloque «Insert» mas en «Canal», con una tarjeta como las otras: lista
«Efecto insertado», boton de activado y atajo «Ajustar el efecto».

## Alcance

### Incluido

- Entradas y buses: un lado (A o B) de un procesador. Master: un procesador entero.
- Activar y desactivar el insert.

### Excluido

- Aux in y retornos de efectos: la mesa no les pone insert.

## Requisitos funcionales

- **RF-1**: Cada hueco ensena el algoritmo que tiene cargado el procesador.
- **RF-2**: Se dice que otras tiras usan el mismo hueco. No se impide elegirlo.
- **RF-3**: Sin procesador elegido no se puede activar.
- **RF-4**: Los cambios hechos desde otro cliente se reflejan.
- **RF-5**: En modo concierto se ve pero no se cambia (spec 073).

## Criterios de aceptacion

- **CA-1**: Elegir «FX 1 A» en el canal 1 escribe solo el insert del canal 1.
- **CA-2**: El master ofrece 4 procesadores y «Ninguno».
- **CA-3**: A 390 px no hay desplazamiento horizontal de la pagina.

## Preguntas abiertas

- Ninguna.

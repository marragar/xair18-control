# Spec 016: Fader, mute y paneo de los 6 buses

- Issue: [#16](https://github.com/marragar/xair18-control/issues/16)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [017-master-lr](../017-master-lr/spec.md)

## Problema

Los buses de monitores no se pueden controlar.

## Historias de usuario

- Como tecnico, quiero ajustar el nivel de cada salida de monitores.

## Alcance

### Incluido

- Capa «Buses» en Mezcla con las 6 tiras: nombre, color, fader, mute.
- Paneo y etiqueta «Enlazado» en los buses enlazados.

### Excluido

- Enlazar y desenlazar (#57).
- Envios de cada canal a los buses (#27).
- Solo de buses (spec 014).
- El paneo siempre visible de la maqueta: la issue lo pide solo con buses enlazados.

## Requisitos funcionales

- **RF-1**: Un selector «Entradas / Buses» encima de las tiras.
- **RF-2**: Cada bus es una tira como las demas, con «Bus n» si no tiene nombre.
- **RF-3**: El paneo se ve solo si el par (1-2, 3-4, 5-6) esta enlazado; el cambio de enlace se refleja.
- **RF-4**: Un bus que no responde no se muestra y no impide conectar.

## Criterios de aceptacion

- **CA-1**: Al mover el fader de un bus cambia su salida.
- **CA-2**: El mute silencia ese monitor.
- **CA-3**: Al enlazar 1-2 en la mesa aparece el paneo en ambos.

## Preguntas abiertas

- Ninguna.

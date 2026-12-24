# Spec 019: Navegacion por capas de tiras

- Issue: [#19](https://github.com/marragar/xair18-control/issues/19)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [018-retornos](../018-retornos/spec.md)

## Problema

Con mas de 30 tiras no caben todas a la vez, sobre todo en tablet o movil.

## Historias de usuario

- Como tecnico, quiero cambiar de grupo de tiras con un toque.
- Como tecnico, quiero una capa con lo que yo toco.

## Alcance

### Incluido

- Capas Entradas, Retornos, Buses y Mi capa.
- Elegir «Mi capa» en Ajustes, guardada en el dispositivo.
- Cada capa recuerda por donde iba; la rueda del raton desplaza las tiras.

### Excluido

- Capa «Grupos» (#61).
- Selector «Faders» de envios (#27, #28).
- El resto de ajustes (#70).

## Requisitos funcionales

- **RF-1**: El selector de capas cambia las tiras sin perder la sesion.
- **RF-2**: Mi capa muestra las tiras elegidas en el orden de la mesa; vacia, lleva a Ajustes.
- **RF-3**: El master queda fuera de las capas: esta siempre a la derecha.
- **RF-4**: Lo guardado que no se entienda se ignora y la app arranca con los valores por defecto.

## Criterios de aceptacion

- **CA-1**: Al pulsar «Buses» veo solo los buses.
- **CA-2**: Elijo tres canales en Ajustes y «Mi capa» los muestra, tambien tras reabrir la app.
- **CA-3**: Al volver a una capa esta donde la deje.

## Preguntas abiertas

- Ninguna.

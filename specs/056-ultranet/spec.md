# Spec 056: Ultranet / P16

- Issue: [#56](https://github.com/marragar/xair18-control/issues/56)
- Epica: [#10](https://github.com/marragar/xair18-control/issues/10)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [routing](../../docs/knowledge/protocol/routing.md)
- Depende de: [055-salidas](../055-salidas/spec.md)

## Problema

Las salidas Ultranet para monitores personales no se pueden configurar.

## Historias de usuario

- Como tecnico, quiero elegir que recibe cada canal del monitor personal.

## Alcance

### Incluido

- «Routing», apartado «Ultranet»: una lista por cada uno de los 16 canales.

### Excluido

- El punto de toma (`.../pos`): se conserva el que tenga la mesa.

## Requisitos funcionales

Los de la [spec 055](../055-salidas/spec.md), para los 16 canales Ultranet.

## Criterios de aceptacion

- **CA-1**: Poner «Canal 3» en Ultranet 1 escribe `/routing/p16/01/src` = 2.
- **CA-2**: A 390 px no hay desplazamiento horizontal.

## Preguntas abiertas

- Ninguna.

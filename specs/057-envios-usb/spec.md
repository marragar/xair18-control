# Spec 057: Envios USB para grabacion

- Issue: [#57](https://github.com/marragar/xair18-control/issues/57)
- Epica: [#10](https://github.com/marragar/xair18-control/issues/10)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [routing](../../docs/knowledge/protocol/routing.md)
- Depende de: [055-salidas](../055-salidas/spec.md)

## Problema

No se puede elegir que se manda al ordenador por USB.

## Historias de usuario

- Como tecnico, quiero elegir que se graba en cada pista.

## Alcance

### Incluido

- «Routing», apartado «USB»: una lista por cada uno de los 18 envios, con las
  mismas senales que una aux menos las del propio USB.

### Excluido

- El punto de toma (`.../pos`): se conserva el que tenga la mesa.

## Requisitos funcionales

Los de la [spec 055](../055-salidas/spec.md), para los 18 envios.

## Criterios de aceptacion

- **CA-1**: Poner «Principal R» en USB 2 escribe `/routing/usb/02/src` = 37.
- **CA-2**: A 390 px no hay desplazamiento horizontal.

## Preguntas abiertas

- Ninguna.

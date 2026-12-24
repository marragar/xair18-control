# Spec 055: Salidas aux y LR

- Issue: [#55](https://github.com/marragar/xair18-control/issues/55)
- Epica: [#10](https://github.com/marragar/xair18-control/issues/10)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [routing](../../docs/knowledge/protocol/routing.md)
- Depende de: [054-fuente-entrada](../054-fuente-entrada/spec.md)

## Problema

No se puede elegir que sale por cada salida fisica.

## Historias de usuario

- Como tecnico, quiero poner la escucha de cada musico en su conector.

## Alcance

### Incluido

- «Routing», apartado «Salidas aux y LR»: una lista por cada una de las 6 aux
  y otra para la principal (no esta en la maqueta; la issue la pide).
- Todas las senales que admite la mesa, agrupadas. La maqueta solo lista
  principal, buses, «FX» y canales.
- Deshacer y registro de cambios.

### Excluido

- El punto de toma (`.../pos`): se conserva el que tenga la mesa.
- La salida de auriculares (`/routing/main/02`).
- Copias de la mesa y diferencias: no incluyen las salidas.

## Requisitos funcionales

- **RF-1**: Cada salida muestra su senal y deja cambiarla.
- **RF-2**: Los cambios hechos desde otro cliente se reflejan.
- **RF-3**: En modo concierto se ve pero no se cambia (spec 073).
- **RF-4**: Tras cargar una escena se vuelven a leer.

## Criterios de aceptacion

- **CA-1**: Poner «Bus 1» en Aux 1 escribe `/routing/aux/01/src` = 26.
- **CA-2**: Si la mesa no acepta el cambio, la lista vuelve a lo anterior.
- **CA-3**: A 390 px no hay desplazamiento horizontal.

## Preguntas abiertas

- Ninguna.

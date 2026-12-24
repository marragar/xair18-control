# Spec 080: Automezcla de voces

- Issue: [#80](https://github.com/marragar/xair18-control/issues/80)
- Epica: [#11](https://github.com/marragar/xair18-control/issues/11)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [procesado de canal](../../docs/knowledge/protocol/channel-processing.md)
- ADR relacionados: [0007](../../docs/adr/0007-parametros-genericos.md)
- Depende de: [067-estructura-visual](../067-estructura-visual/spec.md)

## Problema

En charlas y presentaciones hay que abrir y cerrar micros a mano.

## Historias de usuario

- Como tecnico, quiero encender la automezcla de la mesa y decir que micros
  entran y cual manda mas.

## Alcance

### Incluido

- «Herramientas», apartado «Automezcla de voces»: encender y apagar, elegir
  micros entre las 16 entradas y la prioridad de cada uno.

### Excluido

- El segundo grupo de la mesa (Y): si un micro esta en el, se dice, pero la app
  no lo enciende.
- Ver cuanto baja cada micro (`/meters/7`).

## Requisitos funcionales

- **RF-1**: El interruptor enciende y apaga el grupo X.
- **RF-2**: Elegir un micro lo mete en el grupo X; quitarlo lo saca de cualquiera.
- **RF-3**: Cada micro elegido tiene su prioridad, de -12 a +12 dB.
- **RF-4**: Lo que se cambie desde otro cliente se refleja.
- **RF-5**: En modo concierto se ve pero no se cambia (spec 073).
- **RF-6**: La automezcla entra en las copias de la mesa, las diferencias y
  deshacer. No en los presets.

## Criterios de aceptacion

- **CA-1**: Meter el canal 1 escribe `/ch/01/automix/group` = 1.
- **CA-2**: Encender escribe `/config/amixenable/X` = 1.
- **CA-3**: A 390 px no hay desplazamiento horizontal.

## Preguntas abiertas

- Ninguna.

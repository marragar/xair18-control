# Spec 031: Pantalla de niveles: entradas

- Issue: [#31](https://github.com/marragar/xair18-control/issues/31)
- Epica: [#5](https://github.com/marragar/xair18-control/issues/5)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/meters.md](../../docs/knowledge/protocol/meters.md)
- Depende de: [030-medidores](../030-medidores/spec.md), [020-medidor-tira](../020-medidor-tira/spec.md)

## Problema

No hay una vista para ver todas las entradas a la vez.

## Historias de usuario

- Como tecnico, quiero comprobar en la prueba de lineas que llega senal por
  cada entrada, sin moverme por las tiras.

## Alcance

### Incluido

- Seccion Niveles, con los grupos «Entradas» (16 y aux in) y «USB» (18).

### Excluido

- Buses, salidas (#33) y efectos (#32). Pico y saturacion (#34).

## Requisitos funcionales

- **RF-1**: «Entradas» mide lo que entra en la mesa (bloque `/meters/2`), no la
  tira: se ve aunque el canal este silenciado o use otra fuente.
- **RF-2**: Cada medidor lleva su numero y el nombre del canal que usa esa
  entrada. Si el canal de ese numero tiene la entrada cambiada, no lleva nombre.
- **RF-3**: Los niveles de entradas solo se piden con la seccion abierta.
- **RF-4**: Todos los medidores de un grupo se ven sin desplazar en horizontal,
  tambien en el movil (en varias filas).

## Criterios de aceptacion

- **CA-1**: A 1440 px veo las 16 entradas, aux y las 18 USB sin desplazar.
- **CA-2**: A 390 px las veo todas desplazando solo en vertical.
- **CA-3**: Al salir de Niveles se dejan de pedir.

## Preguntas abiertas

- Ninguna.

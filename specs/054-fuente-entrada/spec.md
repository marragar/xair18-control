# Spec 054: Fuente de cada canal (analogica o USB)

- Issue: [#54](https://github.com/marragar/xair18-control/issues/54)
- Epica: [#10](https://github.com/marragar/xair18-control/issues/10)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [routing](../../docs/knowledge/protocol/routing.md)
- Depende de: [022-low-cut](../022-low-cut/spec.md), [058-enlaces-estereo](../058-enlaces-estereo/spec.md)

## Problema

No se puede elegir si un canal escucha su conector o el USB del ordenador.

## Historias de usuario

- Como tecnico, quiero pasar canales al USB para una prueba de sonido virtual.

## Alcance

### Incluido

- «Routing», apartado «Entradas»: selector «Analogica / USB» en los 16 canales.
- El mismo selector en el previo del canal.
- La fuente entra en las copias de la mesa, las diferencias y deshacer.

### Excluido

- Elegir que conector o que canal USB escucha cada tira (`config/insrc`,
  `config/rtnsrc`).
- El retorno aux (17-18).
- Presets: la fuente depende del montaje, no del instrumento.

## Requisitos funcionales

- **RF-1**: Cada canal muestra su fuente y deja cambiarla.
- **RF-2**: Los cambios hechos desde otro cliente se reflejan.
- **RF-3**: En modo concierto se ve pero no se cambia (spec 073).

## Criterios de aceptacion

- **CA-1**: Elegir «USB» en el canal 1 escribe `/ch/01/preamp/rtnsw` = 1.
- **CA-2**: A 390 px no hay desplazamiento horizontal.

## Preguntas abiertas

- Ninguna.

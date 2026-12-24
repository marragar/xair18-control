# Spec 040: Parametros de los efectos de modulacion

- Issue: [#40](https://github.com/marragar/xair18-control/issues/40)
- Epica: [#6](https://github.com/marragar/xair18-control/issues/6)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [efectos](../../docs/knowledge/protocol/effects.md)
- Depende de: [037-parametros-efectos](../037-parametros-efectos/spec.md)

## Problema

Chorus, flanger, phaser y similares solo se ven como parametros sin nombre.

## Historias de usuario

- Como tecnico, quiero ajustar cualquier efecto de modulacion con nombres y unidades.

## Alcance

### Incluido

- Chorus, flanger, phaser, dimensional chorus, mood filter, rotary, tremolo/panner y sub octaver (13 a 20).
- Corregir que el mood filter tiene 14 parametros, no 8.

### Excluido

- El modulation delay (26), que ya esta en #39.
- Los combinados con chorus o flanger (22 a 25), que van en #42.

## Requisitos funcionales

- **RF-1**: Cada efecto de modulacion ensena todos sus parametros con nombre, en el orden de la mesa.

## Criterios de aceptacion

- **CA-1**: Con cualquiera de los 8 cargado no aparece ningun «Parametro N».
- **CA-2**: El mood filter ensena 14 parametros.

## Preguntas abiertas

- Ninguna.

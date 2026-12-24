# Spec 039: Parametros de los delays

- Issue: [#39](https://github.com/marragar/xair18-control/issues/39)
- Epica: [#6](https://github.com/marragar/xair18-control/issues/6)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [037-parametros-efectos](../037-parametros-efectos/spec.md)

## Problema

Los delays son el segundo efecto mas usado y solo el estereo tiene nombres.

## Historias de usuario

- Como tecnico, quiero ajustar cualquier delay con nombres y unidades.

## Alcance

### Incluido

- 3-tap, 4-tap y modulation delay (algoritmos 11, 12 y 26). Stereo delay ya estaba.

### Excluido

- Los combinados con delay (21, 24, 25), que van en #42.
- Tempo (#82).

## Requisitos funcionales

- **RF-1**: Cada delay ensena todos sus parametros con nombre, en el orden de la mesa.

## Criterios de aceptacion

- **CA-1**: Con cualquiera de los 4 cargado no aparece ningun «Parametro N».

## Preguntas abiertas

- Ninguna.

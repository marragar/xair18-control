# Spec 038: Parametros de las reverbs

- Issue: [#38](https://github.com/marragar/xair18-control/issues/38)
- Epica: [#6](https://github.com/marragar/xair18-control/issues/6)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [037-parametros-efectos](../037-parametros-efectos/spec.md)

## Problema

Las reverbs son los efectos mas usados y la mayoria se ven en crudo.

## Historias de usuario

- Como tecnico, quiero ajustar cualquier reverb con nombres y unidades.

## Alcance

### Incluido

- Las 10 reverbs, algoritmos 0 a 9. Hall ya estaba (spec 037).
- Una prueba que comprueba que cada descripcion tiene tantos parametros como su algoritmo.

### Excluido

- Los combinados con reverb (21 a 23), que van en #42.

## Requisitos funcionales

- **RF-1**: Cada reverb ensena todos sus parametros con nombre, en el orden de la mesa.

## Criterios de aceptacion

- **CA-1**: Con cualquiera de las 10 cargada no aparece ningun «Parametro N».

## Preguntas abiertas

- Ninguna.

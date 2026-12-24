# Spec 041: Parametros de los efectos de dinamica y ecualizacion

- Issue: [#41](https://github.com/marragar/xair18-control/issues/41)
- Epica: [#6](https://github.com/marragar/xair18-control/issues/6)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [efectos](../../docs/knowledge/protocol/effects.md)
- Depende de: [037-parametros-efectos](../037-parametros-efectos/spec.md)

## Problema

Compresores, limitador, de-esser y ecualizadores de los efectos solo se ven como parametros sin nombre.

## Historias de usuario

- Como tecnico, quiero ajustar cualquier ecualizador o procesador de dinamica cargado en un efecto con nombres y unidades.

## Alcance

### Incluido

- GEQ y TruEQ (27 a 30), de-esser (31, 32), EQ de programa y de medios (33 a 36), wave designer (37), limitador (38) y los compresores fair, leisure y ultimo (41 a 47).
- Los GEQ y TruEQ se quedan con la vista generica: una banda por mando.

### Excluido

- El combinator (39, 40), que la issue #42 incluye.
- Una vista propia de ecualizador grafico: la maqueta no la dibuja.

## Requisitos funcionales

- **RF-1**: Cada uno ensena todos sus parametros con nombre, en el orden de la mesa.
- **RF-2**: En los dobles, cada parametro dice de que juego es (A/B o M/S).

## Criterios de aceptacion

- **CA-1**: Con cualquiera de los 19 cargado no aparece ningun «Parametro N».
- **CA-2**: Los 64 parametros de un GEQ doble se ven en movil sin desplazamiento horizontal.

## Preguntas abiertas

- Si 64 mandos en lista se manejan bien en directo o hace falta una vista de ecualizador grafico (habria que dibujarla antes en la maqueta).

# Spec 042: Parametros del resto de efectos

- Issue: [#42](https://github.com/marragar/xair18-control/issues/42)
- Epica: [#6](https://github.com/marragar/xair18-control/issues/6)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [efectos](../../docs/knowledge/protocol/effects.md)
- Depende de: [037-parametros-efectos](../037-parametros-efectos/spec.md)

## Problema

Combinados, combinator, color, amplificadores y pitch solo se ven como parametros sin nombre.

## Historias de usuario

- Como tecnico, quiero ajustar cualquier efecto cargado con nombres y unidades.

## Alcance

### Incluido

- Combinados (21 a 25), combinator (39, 40), enhancer, exciter, imager, Edison y sound maxer (48 a 54), amplis y tubos (55 a 58) y pitch (59, 60).
- Los combinados con delay (21, 24, 25) entran en «Tempo para el delay» (spec 082).
- Con esta spec quedan descritos los 61 algoritmos y una prueba lo exige.

### Excluido

- Controles especificos por algoritmo: se usa la vista generica.

## Requisitos funcionales

- **RF-1**: Cada uno ensena todos sus parametros con nombre, en el orden de la mesa.
- **RF-2**: Con un combinado con delay cargado, «Tempo para el delay» lo ofrece y escribe su primer parametro.

## Criterios de aceptacion

- **CA-1**: Con cualquiera de los 61 algoritmos cargado no aparece ningun «Parametro N».
- **CA-2**: Con «Delay / chorus» en FX 2, el tempo escribe `/fx/2/par/01`.

## Preguntas abiertas

- Ninguna.

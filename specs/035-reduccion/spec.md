# Spec 035: Reduccion de ganancia de gate y compresor

- Issue: [#35](https://github.com/marragar/xair18-control/issues/35)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/meters.md](../../docs/knowledge/protocol/meters.md)
- Depende de: [030-medidores-osc](../030-medidores-osc/spec.md), [023-gate](../023-gate/spec.md), [024-compresor](../024-compresor/spec.md)

## Problema

No se ve cuanto estan actuando gates y compresores.

## Historias de usuario

- Como tecnico, quiero ver de un vistazo que tiras se estan comprimiendo y
  cuanto baja la que estoy ajustando.

## Alcance

### Incluido

- En las tiras: dos barras finas a la derecha del fader, gate y compresor, que
  crecen hacia abajo. Entradas las dos; buses y principal, solo compresor.
- En las tarjetas de gate y compresor: lo que baja, dibujado desde arriba sobre
  el nivel de los ultimos segundos, y el valor en dB.

### Excluido

- Automixer (`/meters/7`) y compresores de efectos.

## Requisitos funcionales

- **RF-1**: Misma escala que los niveles: el alto entero son 60 dB.
- **RF-2**: Sin datos de la mesa no se pinta nada.
- **RF-3**: Aunque el gate o el compresor escuchen a otra tira, lo que baja es lo
  de esta.

## Requisitos no funcionales

- **RNF-1**: Los datos solo se piden mientras haya algo que los ensene.

## Criterios de aceptacion

- **CA-1**: Con 12 dB de compresion en el canal 7, su barra ocupa el 20 % y la
  tarjeta dice «Baja 12.0 dB».
- **CA-2**: Los retornos no tienen barras y los buses solo la del compresor.
- **CA-3**: El bloque de 39 valores se reparte en 16 gates, 16 compresores de
  canal, 6 de bus y el del principal.

## Preguntas abiertas

- Ninguna.

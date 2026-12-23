# Spec 024: Compresor de canal

- Issue: [#24](https://github.com/marragar/xair18-control/issues/24)
- Epica: [#4](https://github.com/marragar/xair18-control/issues/4)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/channel-processing.md](../../docs/knowledge/protocol/channel-processing.md)
- ADR relacionados: [0007](../../docs/adr/0007-parametros-genericos.md)
- Depende de: [023-gate](../023-gate/spec.md)

## Problema

El compresor solo se ajusta desde otras apps.

## Historias de usuario

- Como tecnico, quiero sujetar una voz viendo la curva y donde cae el nivel que
  llega.

## Alcance

### Incluido

- Bloque Comp de las 16 entradas: puesto o quitado, compresor o expansor,
  detector (pico o RMS), forma (lineal o logaritmica), umbral, ratio, knee,
  ganancia, ataque, hold, release, automatico, mezcla y lo que oye para decidir.
- Curva de compresion, con el nivel actual encima, y nivel de los ultimos
  segundos con el umbral.

### Excluido

- Compresores de buses y LR (#26). Cuanto esta bajando de verdad (#35).

## Requisitos funcionales

- **RF-1**: Umbral de -60 a 0 dB; ratio 1.1, 1.3, 1.5, 2, 2.5, 3, 4, 5, 7, 10, 20
  o 100; knee de 0 a 5; ganancia de 0 a 24 dB; ataque de 0 a 120 ms; hold de 0,02
  a 2000 ms; release de 5 a 4000 ms; mezcla de 0 a 100 %.
- **RF-2**: La curva cambia con umbral, ratio, knee, ganancia, mezcla y modo.
- **RF-3**: Con el automatico puesto, ataque, hold y release se ven atenuados.
- **RF-4**: Un punto en la curva marca el nivel que llega; si escucha otra tira,
  el de esa tira.

## Requisitos no funcionales

- **RNF-1**: La curva es orientativa: el fabricante no publica la forma exacta del
  knee. Lo que de verdad baja se vera en la #35.

## Criterios de aceptacion

- **CA-1**: Con umbral -20, ratio 4 y sin ganancia, una entrada a 0 dB sale a -15
  en la curva.
- **CA-2**: Elijo ratio 4 y la mesa recibe el indice 6.
- **CA-3**: En modo expansor, la curva baja por debajo del umbral.

## Preguntas abiertas

- Ninguna.

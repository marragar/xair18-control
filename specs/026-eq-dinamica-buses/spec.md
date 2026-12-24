# Spec 026: EQ de 6 bandas, grafico y compresor de buses y LR

- Issue: [#26](https://github.com/marragar/xair18-control/issues/26)
- Epica: [#4](https://github.com/marragar/xair18-control/issues/4)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/channel-processing.md](../../docs/knowledge/protocol/channel-processing.md)
- ADR relacionados: [0007](../../docs/adr/0007-parametros-genericos.md)
- Depende de: [024-compresor](../024-compresor/spec.md), [025-eq](../025-eq/spec.md)

## Problema

Los buses y el principal tienen su propio procesado y no se puede tocar desde la
app: para ajustar un monitor o la sala hace falta otra.

## Historias de usuario

- Como tecnico, quiero quitar un acople de un monitor con el EQ de su bus.
- Como tecnico, quiero ajustar la sala con el ecualizador grafico del principal.
- Como tecnico, quiero sujetar la mezcla con el compresor del principal.

## Alcance

### Incluido

- Buses 1 a 6 y principal: EQ de 6 bandas, ecualizador grafico de 31 bandas,
  eleccion de cual de los dos actua y compresor.
- Entran en deshacer, en las copias de la mesa y en «que ha cambiado».

### Excluido

- Presets en buses y principal.
- Espectro detras de la curva (#75).

## Requisitos funcionales

- **RF-1**: Las seis bandas son como las de un canal: tipo, frecuencia, ganancia
  y Q, con la curva y sus bolas.
- **RF-2**: Se elige entre «Paramétrico», «Gráfico» y «True EQ». La mesa usa solo
  uno: se ve el que actua.
- **RF-3**: El grafico tiene 31 bandas de 20 Hz a 20 kHz, de -15 a +15 dB en pasos
  de 0,5 dB. «True EQ» usa las mismas bandas.
- **RF-4**: Cada banda del grafico se arrastra en vertical desde donde esta: un
  toque no la mueve. Con el teclado, flechas; con Mayusculas, pasos mas grandes.
- **RF-5**: «Dejar plano» pone a 0 dB las bandas del ecualizador que se ve.
- **RF-6**: El compresor es el de los canales. El del principal no puede escuchar
  otra tira.
- **RF-7**: En modo concierto se mira pero no se cambia.

## Requisitos no funcionales

- **RNF-1**: En un movil el grafico se recorre deslizando en horizontal sin mover
  ninguna banda.

## Criterios de aceptacion

- **CA-1**: En el bus 1 veo seis bandas; en un canal, cuatro.
- **CA-2**: Elijo «Gráfico» en el principal, subo la banda de 1 kHz a +3 dB y la
  mesa recibe el valor en esa banda.
- **CA-3**: El bus tiene compresor con eleccion de escucha; el principal, sin ella.
- **CA-4**: Una copia de la mesa guarda y repone el grafico de un bus.

## Preguntas abiertas

- Ninguna. El grafico no esta en la maqueta: se ha disenado aqui como 31
  deslizadores verticales en el sitio del EQ.

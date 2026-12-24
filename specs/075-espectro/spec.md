# Spec 075: Espectro de la senal en el canal

- Issue: [#75](https://github.com/marragar/xair18-control/issues/75)
- Epica: [#4](https://github.com/marragar/xair18-control/issues/4)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/meters.md](../../docs/knowledge/protocol/meters.md)
- Depende de: [025-eq](../025-eq/spec.md), [030-medidores-osc](../030-medidores-osc/spec.md)

## Problema

Se ecualiza a ciegas: no se ve que frecuencias tiene la senal.

## Historias de usuario

- Como tecnico, quiero ver donde esta lo que sobra antes de mover el EQ.

## Alcance

### Incluido

- El espectro de la mesa detras de la curva del EQ de cualquier tira.
- En las vistas de Previo y Gate, con una linea en la frecuencia de su filtro.
- Quitarlo, desde el EQ o desde Ajustes.

### Excluido

- Elegir entre antes y despues del EQ, como plantea la maqueta: no se conoce la
  direccion en el X Air.
- Espectro detras del ecualizador grafico.

## Requisitos funcionales

- **RF-1**: Al ensenarlo, la app pide a la mesa que analice esa tira.
- **RF-2**: La mesa analiza una sola senal: se ve la de la ultima vista abierta.
- **RF-3**: Sin datos no se pinta nada.
- **RF-4**: El Gate ensena lo que escucha, que puede ser otra tira.

## Requisitos no funcionales

- **RNF-1**: Los datos solo se piden mientras se esten ensenando.
- **RNF-2**: Es orientativo: el reparto de las 100 bandas entre 20 Hz y 20 kHz y
  la escala vertical se suponen.

## Criterios de aceptacion

- **CA-1**: Abro el EQ del canal 2: la mesa recibe la orden de analizarlo y veo su
  espectro detras de la curva, con las bolas por encima.
- **CA-2**: Lo quito y la app deja de pedir los datos.

## Preguntas abiertas

- Con la mesa: la numeracion de las senales a partir de los retornos, y el reparto
  de las bandas.

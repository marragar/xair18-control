# Spec 023: Gate

- Issue: [#23](https://github.com/marragar/xair18-control/issues/23)
- Epica: [#4](https://github.com/marragar/xair18-control/issues/4)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/channel-processing.md](../../docs/knowledge/protocol/channel-processing.md)
- ADR relacionados: [0007](../../docs/adr/0007-parametros-genericos.md)
- Depende de: [022-low-cut](../022-low-cut/spec.md), [030-medidores](../030-medidores/spec.md)

## Problema

La puerta de ruido solo se ajusta desde otras apps.

## Historias de usuario

- Como tecnico, quiero cerrar los toms cuando no suenan viendo donde queda el
  umbral respecto a lo que llega.

## Alcance

### Incluido

- Bloque Gate de las 16 entradas: puesto o quitado, modo (gate, expansor 2:1,
  3:1, 4:1 y ducker), umbral, rango, ataque, hold y release.
- «Lo que oye el gate para decidir»: canal o bus que escucha y su filtro.
- Nivel de los ultimos segundos con el umbral dibujado encima.

### Excluido

- Cuanto esta bajando en cada momento (#35).

## Requisitos funcionales

- **RF-1**: Umbral de -80 a 0 dB, rango de 3 a 60 dB, ataque de 0 a 120 ms, hold
  de 0,02 a 2000 ms y release de 5 a 4000 ms.
- **RF-2**: La grafica ensena 5 s de nivel de la tira y una linea en el umbral,
  que se mueve al cambiarlo.
- **RF-3**: Si el gate escucha otro canal o bus, la grafica ensena ese.
- **RF-4**: El rango no se usa con los expansores: se ve atenuado.
- **RF-5**: El filtro tiene tipo y frecuencia, y se puede quitar.

## Criterios de aceptacion

- **CA-1**: Dado un canal, elijo Ducker, pongo el umbral a -35 y la mesa recibe
  ambas cosas.
- **CA-2**: Dado un canal con senal, veo su nivel moverse y la linea en su sitio.

## Preguntas abiertas

- El orden de los modos en la mesa: dos fuentes no coinciden (ver el concepto).
- Si el nivel que da `/meters/1` es de antes o de despues del gate.

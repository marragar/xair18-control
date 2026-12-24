# Spec 083: Vigilante

- Issue: [#83](https://github.com/marragar/xair18-control/issues/83)
- Epica: [#11](https://github.com/marragar/xair18-control/issues/11)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [medidores](../../docs/knowledge/protocol/meters.md)
- Depende de: [015-previo](../015-previo/spec.md), [030-medidores](../030-medidores/spec.md)

## Problema

Con muchos canales es facil no ver que uno satura, no da senal o esta en mute
por olvido.

## Historias de usuario

- Como tecnico, quiero una lista de lo que va mal y arreglarlo de un toque.

## Alcance

### Incluido

- «Herramientas», apartado «Vigilante», con las 16 entradas.
- Tres avisos, cada uno con su arreglo: roza el maximo («Bajar»), casi no da
  senal («Ver canal») y suena pero esta en mute («Abrir»).

### Excluido

- Avisar con la pantalla cerrada, por el sistema o vibrando: la maqueta lo pone
  en Ajustes (ver [102](../102-avisos-automaticos/spec.md)).
- Buses, retornos y principal.

## Requisitos funcionales

- **RF-1**: Se mira el pico de los ultimos 10 s.
- **RF-2**: Roza el maximo desde -3 dB. «Bajar» quita 3 dB de ganancia; sin
  ganancia (USB o sin previo) solo se ofrece ir al canal.
- **RF-3**: Casi no da senal: abierto, con el fader por encima de -40 dB, y sin
  pasar de -50 dB en 10 s enteros.
- **RF-4**: Suena en mute: cerrado y por encima de -40 dB.
- **RF-5**: Tras un arreglo se vuelve a escuchar ese canal.
- **RF-6**: En modo concierto no se cambian ganancias; abrir un canal, si.
- **RF-7**: Sin medidas no se avisa de nada.

## Criterios de aceptacion

- **CA-1**: Un canal que satura sale en la lista y «Bajar» le quita 3 dB.
- **CA-2**: A 390 px no hay desplazamiento horizontal.

## Preguntas abiertas

- Los umbrales son una primera idea, sin probar en un ensayo.

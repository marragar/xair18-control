# Spec 086: Copias automaticas y registro de cambios

- Issue: [#86](https://github.com/marragar/xair18-control/issues/86)
- Epica: [#7](https://github.com/marragar/xair18-control/issues/7)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [046-escenas-archivo](../046-escenas-archivo/spec.md), [076-servidor](../076-servidor/spec.md)

## Problema

Si la mesa se apaga o alguien toca algo, no hay forma de volver atras ni de saber que
paso.

## Historias de usuario

- Como tecnico, quiero volver a como estaba la mesa hace un rato.
- Como tecnico, quiero saber quien ha movido algo.

## Alcance

### Incluido

- En «Herramientas», «Copias y registro». Las copias en este dispositivo (spec 046) se
  mudan aqui desde «Escenas».
- Copias automaticas cada 1, 5 o 15 minutos, o nunca.
- «Quien ha tocado que»: hora, que y quien.

### Excluido

- Guardar el registro al cerrar la app.
- Los valores antes y despues de cada cambio.

## Requisitos funcionales

- **RF-1**: Con la app conectada se guarda una copia al poco de conectar y despues cada
  intervalo (5 minutos de fabrica) en `xair-control/automaticas/`.
- **RF-2**: Si la mesa esta igual que en la ultima automatica, no se guarda otra. Se
  conservan las 48 ultimas; las hechas a mano no se tocan.
- **RF-3**: Una copia automatica no bloquea la pantalla, y se descarta si mientras se
  leia se ha cargado una escena o puesto una copia.
- **RF-4**: Se recuperan como las demas, con la misma confirmacion.
- **RF-5**: El registro apunta los cambios de esta app («Tu»), de los moviles («Movil de
  ...», por su escucha) y del resto («Otra app»: la mesa no dice quien).
- **RF-6**: Mover un mismo control seguido es una sola linea.
- **RF-7**: Cargar una escena o una copia es una linea, no cientos.
- **RF-8**: Se ven los 500 ultimos; el solo, que es de escucha, no se apunta.

## Criterios de aceptacion

- **CA-1**: El movil del bus «Bateria» sube un envio: sale «Bombo: envio a Bateria» y
  «Movil de Bateria».
- **CA-2**: Otra app silencia el canal 3: sale como «Otra app».
- **CA-3**: Pasan diez minutos sin tocar nada: no se acumulan copias iguales.
- **CA-4**: Una copia automatica se puede poner en la mesa.

## Preguntas abiertas

- Sin medir con la mesa: si leerla entera cada pocos minutos molesta, y que manda a los
  demas cuando otra app carga una escena (el registro los junta en una ventana de 3 s).

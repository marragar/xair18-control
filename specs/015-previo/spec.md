# Spec 015: Ganancia de preamp y 48 V

- Issue: [#15](https://github.com/marragar/xair18-control/issues/15)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [012-nombre-color](../012-nombre-color/spec.md)

## Problema

No se puede ajustar la ganancia ni alimentar un microfono de condensador desde la app.

## Historias de usuario

- Como tecnico, quiero ajustar la ganancia de cada entrada.
- Como tecnico, quiero dar 48 V a un micro sin hacerlo por accidente.

## Alcance

### Incluido

- Bloque «Previo» en la vista de canal de las entradas: ganancia -12..+60 dB y 48 V.
- Aviso «48V» en la cabecera de la tira.

### Excluido

- Cambiar la fuente de cada canal o el routing (#59).
- Ganancia de USB (`rtntrim`).
- Seguir en vivo un cambio de routing hecho fuera (se ve al reconectar).

## Requisitos funcionales

- **RF-1**: La ganancia se cambia con botones de ±1 y ±6 dB o escribiendo el valor, en pasos de 0,5 dB.
- **RF-2**: Dar 48 V pide confirmacion; quitarlos, no.
- **RF-3**: Solo se toca el previo si el canal usa su entrada por defecto (`insrc` = canal - 1); si no, se muestra un aviso y no hay controles.
- **RF-4**: La comprobacion de la fuente se repite antes de cada cambio.

## Criterios de aceptacion

- **CA-1**: Al pulsar +6 dB sube la ganancia del canal en la mesa.
- **CA-2**: Los 48 V se activan solo tras confirmar.
- **CA-3**: Un cambio de ganancia o 48 V hecho fuera se ve sin reconectar.
- **CA-4**: En un canal alimentado por otra entrada no aparecen controles.

## Preguntas abiertas

- Ninguna.

# Spec 177: El modo concierto bloquea Auto EQ de sala

- Issue: [#177](https://github.com/marragar/xair18-control/issues/177)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: implementada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-26
- Depende de: [065-auto-eq](../065-auto-eq/spec.md), [073-modo-concierto](../073-modo-concierto/spec.md)

## Problema

En modo concierto se puede medir la sala: se apaga el ecualizador del principal,
suena ruido rosa por la PA y la correccion se puede aplicar.

## Alcance

### Incluido

- Bloqueo de la medicion y de "Aplicar al principal", con aviso en la tarjeta.

### Excluido

- El resto de herramientas: ya se bloquean o son de directo.

## Requisitos funcionales

- **RF-1**: En concierto no se puede empezar una medicion ni aplicar la propuesta.
- **RF-2**: Activar el modo a media medicion la cancela: para el ruido y deja el
  ecualizador del principal como estaba.

## Criterios de aceptacion

- **CA-1**: En concierto, "Empezar medición" y "Aplicar al principal" estan
  desactivados y no se manda nada a la mesa.
- **CA-2**: Midiendo, al activar el modo sale "Medición cancelada." y el
  ecualizador del principal se repone.

## Preguntas abiertas

- Ninguna.

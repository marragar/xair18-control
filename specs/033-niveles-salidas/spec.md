# Spec 033: Pantalla de niveles: mixes y salidas

- Issue: [#33](https://github.com/marragar/xair18-control/issues/33)
- Epica: [#5](https://github.com/marragar/xair18-control/issues/5)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/meters.md](../../docs/knowledge/protocol/meters.md)
- Depende de: [031-niveles-entradas](../031-niveles-entradas/spec.md)

## Problema

No se ven los niveles de buses, LR y salidas.

## Historias de usuario

- Como tecnico, quiero saber si lo que no suena es porque no sale de la mesa o
  porque falla lo que hay detras.

## Alcance

### Incluido

- En Niveles, los grupos «Buses» (6), «Envíos a efectos» (4), «Principal» (LR y
  monitor), «Salidas» (6 aux, LR y auriculares), «P16» (16) y «USB, al
  ordenador» (18).

### Excluido

- Efectos (#32). Pico y saturacion (#34).

## Requisitos funcionales

- **RF-1**: Los buses, los envios a efectos, LR y monitor salen del bloque de
  tiras (buses y envios, antes de su fader); las salidas, de `/meters/5`: lo que
  sale por cada conector.
- **RF-2**: Los buses llevan el nombre que tengan en la mesa.
- **RF-3**: El grupo «USB» de la spec 031 pasa a llamarse «USB, del ordenador»
  para distinguirlo del de salida.

## Criterios de aceptacion

- **CA-1**: En Niveles veo los seis grupos nuevos, y a 390 px solo se desplaza en
  vertical.

## Preguntas abiertas

- Ninguna.

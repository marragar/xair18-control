# Spec 017: Fader y mute del master LR

- Issue: [#17](https://github.com/marragar/xair18-control/issues/17)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [012-nombre-color](../012-nombre-color/spec.md)

## Problema

No hay control del master.

## Historias de usuario

- Como tecnico, quiero tener el master siempre a mano.

## Alcance

### Incluido

- Tira «Principal» con nombre, color, fader y mute.
- Fija a la derecha en todas las secciones a 700 px o mas; en movil, en «Mezcla».

### Excluido

- Paneo del LR (esta en la maqueta): la issue pide fader y mute, y mover el balance del master en directo es arriesgado.

## Requisitos funcionales

- **RF-1**: La tira «Principal» se comporta como las demas en fader, mute, nombre y color.
- **RF-2**: Si la mesa no responde por el LR, la app conecta igual y no muestra la tira.
- **RF-3**: Si no responde alguna entrada, la conexion falla como hasta ahora.

## Criterios de aceptacion

- **CA-1**: Al mover el fader Principal cambia el master de la mesa.
- **CA-2**: Al pulsar su «Mute» se silencia la salida principal.
- **CA-3**: Los cambios hechos fuera se ven sin reconectar.

## Preguntas abiertas

- Ninguna.

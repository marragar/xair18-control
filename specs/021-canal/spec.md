# Spec 021: Vista de detalle de canal

- Issue: [#21](https://github.com/marragar/xair18-control/issues/21)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [012-nombre-color](../012-nombre-color/spec.md)

## Problema

No hay una pantalla para ver todo el procesado de un canal.

## Historias de usuario

- Como tecnico, quiero tocar una tira y ver todo lo suyo en una pantalla, para no buscarlo por la app.

## Alcance

### Incluido

- Se abre al pulsar el nombre de la tira.
- Cabecera: canal anterior y siguiente, selector, nombre, color y pestanas de bloques.
- Vista general con la tira del canal y una tarjeta por bloque (ancho); un bloque cada vez (estrecho).

### Excluido

- El contenido de Gate, EQ, compresor y envios (#22 a #28): quedan como «Todavia no disponible».
- Simbolo del canal (#103), presets (#74) y «Ampliar» desde cada tarjeta: las pestanas hacen ese papel.

## Requisitos funcionales

- **RF-1**: Cada tipo de tira ensena solo sus bloques: entradas (Previo, Gate, EQ, Comp, Envios), aux y retornos FX (EQ, Envios), buses y LR (EQ, Comp).
- **RF-2**: En ancho hay ademas «General», con todas las tarjetas; la tira del canal queda a la izquierda con su fader, paneo, solo y mute.
- **RF-3**: En estrecho no hay «General» ni tira: se abre en el primer bloque.
- **RF-4**: Al cambiar de canal se mantiene el bloque abierto si la tira lo tiene.
- **RF-5**: El color se elige con el boton «Color», que despliega los 16 de la mesa.

## Criterios de aceptacion

- **CA-1**: Al pulsar el nombre de una tira se abre su detalle.
- **CA-2**: Con anterior y siguiente se recorre la mesa sin volver a Mezcla.
- **CA-3**: A 390 px no hay desplazamiento horizontal.

## Preguntas abiertas

- Ninguna.

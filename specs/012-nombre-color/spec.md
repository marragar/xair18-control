# Spec 012: Nombre y color de canal

- Issue: [#12](https://github.com/marragar/xair18-control/issues/12)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [067-estructura-visual](../067-estructura-visual/spec.md)

## Problema

Las tiras solo llevan el numero: no se reconoce cada canal.

## Historias de usuario

- Como tecnico, quiero ver el nombre y el color que cada canal tiene en la mesa.
- Como tecnico, quiero cambiarlos sin abrir otra app.

## Alcance

### Incluido

- Nombre (12 caracteres) y color (los 16 de la mesa) en la cabecera de cada tira.
- Editarlos en la cabecera de la seccion Canal.
- Reflejar los cambios hechos desde otros dispositivos.

### Excluido

- El simbolo por canal de la maqueta: la mesa no lo guarda; si se quiere, issue aparte.

## Requisitos funcionales

- **RF-1**: La cabecera de la tira muestra numero, nombre y color; pulsarla abre Canal en esa tira.
- **RF-2**: Los colores 0 a 7 son fondo; 8 a 15 son los mismos tonos invertidos (texto y filo).
- **RF-3**: En Canal se elige la tira y se editan nombre (maximo 12) y color (16 muestras).
- **RF-4**: Si la mesa no acepta un cambio, la pantalla vuelve al valor anterior y muestra el error.
- **RF-5**: Una consulta sin respuesta se repite hasta tres veces antes de fallar.

## Criterios de aceptacion

- **CA-1**: Dada una mesa con nombres y colores, al conectar los veo en las tiras.
- **CA-2**: Al elegir un color en Canal, la tira y la mesa cambian.
- **CA-3**: Un cambio de nombre hecho fuera se ve sin reconectar.

## Preguntas abiertas

- El orden de los colores de la mesa esta sin confirmar.

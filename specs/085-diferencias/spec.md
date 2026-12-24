# Spec 085: Que ha cambiado desde la escena

- Issue: [#85](https://github.com/marragar/xair18-control/issues/85)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/snapshots.md](../../docs/knowledge/protocol/snapshots.md)
- Depende de: [043-snapshots](../043-snapshots/spec.md), [046-escenas-archivo](../046-escenas-archivo/spec.md)

## Problema

Tras varios retoques no se sabe en que se diferencia la mesa de la escena cargada.

## Con que se compara

El protocolo publicado no tiene ninguna direccion para leer lo que guarda una escena sin
cargarla. Se compara con el estado de la mesa justo despues de cargarla o guardarla.

## Alcance

### Incluido

- En «Herramientas», la lista de diferencias por tira, con lo de la escena y lo de ahora.
- Devolver una tira, o todas, a como estaban.
- Marcar el estado de ahora como referencia, por si la escena se cargo antes de conectar.

### Excluido

- Lo que no entra en las copias (spec 046): efectos, routing, enlaces y el procesado de
  buses y master.
- Recordar la referencia al cerrar la app o cambiar de mesa.

## Requisitos funcionales

- **RF-1**: Al cargar o guardar una escena, tambien desde otro dispositivo, la app lee la
  mesa entera sin molestar y la recuerda. Un movil bloqueado para un musico no lo hace.
- **RF-2**: Se leen antes faders, mutes y lo demas de cada tira, que es lo que se toca
  enseguida, y despues envios y procesado. Lo que se cambie antes de leerlo cuenta como
  de la escena: la pantalla avisa mientras se esta leyendo.
- **RF-3**: Si no hay referencia se dice por que y se ofrece marcar la de ahora.
- **RF-4**: «Comparar» lee la mesa y lista solo lo distinto, agrupado por tira.
- **RF-5**: «Devolver» escribe solo lo distinto de esa tira, con las precauciones de la
  spec 046 (de lo que baja a lo que sube, releer y repetir). Se pregunta antes si enciende
  los 48 V o si son todas las tiras.
- **RF-6**: Lo devuelto sale de la lista. Si algo no llega, se dice y la tira se queda.

## Criterios de aceptacion

- **CA-1**: Cargo «Grupo», bajo el canal 1 y cambio el umbral de su compresor: salen esas
  dos cosas con los dos valores. Devuelvo el canal 1 y la lista queda vacia.
- **CA-2**: Si cargo otra escena mientras se lee la anterior, vale la ultima.

## Preguntas abiertas

- Si leer unos 1300 valores tras cada carga molesta a la mesa o a otros dispositivos.

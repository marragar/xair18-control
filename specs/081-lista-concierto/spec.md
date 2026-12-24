# Spec 081: Lista del concierto

- Issue: [#81](https://github.com/marragar/xair18-control/issues/81)
- Epica: [#7](https://github.com/marragar/xair18-control/issues/7)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [043-snapshots](../043-snapshots/spec.md)

## Problema

Entre canciones hay que buscar y cargar la escena correcta.

## Historias de usuario

- Como tecnico, quiero pasar a la siguiente cancion con un boton.
- Como tecnico, quiero preparar la lista antes del concierto y cambiarla sobre la marcha.

## Alcance

### Incluido

- En «Herramientas», la lista de canciones, cada una con su escena de la mesa, «Ahora
  viene» y «Siguiente cancion».
- Crear, renombrar, ordenar y borrar canciones (la maqueta no lo dibuja).
- «Herramientas» pasa a tener el menu de la maqueta: una herramienta a la vez.

### Excluido

- Varias listas, compartirlas o guardarlas fuera del dispositivo.

## Requisitos funcionales

- **RF-1**: La lista y la cancion en la que se va se guardan en el dispositivo.
- **RF-2**: «Siguiente cancion» y pulsar una cancion cargan su escena. Si ya es la que
  esta puesta, solo se avanza: no se pisa lo retocado.
- **RF-3**: Se pregunta antes de cargar si esta puesto «Preguntar antes de cargar una
  escena» (spec 043); la confirmacion sale donde estaba el boton.
- **RF-4**: Si la escena no se puede cargar, la lista no avanza.
- **RF-5**: Tambien carga en modo concierto: es para lo que sirve. La pantalla
  «Escenas» sigue bloqueada en ese modo (spec 073).
- **RF-6**: Una cancion cuya escena esta vacia se marca y no se carga.
- **RF-7**: Al final de la lista no se vuelve a la primera sola.

## Criterios de aceptacion

- **CA-1**: Con «Entrada» (escena 1) puesta, «Siguiente cancion» carga la de la segunda
  y la marca.
- **CA-2**: Dos canciones seguidas con la misma escena: avanza sin recargar.
- **CA-3**: Cierro la app y vuelvo: la lista y la posicion siguen.

## Preguntas abiertas

- Ninguna.

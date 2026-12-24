# Spec 044: Renombrar y borrar escenas

- Issue: [#44](https://github.com/marragar/xair18-control/issues/44)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/snapshots.md](../../docs/knowledge/protocol/snapshots.md)
- Depende de: [043-snapshots](../043-snapshots/spec.md)

## Problema

Gestionar la lista de escenas exige otra app.

## Alcance

### Incluido

- Renombrar y borrar desde el detalle de la escena.

### Excluido

- Mover o copiar escenas entre huecos. Deshacer un borrado: la mesa no lo permite.

## Requisitos funcionales

- **RF-1**: Con un nombre distinto escrito aparece «Renombrar», que no toca lo que
  guarda la escena. Un hueco vacio no se puede renombrar: pareceria una escena.
- **RF-2**: Borrar pide siempre confirmacion.
- **RF-3**: Tras cada cosa se lee el nombre del hueco y, si no ha cambiado, se avisa.

## Criterios de aceptacion

- **CA-1**: Renombro «Grupo» a «Bis»: cambia en la lista y en la barra, y al cargarla
  sigue siendo la misma escena.
- **CA-2**: Borro la 3: pregunta y el hueco queda vacio.

## Preguntas abiertas

- Ninguna.

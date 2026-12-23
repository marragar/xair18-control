# Spec 073: Modo concierto

- Issue: [#73](https://github.com/marragar/xair18-control/issues/73)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [069-pantalla-mezcla](../069-pantalla-mezcla/spec.md)

## Problema

Durante el concierto es facil cambiar sin querer el routing, la ganancia o la EQ.

## Historias de usuario

- Como tecnico quiero un modo en el que solo pueda tocar lo del directo, para no estropear nada sin querer.

## Alcance

### Incluido

- Boton "Modo concierto" en la barra superior; en el movil, en "Mezcla" y en cualquier pantalla mientras este puesto.
- Salir pide confirmacion.
- Bloqueo de paneo, ganancia, 48 V, nombre, color y punto de envio.
- Aviso en "Canal".
- El modo se recuerda al cerrar la app.

### Excluido

- Bloquear cambios hechos desde otras apps o desde la mesa.
- Pantallas que aun no existen (routing, procesado): al hacerlas deben mirar `settings.values.concert`.

## Requisitos funcionales

- **RF-1**: En concierto se pueden mover faders, mutes, solos y niveles de envio.
- **RF-2**: En concierto no se puede cambiar paneo, ganancia, 48 V, nombre, color ni punto de envio.
- **RF-3**: Los controles bloqueados se ven desactivados.
- **RF-4**: Salir del modo pide confirmacion.
- **RF-5**: Los cambios que llegan de la mesa se siguen viendo.

## Criterios de aceptacion

- **CA-1**: En concierto, arrastrar un paneo no manda nada a la mesa.
- **CA-2**: En concierto, los faders y los mutes siguen mandando.
- **CA-3**: Al reiniciar la app sigue en concierto.

## Preguntas abiertas

- Ninguna.

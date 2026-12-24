# Spec 160: Recordar a los musicos y sus permisos

- Issue: [#160](https://github.com/marragar/xair18-control/issues/160)
- Epica: [#8](https://github.com/marragar/xair18-control/issues/8)
- Estado: implementada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- ADR relacionados: [ADR 0010](../../docs/adr/0010-moviles-sin-cifrar.md)
- Depende de: [077-musicos](../077-musicos/spec.md)

## Problema

Al cerrar la app se pierde quien podia entrar: en la siguiente sesion todos los
musicos tienen que volver a escanear el QR y hay que rehacer sus permisos.

## Historias de usuario

- Como musico quiero que mi movil vuelva a mi escucha sin hacer nada.
- Como tecnico quiero encontrar los permisos como los deje.
- Como tecnico quiero olvidar a todos de una vez cuando cambia el grupo.

## Alcance

### Incluido

- Recordar moviles, permisos, pausas y codigos de invitacion.
- "Olvidar a todos" en "Musicos".

### Excluido

- Encender el servidor solo al abrir la app.
- Caducidad por tiempo y poner nombre a los moviles.
- Que el movil encuentre la app si el equipo cambia de IP o de puerto.

## Requisitos funcionales

- **RF-1**: Al volver a abrir la app, un movil conocido entra con su codigo y
  conserva escucha, volumen general, tope y pausa.
- **RF-2**: Los codigos QR no cambian al reiniciar.
- **RF-3**: Lo quitado sigue quitado.
- **RF-4**: "Olvidar a todos", con confirmacion, quita el acceso a todos y
  cambia todas las invitaciones.
- **RF-5**: Si un cambio de permisos no se puede guardar, vale igualmente y la
  app lo dice.

## Requisitos no funcionales

- **RNF-1**: De cada movil solo se guarda el resumen SHA-256 de su codigo.
- **RNF-2**: Un archivo estropeado no deja entrar a nadie.
- **RNF-3**: En Linux y macOS el archivo solo lo lee su usuario.

## Criterios de aceptacion

- **CA-1**: Con un movil abierto, se cierra la app, se abre y se sirve: el movil
  vuelve solo, con el mismo tope.
- **CA-2**: Tras "Olvidar a todos", ni el movil ni el QR anterior entran.

## Preguntas abiertas

- Ninguna.

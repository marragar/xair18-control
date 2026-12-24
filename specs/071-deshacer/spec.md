# Spec 071: Deshacer cambios

- Issue: [#71](https://github.com/marragar/xair18-control/issues/71)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [069-pantalla-mezcla](../069-pantalla-mezcla/spec.md)

## Problema

Un toque por error en directo no tiene vuelta atras.

## Historias de usuario

- Como tecnico, si muevo un fader sin querer, quiero dejarlo como estaba con un
  toque.

## Alcance

### Incluido

- Boton «Deshacer» en la barra superior de todas las secciones, y atajo Ctrl + Z.
- Faders, envios y su punto, paneo, mute, ganancia, 48 V, nombre, color y todo el
  procesado de canal.

### Excluido

- Solos: no cambian lo que oye el publico y se quitan con su boton.
- Rehacer. Cambios hechos desde otros dispositivos.

## Requisitos funcionales

- **RF-1**: Se recuerdan los ultimos 50 cambios de esta sesion con la mesa. Al
  desconectar se olvidan: entretanto puede haber cambiado todo.
- **RF-2**: Un arrastre es un solo cambio, y tambien varias flechas seguidas, el
  arrastre de una banda del EQ (frecuencia y ganancia) y «Dejar plano».
- **RF-3**: Al pasar por el boton dice que va a deshacer, y al hacerlo se avisa
  unos segundos: puede ser algo que no esta en pantalla.
- **RF-4**: Si otro dispositivo ha movido despues el mismo control, **no se
  toca**: se avisa y se pasa al cambio anterior. Deshacer nunca pisa el trabajo de
  otra persona.
- **RF-5**: Lo que la mesa no acepto no cuenta como cambio.

## Criterios de aceptacion

- **CA-1**: Arrastro un fader de 0 a -10 y deshago: vuelve a 0 de una vez.
- **CA-2**: Mute, y despues nombre: deshacer dos veces quita primero el nombre.
- **CA-3**: Muevo un fader, otro movil lo mueve despues y deshago: se queda donde lo
  dejo el otro, con un aviso.
- **CA-4**: «Dejar plano» se deshace de una vez.

## Preguntas abiertas

- Ninguna.

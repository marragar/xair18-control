# Spec 072: Atajos de teclado

- Issue: [#72](https://github.com/marragar/xair18-control/issues/72)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [070-ajustes](../070-ajustes/spec.md)

## Problema

En el ordenador, ir con el raton a cada control es lento durante un concierto.

## Historias de usuario

- Como tecnico, quiero pasar de canal y mutearlo sin soltar el teclado.
- Como tecnico, quiero cambiar las teclas a las que ya tengo costumbre.

## Alcance

### Incluido

- Atajos para: seccion (Mezcla, Canal, Escuchas, Niveles, Ajustes), canal
  anterior y siguiente, subir y bajar el fader, mute, solo, quitar solos y
  siguiente capa.
- Pestana «Atajos de teclado» en Ajustes: cambiar, quitar, volver a los de
  fabrica y apagarlos todos.

### Excluido

- Moviles y tabletas con Android o iOS. Atajos con la app en segundo plano.
- Deshacer: lo anade la #71.

## Requisitos funcionales

- **RF-1**: Las teclas de tira actuan sobre la elegida. En Mezcla se marca con un
  borde al usar el teclado; en Canal es la que se ve. En las demas secciones no
  hacen nada.
- **RF-2**: En Mezcla, si la tira elegida no esta marcada a la vista, la primera
  pulsacion de mute, solo o fader solo la marca: nunca se cambia una tira sin ver
  cual es.
- **RF-3**: Las teclas de fader mueven lo que mueve el fader en pantalla: si los
  faders son envios a un bus, el envio. El paso es el de las flechas en el fader.
- **RF-4**: Escribiendo en un campo, o con un control que usa esa misma tecla, el
  atajo no actua.
- **RF-5**: Dejar pulsada la tecla solo repite canal y fader.
- **RF-6**: Una tecla hace una sola cosa: al darsela a otra accion, la primera se
  queda sin tecla y se avisa.
- **RF-7**: No se pueden asignar Intro, Espacio, Tabulador ni Escape: ya sirven
  para moverse por la pantalla.

## Criterios de aceptacion

- **CA-1**: En Mezcla, M la primera vez marca el canal; la segunda lo mutea.
- **CA-2**: Con un campo de texto activo, M escribe una m.
- **CA-3**: Cambio Mute a la K: K mutea y M ya no. Sigue asi al reabrir la app.
- **CA-4**: Con los faders en el bus 2, la flecha arriba sube el envio al bus 2.

## Preguntas abiertas

- Ninguna.

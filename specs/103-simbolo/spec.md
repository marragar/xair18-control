# Spec 103: Simbolo de canal

- Issue: [#103](https://github.com/marragar/xair18-control/issues/103)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [012-nombre-color](../012-nombre-color/spec.md)

## Problema

Con muchas tiras, leer el nombre de cada una es lento; un dibujo del instrumento
se reconoce de un vistazo.

## Historias de usuario

- Como tecnico, quiero ver un bombo en el canal «Bombo» sin configurar nada.
- Como tecnico, quiero elegir otro dibujo si el que sale no es el que toca.

## Alcance

### Incluido

- Simbolo en la cabecera de cada tira y en Canal, y panel para elegirlo.
- Reconocer el instrumento por el nombre, en espanol y en ingles.

### Excluido

- Simbolos propios (imagenes). Mandar a otros dispositivos lo elegido a mano.

## Requisitos funcionales

- **RF-1**: Por defecto el simbolo sale del nombre de la tira. Como el nombre esta en
  la mesa, **asi se comparte**: todos los dispositivos ven el mismo sin hacer nada.
- **RF-2**: Lo elegido a mano manda sobre el nombre, y se guarda en este
  dispositivo, por mesa y tira.
- **RF-3**: Se puede elegir «Segun el nombre» (vuelve a lo automatico) y «Ninguno».
- **RF-4**: Un nombre que no se reconoce no lleva simbolo.

## Criterios de aceptacion

- **CA-1**: «Bombo» o «Kick» llevan un bombo, «Voz Ana» un microfono y «Pepe» nada.
- **CA-2**: Elijo una trompeta para el canal 3: sigue ahi al reabrir la app.
- **CA-3**: Si cambio el nombre de un canal en automatico, cambia el simbolo.

## Preguntas abiertas

- Ninguna.

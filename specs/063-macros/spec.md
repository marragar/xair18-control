# Spec 063: Macros

- Issue: [#63](https://github.com/marragar/xair18-control/issues/63)
- Epica: [#11](https://github.com/marragar/xair18-control/issues/11)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)

## Problema

Algunas acciones repetitivas requieren tocar varios controles.

## Historias de usuario

- Como tecnico, quiero silenciar voces y efectos entre canciones con un toque.
- Como tecnico, quiero que algo pase solo cuando un fader o un mute cambia.

## Alcance

### Incluido

- «Herramientas», apartado «Macros»: pulsar, crear, editar y borrar.
- Pasos: silenciar o abrir, poner un fader o un envio a un valor en dB, subirlo
  o bajarlo unos dB.
- Disparador opcional (no esta en la maqueta): cuando un fader sube o baja de un
  umbral, o cuando una tira se silencia o se abre.
- «Deshacer» revierte la macro entera.
- Se guardan en este equipo.

### Excluido

- Pasos de panorama, procesado, efectos o escenas.
- Disparar por el nivel de la senal (medidores).
- Macros de ejemplo: dependen de como esten puestos los canales.

## Reglas

- Los pasos no arrastran a los grupos (spec 061): mueven justo lo que dicen. Las
  escuchas enlazadas si les siguen.
- Subir o bajar no abre lo que esta cerrado.
- El disparador salta al cruzar la condicion, no porque ya se cumpla, y como
  mucho una vez cada dos segundos.
- Si un paso falla, no se sigue, se avisa y lo hecho se puede deshacer.
- En modo concierto se pueden usar: solo mueven faders, mutes y envios.

## Criterios de aceptacion

- Una macro de tres pasos se ejecuta en orden y un «Deshacer» la revierte.
- Una macro con disparador salta una vez al cruzar el umbral.

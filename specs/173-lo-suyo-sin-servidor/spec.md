# Spec 173: marcar «Lo suyo» sin servir las escuchas

- Issue: [#173](https://github.com/marragar/xair18-control/issues/173)
- Estado: implementada
- Autor: Claude Code
- Fecha: 2026-12-25
- Specs relacionadas: [077](../077-musicos/spec.md), [100](../100-mas-de-mi/spec.md)

## Problema

Las escuchas son cosa del técnico, haya móviles o no (monitores de músicos,
envíos a un sub...). Los canales de cada músico («Lo suyo») solo se podían
marcar con «Servir las escuchas» encendido, así que «Más de mí» en un
dispositivo bloqueado obligaba a arrancar el servidor.

## Alcance

### Incluido

- Elegir una escucha y marcar sus canales con el servidor apagado.

### Excluido

- Invitación (QR), móviles conectados y sus permisos: solo tienen sentido con
  el servidor encendido y siguen igual.

## Requisitos funcionales

- **RF-1**: la pantalla Músicos muestra la lista de escuchas y «Lo suyo» con el
  servidor encendido o apagado.

## Criterios de aceptación

- **CA-1**: dado el servidor apagado, cuando se marca un canal en «Lo suyo» y se
  bloquea el dispositivo en esa escucha, entonces «Más de mí» sube ese canal.

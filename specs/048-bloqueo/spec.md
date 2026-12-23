# Spec 048: Modo bloqueado en un bus

- Issue: [#48](https://github.com/marragar/xair18-control/issues/48)
- Epica: [#8](https://github.com/marragar/xair18-control/issues/8)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [047-escucha-bus](../047-escucha-bus/spec.md)

## Problema

Un musico no deberia poder tocar la mezcla del publico por accidente.

## Historias de usuario

- Como tecnico, quiero dejar un dispositivo a un musico sabiendo que solo puede tocar su escucha.

## Alcance

### Incluido

- «Bloquear en esta» desde Escuchas.
- Pantalla bloqueada: la escucha elegida, sin navegacion ni master.
- Salir pide confirmacion.
- El bloqueo se guarda en el dispositivo.

### Excluido

- «Mas de mi / Menos de mi» (#100), «Avisar al tecnico» (#101) y la vista «Sencilla» de la maqueta, que depende de la primera.
- Contrasena para salir: la maqueta no la pide.
- Impedirlo desde otra aplicacion: en la via directa a la mesa el bloqueo solo existe en esta app (la via protegida es la del ordenador, #76).

## Requisitos funcionales

- **RF-1**: Bloqueado, solo se pueden tocar los envios al bus, su volumen y su mute.
- **RF-2**: No hay barra de secciones, ni master, ni pantalla de conexion, ni «Quitar solos».
- **RF-3**: Cerrar y volver a abrir la app no quita el bloqueo.
- **RF-4**: Salir pide confirmacion y deja en Escuchas, en el mismo bus.

## Criterios de aceptacion

- **CA-1**: Bloqueado no hay forma de llegar a la mezcla principal sin confirmar la salida.
- **CA-2**: Al reabrir y conectar se vuelve directamente a la escucha bloqueada.

## Preguntas abiertas

- Ninguna.

# Spec 018: Tiras de aux in y retornos de efectos

- Issue: [#18](https://github.com/marragar/xair18-control/issues/18)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [016-buses](../016-buses/spec.md)

## Problema

El aux in y los 4 retornos de efectos no aparecen en la consola.

## Historias de usuario

- Como tecnico, quiero controlar la musica del aux in y cuanto efecto vuelve a la mezcla.

## Alcance

### Incluido

- Tiras de aux in y FX 1 a 4: nombre, color, fader, mute y paneo.
- Capa «Retornos»; el aux in sale tambien al final de «Entradas».

### Excluido

- Solo (spec 014).
- Elegir los efectos (#36 y siguientes).
- Entrada USB del aux in (#58).

## Requisitos funcionales

- **RF-1**: Cinco tiras mas, iguales que las de entrada salvo el solo.
- **RF-2**: El aux in esta en Entradas (al final) y en Retornos (al principio).
- **RF-3**: Sin nombre en la mesa se llaman «Aux in» y «FX n».
- **RF-4**: Una tira que no responde no se muestra y no impide conectar.

## Criterios de aceptacion

- **CA-1**: Al mover el fader de un retorno cambia su nivel.
- **CA-2**: El mute del aux in silencia el aux.
- **CA-3**: Los cambios hechos fuera se ven sin reconectar.

## Preguntas abiertas

- Ninguna.

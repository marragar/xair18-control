# Spec 078: Ganancias guiadas

- Issue: [#78](https://github.com/marragar/xair18-control/issues/78)
- Epica: [#11](https://github.com/marragar/xair18-control/issues/11)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [015-previo](../015-previo/spec.md), [030-medidores](../030-medidores/spec.md)

## Problema

Ajustar la ganancia de 16 canales en la prueba de sonido lleva mucho tiempo.

## Historias de usuario

- Como tecnico, quiero que la app mida el pico de cada canal y me proponga la
  ganancia, para aplicarla canal a canal o toda de una vez.

## Alcance

### Incluido

- «Herramientas», apartado «Ganancias guiadas»: las 16 entradas con su pico y la
  propuesta, «Aplicar todas» y «Empezar de nuevo».

### Excluido

- El aux in y los retornos (no tienen previo).
- Medir con la pantalla cerrada.

## Reglas

- El objetivo es un pico de -12 dB. Menos de 2 dB de diferencia se da por bueno y
  de una vez no se corrigen mas de 12 dB.
- Por debajo de -50 dB se da por «sin señal»: no se propone subir ruido.
- El pico es el mayor visto desde que se empezo. Si cambia la ganancia de un
  canal, su pico se olvida y se vuelve a medir.
- Un canal que entra por USB o cuyo previo no es el suyo no se toca.
- El cambio es un cambio de ganancia normal: con GainAssist si esta puesto, se
  deshace y no se hace en modo concierto.
- «Aplicar todas» va de canal en canal.

## Criterios de aceptacion

- Con un canal tocando a -24 dB se propone subir 12 dB, y al aplicarlo se vuelve a
  medir.

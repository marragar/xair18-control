# Spec 070: Ajustes de la app y temas

- Issue: [#70](https://github.com/marragar/xair18-control/issues/70)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [019-capas](../019-capas/spec.md)

## Problema

No se puede adaptar la app a cada persona, dispositivo o luz del escenario.

## Historias de usuario

- Como tecnico, quiero un tema que se lea en el escenario o a pleno sol.
- Como usuario de movil, quiero deslizar sin mover un fader sin querer.

## Alcance

### Incluido

- Temas Noche, Escenario y Dia; color de seleccion; ancho de tiras; escala de dB.
- «Evitar saltos», ajuste fino con teclado y doble toque a 0 dB.
- Quitar la confirmacion de phantom.
- Todo guardado en el dispositivo.

### Excluido

- Retencion de pico (#34), recordar el bus (#49).
- Curva de EQ en la tira, confirmar escenas, rol Musico, reconexion, pantalla encendida y atajos de teclado: estan en la maqueta y van con sus funciones.

## Requisitos funcionales

- **RF-1**: Los ajustes se aplican al momento y se conservan al reabrir la app.
- **RF-2**: «Evitar saltos» (puesto por defecto, como en la maqueta): el fader solo se mueve arrastrando el mando, en relativo; tocar la pista no hace nada.
- **RF-3**: Sin «Evitar saltos», el fader se comporta como hasta ahora.
- **RF-4**: Con el teclado, las flechas mueven un 1 % del recorrido (0,2 % con ajuste fino).
- **RF-5**: Lo guardado que no sea valido se ignora.

## Criterios de aceptacion

- **CA-1**: Al elegir «Día» toda la app pasa a tema claro.
- **CA-2**: Deslizar el dedo por las tiras no mueve ningun fader.
- **CA-3**: Doble toque en el mando lo lleva a 0 dB.
- **CA-4**: Al reabrir la app los ajustes siguen.

## Preguntas abiertas

- Ninguna.

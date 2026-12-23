# Spec 069: Redisenar la pantalla de mezcla segun la maqueta

- Issue: [#69](https://github.com/marragar/xair18-control/issues/69)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: implementada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83) (Mezcla, Tablet en horizontal y Mezcla movil)
- Conocimiento relacionado: [/protocol/fader-curve.md](../../docs/knowledge/protocol/fader-curve.md)
- Depende de: [067-estructura-visual](../067-estructura-visual/spec.md)

## Problema

Las tiras son anteriores a la maqueta: el fader es el del navegador, pequeno de
agarrar y sin escala para saber donde esta el 0 dB.

## Historias de usuario

- Como tecnico, quiero un mando de fader grande y una escala en dB para ajustar
  sin mirar la cifra.
- Como tecnico, quiero distinguir de un vistazo los canales silenciados.

## Alcance

### Incluido

- El aspecto de la tira, su fader y su mute en las 16 entradas, sin cambiar lo
  que hacen (spec [002](../002-channel-control/spec.md)).

### Excluido

- Nombre y color (#12), paneo (#13), solo (#14), master LR (#17), capas (#19),
  medidor (#20) y curva de EQ.
- "Evitar saltos", "doble toque para ir a 0 dB" y el ancho de las tiras (#70).

## Requisitos funcionales

- **RF-1**: Cada tira muestra, de arriba abajo: numero de canal, fader con
  escala, valor en dB y boton "Mute".
- **RF-2**: La escala marca 10, 5, 0, 5, 10, 20, 30 y 60 en su posicion segun
  la curva del fader; el 0 esta a tres cuartos del recorrido.
- **RF-3**: El mando del fader mide 36 x 32 px y lleva una raya central.
- **RF-4**: Un canal silenciado tiene el boton en rojo y la cabecera atenuada.
- **RF-5**: Las tiras miden entre 68 y 120 px y ocupan el ancho disponible; por
  debajo de 700 px miden 78 px. Si no caben, se desplazan en horizontal.
- **RF-6**: El fader y el mute siguen reflejando los cambios de otros
  dispositivos como hasta ahora.

## Requisitos no funcionales

- **RNF-1**: El fader se usa con raton, con el dedo y con las flechas del
  teclado, y muestra el foco.
- **RNF-2**: "Mute" mide al menos 40 px de alto (44 px por debajo de 700).

## Criterios de aceptacion

- **CA-1**: Dado un fader a 0 dB, el centro del mando queda a la altura del 0
  de la escala; igual con +10, -10 y -30.
- **CA-2**: Al mover un fader cambian la cifra y la mesa, como en la spec 002.
- **CA-3**: Al silenciar un canal veo el boton rojo y la cabecera atenuada.
- **CA-4**: A 1440 px de ancho veo las 16 tiras sin desplazar y a 390 px al
  menos cuatro.

## Preguntas abiertas

- Ninguna.

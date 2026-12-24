# Spec 059: GainAssist

- Issue: [#59](https://github.com/marragar/xair18-control/issues/59)
- Epica: [#11](https://github.com/marragar/xair18-control/issues/11)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [procesado de canal](../../docs/knowledge/protocol/channel-processing.md)
- Depende de: [015-previo](../015-previo/spec.md), [027-envios](../027-envios/spec.md)

## Problema

Al subir la ganancia de un canal cambian todos sus envios y lo que hacen su gate
y su compresor.

## Historias de usuario

- Como tecnico, quiero retocar la ganancia a mitad de concierto sin que cambie
  lo que se oye.

## Alcance

### Incluido

- Un interruptor general en «Herramientas», apartado «GainAssist», apagado de
  fabrica y recordado en el dispositivo.
- Con el encendido, al cambiar la ganancia desde la app se mueven al reves los
  mismos dB el fader del canal y los envios que salen antes del fader (buses y
  efectos con punto de envio IN, PreEQ, PostEQ o PRE), y a la par los umbrales
  de gate y compresor.
- Los envios despues del fader (POST y GRP) no se tocan: ya los compensa el fader.

### Excluido

- Cambios de ganancia hechos en la mesa o en otra app.
- Umbrales que escuchan a otro canal o bus (`keysrc`), y los de otros canales
  que escuchan a este.
- Canales con la entrada en USB: la ganancia no les llega, asi que solo se
  cambia la ganancia.
- La pareja de un canal enlazado en estereo: se compensa el canal que se mueve.

## Criterios de aceptacion

- Subir 6 dB sube 6 dB los umbrales y baja 6 dB fader y envios pre.
- Volver a la ganancia anterior deja todo como estaba, tambien si algo llego a
  su tope o se movio en muchos pasos pequenos.
- Un nivel apagado sigue apagado.
- Si algo no cabe en su recorrido, se avisa.
- Al subir la ganancia se bajan antes los niveles, para que no haya un golpe.

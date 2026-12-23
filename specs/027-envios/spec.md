# Spec 027: Envios de canal a buses

- Issue: [#27](https://github.com/marragar/xair18-control/issues/27)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [021-canal](../021-canal/spec.md)

## Problema

No se puede ajustar cuanto de cada canal va a cada bus de monitores.

## Historias de usuario

- Como tecnico, quiero ver y ajustar lo que un canal manda a cada escucha.
- Como tecnico, quiero mezclar una escucha entera con los faders, sin ir canal por canal.

## Alcance

### Incluido

- En el detalle de canal: nivel y punto de envio a los 6 buses, para entradas, aux in y retornos FX.
- Poner los seis en pre fader o antes del EQ de una vez.
- En Mezcla, el selector «Faders» (LR, B1-B6) para que las tiras muevan los envios a un bus.

### Excluido

- Envios a efectos (#28) y paneo del envio en buses enlazados.
- Vista de un bus con sus envios (#47).

## Requisitos funcionales

- **RF-1**: Puntos de envio: Entrada, Pre EQ, Post EQ, Pre fader, Post fader y Grupo.
- **RF-2**: Los envios se leen al ir a verlos, no al conectar.
- **RF-3**: Mientras se lee, el control no se puede tocar.
- **RF-4**: Los cambios hechos desde otro cliente se reflejan.
- **RF-5**: Mientras los faders mueven envios hay un aviso con «Volver a LR», el mando cambia de color y no se ensena el paneo principal; mute y solo siguen siendo los del canal.
- **RF-6**: Los controles respetan «Evitar saltos», ajuste fino y doble toque (spec 070).

## Criterios de aceptacion

- **CA-1**: Mover el envio de un canal en el detalle cambia solo ese envio.
- **CA-2**: Con «Faders» en B2, mover una tira no toca su fader principal.
- **CA-3**: A 390 px no hay desplazamiento horizontal.

## Preguntas abiertas

- Ninguna.

# Spec 028: Envios de canal a efectos

- Issue: [#28](https://github.com/marragar/xair18-control/issues/28)
- Epica: [#4](https://github.com/marragar/xair18-control/issues/4)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [027-envios](../027-envios/spec.md)

## Problema

No se puede ajustar cuanto de cada canal va a cada efecto.

## Historias de usuario

- Como tecnico, quiero ver y ajustar lo que un canal manda a cada efecto.
- Como tecnico, quiero mover con los faders lo que todos mandan a un efecto.

## Alcance

### Incluido

- En el detalle de canal: nivel y punto de envio a FX1-FX4, para entradas y aux in.
- Poner los cuatro en post fader de una vez.
- En Mezcla, el selector «Faders» gana FX1-FX4.

### Excluido

- Envios desde los retornos de efectos: un efecto alimentado por si mismo se acopla, y la maqueta no los ofrece.
- «Quien manda a este efecto», que va en la pantalla de Efectos (#36).
- Los musicos no ven ni tocan estos envios.

## Requisitos funcionales

- **RF-1**: Mismos puntos de envio, lectura al ir a verlos y bloqueo mientras se lee que los envios a buses (spec 027).
- **RF-2**: Los cambios hechos desde otro cliente se reflejan.
- **RF-3**: En modo concierto se mueven los niveles pero no el punto de envio.

## Criterios de aceptacion

- **CA-1**: Mover el envio de un canal cambia solo ese envio.
- **CA-2**: Con «Faders» en FX2, mover una tira no toca su fader principal ni sus escuchas.
- **CA-3**: A 390 px no hay desplazamiento horizontal de la pagina.

## Preguntas abiertas

- Ninguna.

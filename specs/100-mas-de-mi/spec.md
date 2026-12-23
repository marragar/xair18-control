# Spec 100: Mas de mi en la escucha del musico

- Issue: [#100](https://github.com/marragar/xair18-control/issues/100)
- Epica: [#8](https://github.com/marragar/xair18-control/issues/8)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [077-musicos](../077-musicos/spec.md)

## Problema

Un musico que no se oye tiene que saber que canales son los suyos y moverlos uno a uno.

## Historias de usuario

- Como musico quiero pedir "mas de mi" de un toque, para oirme sin buscar canales.

## Alcance

### Incluido

- Botones "Mas de mi" y "Menos de mi" en la escucha bloqueada, en el movil y en el ordenador.
- Regla en `application`, respetando el tope del musico.

### Excluido

- Elegir el tamano del paso.
- Deshacer (#71).

## Requisitos funcionales

- **RF-1**: "Mas de mi" sube 2 dB cada canal suyo y baja 1 dB el resto de lo que se oye en su bus; "Menos de mi" hace lo contrario.
- **RF-2**: Ningun envio sube por encima del tope del musico; lo que ya estuviera por encima no se toca al subir.
- **RF-3**: Bajar nunca apaga un envio.
- **RF-4**: Un envio apagado no se toca, salvo uno suyo al pedir mas, que entra a -30 dB.
- **RF-5**: Solo cambia su bus.
- **RF-6**: Si nada de lo suyo puede subir, se le dice que esta en su tope; el resto baja igualmente.
- **RF-7**: Sin canales marcados por el tecnico, no hay botones y se explica.
- **RF-8**: En el movil, los canales son los que marco el tecnico, no los que diga el movil.

## Criterios de aceptacion

- **CA-1**: Con lo suyo y otro canal a -10 dB, "Mas de mi" los deja en -8 y -11 dB.
- **CA-2**: En el tope, pulsarlo otra vez solo baja el resto y avisa.
- **CA-3**: Las demas mezclas no cambian.

## Preguntas abiertas

- Los -30 dB de un canal apagado no salen de la maqueta, que no hacia nada en ese caso.

# Spec 047: Vista de un bus con sus envios

- Issue: [#47](https://github.com/marragar/xair18-control/issues/47)
- Epica: [#8](https://github.com/marragar/xair18-control/issues/8)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [027-envios](../027-envios/spec.md)

## Problema

Cada musico quiere ajustar solo su escucha.

## Historias de usuario

- Como musico, quiero ver todo lo que suena en mi monitor en una pantalla y subir o bajar cada cosa.
- Como tecnico, quiero saltar de la escucha de un musico a la de otro.

## Alcance

### Incluido

- «Escuchas»: lista de buses, nivel de cada canal en el elegido, y fader y mute del bus.

### Excluido

- Bloquear el dispositivo en una escucha (#48), invitar musicos (#77), «Mas de mi» (#100) y copiar escuchas.

## Requisitos funcionales

- **RF-1**: La lista de buses ensena nombre, color, numero y si esta enlazado.
- **RF-2**: Salen las 16 entradas, el aux in y los 4 retornos, con su color y un aviso si estan en mute.
- **RF-3**: El volumen del bus queda siempre a la vista.
- **RF-4**: Los envios se leen al entrar y al cambiar de bus, y siguen los cambios de otros clientes.

## Criterios de aceptacion

- **CA-1**: Elegir un bus muestra sus niveles, y moverlos cambia solo ese bus.
- **CA-2**: A 390 px los buses van en una fila y no hay desplazamiento horizontal de la pagina.

## Preguntas abiertas

- Ninguna.

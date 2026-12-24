# Spec 058: Enlaces estereo de canales y buses

- Issue: [#58](https://github.com/marragar/xair18-control/issues/58)
- Epica: [#10](https://github.com/marragar/xair18-control/issues/10)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [016-buses](../016-buses/spec.md)

## Problema

No se pueden enlazar pares de canales o buses en estereo.

## Historias de usuario

- Como tecnico, quiero enlazar y soltar parejas sin abrir otra app.

## Alcance

### Incluido

- «Routing», apartado «Enlaces estereo»: 8 parejas de entradas y 3 de buses.
- Las tiras enlazadas se marcan en «Mezcla», tambien las entradas.

### Excluido

- El resto del routing (#54 a #57).
- Elegir que se enlaza en cada pareja (`/config/linkcfg`).

## Requisitos funcionales

- **RF-1**: Enlazar pide confirmacion: la mesa puede copiar ajustes entre las dos tiras. Soltar no.
- **RF-2**: Tras enlazar o soltar se vuelven a leer las tiras.
- **RF-3**: Los cambios hechos desde otro cliente se reflejan.
- **RF-4**: En modo concierto se ve pero no se cambia (spec 073).

## Criterios de aceptacion

- **CA-1**: Enlazar «Canales 1 y 2» escribe solo `/config/chlink/1-2`.
- **CA-2**: Cancelar no manda nada a la mesa.
- **CA-3**: A 390 px no hay desplazamiento horizontal de la pagina.

## Preguntas abiertas

- Ninguna.

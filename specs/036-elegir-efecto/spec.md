# Spec 036: Elegir el tipo de efecto de cada procesador

- Issue: [#36](https://github.com/marragar/xair18-control/issues/36)
- Epica: [#6](https://github.com/marragar/xair18-control/issues/6)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [028-envios-efectos](../028-envios-efectos/spec.md)

## Problema

No se puede cambiar desde la app que efecto tiene cada uno de los 4 procesadores.

## Historias de usuario

- Como tecnico, quiero ver que hay cargado en cada procesador y cambiarlo.
- Como tecnico, quiero ver quien manda a un efecto y cuanto vuelve a la mezcla.

## Alcance

### Incluido

- Seccion «Efectos»: los 4 procesadores, con su algoritmo y el nivel de su vuelta.
- Catalogo de los 61 algoritmos por familias, con buscador y favoritos.
- «Quien manda a este efecto» (entradas y aux in) y la vuelta a la mezcla con su mute.

### Excluido

- Los parametros de cada algoritmo (#37 a #42).
- Efectos puestos como insert (#29).

## Requisitos funcionales

- **RF-1**: Cargar un algoritmo pide confirmacion: sustituye a lo que suena.
- **RF-2**: Los cambios hechos desde otro cliente se reflejan.
- **RF-3**: En modo concierto no se puede cambiar de efecto; envios y vueltas si.
- **RF-4**: Un procesador que no contesta se ensena como «Sin respuesta».
- **RF-5**: Los favoritos se guardan en el dispositivo.
- **RF-6**: En la lista de quien manda, bajar un envio a cero no lo quita mientras se mira.

## Criterios de aceptacion

- **CA-1**: Elegir «Plate» en FX 1 y confirmar cambia solo FX 1.
- **CA-2**: Cancelar no manda nada a la mesa.
- **CA-3**: A 390 px no hay desplazamiento horizontal de la pagina.

## Preguntas abiertas

- Ninguna.

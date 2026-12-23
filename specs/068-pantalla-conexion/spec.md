# Spec 068: Redisenar la pantalla de conexion segun la maqueta

- Issue: [#68](https://github.com/marragar/xair18-control/issues/68)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: implementada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83) (Conectar, ordenador y movil)
- Depende de: [067-estructura-visual](../067-estructura-visual/spec.md)

## Problema

La pantalla de busqueda es anterior a la maqueta.

## Historias de usuario

- Como tecnico, quiero elegir mi mesa de un vistazo y conectarme con un toque.
- Como tecnico, quiero saber que hacer si no aparece.

## Alcance

### Incluido

- El aspecto y los textos de Conectar en la maqueta, sin cambiar lo que hace
  la pantalla (spec [001](../001-discovery/spec.md) y RF-8 de la 067).

### Excluido

- Escribir la IP a mano y probar 192.168.1.1 (#52).
- "Abrir sin mesa para practicar": hay que poder arrancar la app contra
  `infra-fake`, que es funcionalidad nueva y no un rediseno.

## Requisitos funcionales

- **RF-1**: Columna centrada de 560 px como maximo, con el titulo "Elige tu
  mesa" y la frase "Este equipo tiene que estar en la misma red que la mesa.".
- **RF-2**: Cada mesa es una tarjeta con su nombre, "modelo, firmware X", su
  IP y el boton principal "Conectar".
- **RF-3**: "Buscar de nuevo" va debajo de la lista y se desactiva mientras se
  busca o se conecta.
- **RF-4**: Mientras se busca sin resultados se ve "Buscando mesas en la
  red...".
- **RF-5**: Si no hay ninguna se ve "No se encontro ninguna mesa." y que
  comprobar: que esta encendida y en la misma red.
- **RF-6**: Los errores de busqueda y de conexion se ven en la pantalla y se
  puede reintentar.
- **RF-7**: Con sesion abierta se mantienen "Volver", "Desconectar" y la marca
  "Conectada" en la mesa actual.

## Requisitos no funcionales

- **RNF-1**: A 390 px de ancho no hay desplazamiento horizontal y los botones
  miden al menos 44 px de alto.

## Criterios de aceptacion

- **CA-1**: Al abrir la app veo la pantalla de la maqueta y la busqueda empieza
  sola.
- **CA-2**: Dada una mesa encontrada, al pulsar "Conectar" entro en la mezcla.
- **CA-3**: Sin mesas en la red veo el mensaje de RF-5 y puedo buscar otra vez.
- **CA-4**: A 390 px se lee todo sin desplazar en horizontal.

## Preguntas abiertas

- "Abrir sin mesa para practicar" queda fuera; si se quiere, issue aparte.

# Spec 013: Paneo de las entradas

- Issue: [#13](https://github.com/marragar/xair18-control/issues/13)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [012-nombre-color](../012-nombre-color/spec.md)

## Problema

No se puede colocar cada canal en el estereo desde la app.

## Historias de usuario

- Como tecnico, quiero panear cada entrada desde su tira.
- Como tecnico, quiero ver de un vistazo donde suena cada cosa y moverla arrastrando.

## Alcance

### Incluido

- Control L / valor / R en cada tira; doble clic para centrar.
- «Ver panorama» en ordenador y tablet (700 px o mas).

### Excluido

- Paneo de los envios a buses (#27).

## Requisitos funcionales

- **RF-1**: Cada tira tiene un control de paneo con relleno desde el centro y el valor (C, o 1 a 100 a un lado).
- **RF-2**: Doble clic (o doble toque) lo centra.
- **RF-3**: «Ver panorama» abre una franja con todas las tiras colocadas de izquierda a derecha; se arrastran, se centran con doble clic y se mueven con las flechas.
- **RF-4**: Mientras se arrastra se ignoran los cambios de paneo de esa tira que lleguen de la mesa.

## Criterios de aceptacion

- **CA-1**: Dada una entrada paneada en la mesa, al conectar la veo en su sitio.
- **CA-2**: Al arrastrar una ficha a la izquierda, la tira y la mesa lo reflejan.
- **CA-3**: Un cambio de paneo hecho fuera se ve sin reconectar.

## Preguntas abiertas

- Ninguna.

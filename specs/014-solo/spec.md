# Spec 014: Solo y quitar todos los solos

- Issue: [#14](https://github.com/marragar/xair18-control/issues/14)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [012-nombre-color](../012-nombre-color/spec.md)

## Problema

Para escuchar un canal aislado hace falta el solo, y poder quitarlos todos de golpe.

## Historias de usuario

- Como tecnico, quiero escuchar un canal solo por auriculares.
- Como tecnico, quiero quitar todos los solos con un toque.

## Alcance

### Incluido

- Boton «Solo» en las tiras de entrada.
- «Quitar solos (n)» en la barra superior.

### Excluido

- Solo en buses, retornos y LR: la numeracion de `/-stat/solosw` para ellos esta sin confirmar.
- Ajustes de como suena el solo (#56).

## Requisitos funcionales

- **RF-1**: Cada entrada tiene un boton «Solo», en ambar cuando esta puesto.
- **RF-2**: La barra superior muestra «Quitar solos (n)» solo si hay alguno.
- **RF-3**: «Quitar solos» apaga todos los de la mesa, tambien los que la app no muestra.
- **RF-4**: Los solos puestos desde otro dispositivo se reflejan.

## Criterios de aceptacion

- **CA-1**: Al pulsar «Solo» la mesa lo activa y aparece «Quitar solos (1)».
- **CA-2**: Al pulsar «Quitar solos» no queda ninguno.
- **CA-3**: Un solo puesto fuera se ve sin reconectar.

## Preguntas abiertas

- Ninguna.

# ADR 0009: Que se puede tocar de un efecto en modo concierto

- Estado: pendiente (decidir al probar con la mesa real)
- Fecha: 2026-12-24

## Contexto

La app y la maqueta no coinciden:

- La app (spec 037) bloquea en modo concierto los parametros de efecto: se ven
  pero no se mueven.
- La [maqueta](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
  los deja libres.
- El tempo del delay (spec 082) si funciona en modo concierto, como en la
  maqueta, aunque escribe en uno de esos parametros.

## Decision

De momento **se deja como esta**. Se revisa cuando se pruebe la app con la mesa
en condiciones de directo.

## Opciones a valorar entonces

1. Dejar libres los parametros, como la maqueta. Cambiar de algoritmo seguiria
   bloqueado.
2. Mantenerlos bloqueados y que la maqueta lo refleje.

## Consecuencias

- Hasta entonces, en modo concierto el tiempo de un delay solo se puede cambiar
  desde «Tempo para el delay».

# Spec 082: Tempo para el delay

- Issue: [#82](https://github.com/marragar/xair18-control/issues/82)
- Epica: [#6](https://github.com/marragar/xair18-control/issues/6)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [039-delays](../039-delays/spec.md)

## Problema

Ajustar el tiempo del delay al de la cancion exige calcularlo.

## Historias de usuario

- Como tecnico, quiero marcar el pulso con toques y poner el delay a ese tempo.

## Alcance

### Incluido

- «Herramientas», «Tempo para el delay»: toques, pulsos por minuto, figura y boton para ponerlo.
- Elegir el procesador cuando hay mas de un delay cargado.

### Excluido

- Escribir los pulsos por minuto a mano.
- Seguir el tempo solo, sin pulsar el boton.

## Requisitos funcionales

- **RF-1**: El pulso es la media de los ultimos 6 toques, entre 40 y 240. Una pausa de 2 s empieza de nuevo.
- **RF-2**: Figuras: 1/2, 1/4, 1/8 con puntillo y 1/8.
- **RF-3**: Se ofrecen los procesadores con un delay cargado. La maqueta usa siempre FX 3; aqui
  se toma el que se estaba viendo en «Efectos» si es un delay y, si no, el primero.
- **RF-4**: Sin ningun delay cargado se dice y se ofrece ir a «Efectos».
- **RF-5**: Funciona en modo concierto, como en la maqueta: es cosa del directo.

## Criterios de aceptacion

- **CA-1**: A 120 pulsos y 1/4, el boton pone 500 ms en el parametro de tiempo de ese procesador.
- **CA-2**: A 390 px no hay desplazamiento horizontal de la pagina.

## Preguntas abiertas

- En modo concierto los parametros de «Efectos» estan bloqueados (spec 037) y la
  maqueta no los bloquea. Se decidira al probar con la mesa:
  [ADR 0009](../../docs/adr/0009-parametros-de-efecto-en-modo-concierto.md).

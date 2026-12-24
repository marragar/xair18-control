# Spec 087: Hoja de escenario

- Issue: [#87](https://github.com/marragar/xair18-control/issues/87)
- Epica: [#11](https://github.com/marragar/xair18-control/issues/11)
- Estado: implementada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [routing](../../docs/knowledge/protocol/routing.md)
- Depende de: [012-nombre-color](../012-nombre-color/spec.md)

## Problema

Preparar la lista de conexiones para el escenario se hace a mano.

## Historias de usuario

- Como tecnico, quiero una hoja con entradas y salidas sacada de mis canales,
  para montar el escenario sin escribirla a mano.

## Alcance

### Incluido

- «Herramientas», apartado «Hoja de escenario»: titulo, las 16 entradas y las 6
  salidas Aux, y guardarla en PDF.

### Excluido

- Plano del escenario, varias hojas por mesa y enviar la hoja.

## Requisitos funcionales

- **RF-1**: Cada entrada muestra numero, color, simbolo, nombre, si tiene 48 V y
  un texto libre con lo que se conecta.
- **RF-2**: Cada salida Aux muestra lo que sale por ella segun el routing.
- **RF-3**: El titulo y los textos se recuerdan en este dispositivo, por mesa.
- **RF-4**: «Guardar PDF» abre el dialogo de imprimir; sale solo la hoja, en
  negro sobre blanco.
- **RF-5**: No cambia nada en la mesa.

## Criterios de aceptacion

- **CA-1**: Con los 16 canales con nombre, la hoja cabe en una pagina A4.
- **CA-2**: A 390 px no hay desplazamiento horizontal.

## Preguntas abiertas

- Ninguna.

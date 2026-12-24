# Spec 032: Pantalla de niveles: efectos

- Issue: [#32](https://github.com/marragar/xair18-control/issues/32)
- Epica: [#5](https://github.com/marragar/xair18-control/issues/5)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/meters.md](../../docs/knowledge/protocol/meters.md)
- Depende de: [033-niveles-salidas](../033-niveles-salidas/spec.md)

## Problema

No se ven los niveles de entrada y salida de los efectos.

## Historias de usuario

- Como tecnico, quiero saber si un efecto no suena porque no le llega senal,
  porque no la saca o porque su retorno esta cerrado.

## Alcance

### Incluido

- En Niveles, el grupo «Efectos»: por cada uno de los 4, entrada, salida y
  retorno, los tres estereo.

### Excluido

- Medidores propios de cada algoritmo (reduccion de un compresor, bandas...).

## Requisitos funcionales

- **RF-1**: Entrada y salida son las del procesador (`/meters/3`).
- **RF-2**: El retorno es el nivel de su tira de retorno (`/meters/1`), antes del
  fader.
- **RF-3**: Los tres medidores de un efecto van juntos y en el orden de la senal.

## Criterios de aceptacion

- **CA-1**: Veo doce medidores estereo y se que efecto y que punto es cada uno.

## Preguntas abiertas

- `/meters/3` trae ademas 10 valores por efecto que el documento llama
  "fx return", sin explicar. No se ensenan hasta saber que son.

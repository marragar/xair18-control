# Plan 164 - Copias completas

## Dominio

`Control` y `ControlValue` ganan las variantes nuevas. Lo que no es de una tira
cuelga de una, para no cambiar la forma de `Desk`:

| Que | De que tira cuelga |
|---|---|
| Algoritmo y parametros del FX n | retorno FX n |
| Enlace estereo | la impar de la pareja |
| Senal de cada salida | Principal |

`DeskGroup` (una tira o las salidas) es con lo que se ensenan y se devuelven.

## Aplicacion

- `ReadDesk`: de cada efecto se leen solo los parametros de su algoritmo. En lo
  nuevo, una respuesta que no se entiende cuenta como falta en vez de abortar:
  son direcciones sin comprobar y no pueden romper las copias que ya iban.
- `ApplyDesk` y `CompareDesk` comparten el recorrido de leer, ordenar y
  escribir, incluida la segunda lectura cuando cambian enlaces.

## Archivo

Version 2, con campos opcionales nuevos. Se aceptan la 1 y la 2; una app
anterior rechaza la 2.

## Riesgos (se comprueban con la mesa)

- Las direcciones de efectos, inserts, enlaces y routing estan en
  `docs/knowledge/protocol/` en `draft`.
- Cuanto tarda la mesa en cargar un algoritmo: si pierde los parametros que se
  escriben justo despues, los tres intentos de escritura deben bastar.
- Que copia la mesa al enlazar: la mesa falsa solo imita el fader.
- La lectura completa hace unas 350 consultas mas.

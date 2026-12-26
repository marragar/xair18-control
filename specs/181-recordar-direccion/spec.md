# Spec 181: Recordar la direccion del codigo QR

- Issue: [#181](https://github.com/marragar/xair18-control/issues/181)
- Epica: [#8](https://github.com/marragar/xair18-control/issues/8)
- Estado: implementada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-26
- Depende de: [077-musicos](../077-musicos/spec.md)

## Problema

Con el equipo en dos redes (mesa y wifi de musicos), «Musicos» propone la de la
mesa y olvida la elegida al salir de la pantalla: se ensena un QR que no carga.

## Alcance

### Incluido

- Guardar en el equipo la direccion elegida.

### Excluido

- Cambiar el orden en que se proponen (spec 076, RF-7).

## Requisitos funcionales

- **RF-1**: La direccion elegida se mantiene al cambiar de pantalla y al reiniciar.
- **RF-2**: Si ese equipo ya no la tiene, se propone la primera; si vuelve, se usa
  otra vez la elegida.

## Criterios de aceptacion

- **CA-1**: Dadas dos direcciones, cuando se elige la segunda, se sale de
  «Musicos» y se vuelve, el QR y el texto llevan la segunda.

## Preguntas abiertas

- Ninguna.

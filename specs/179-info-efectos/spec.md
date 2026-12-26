# Spec 179: Informacion y dibujo de cada efecto

- Issue: [#179](https://github.com/marragar/xair18-control/issues/179)
- Epica: [#6](https://github.com/marragar/xair18-control/issues/6)
- Estado: implementada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-26
- Conocimiento relacionado: [efectos](../../docs/knowledge/protocol/effects.md)
- Depende de: [036-elegir-efecto](../036-elegir-efecto/spec.md)

## Problema

Los nombres de los 61 algoritmos no dicen que son ni que equipo imitan, y sus
dibujos (barras y ondas) se parecen entre si.

## Historias de usuario

- Como tecnico que no conoce un efecto, quiero saber que es, en que se inspira y
  para que se usa antes de cargarlo.
- Como tecnico quiero reconocer cada efecto por su dibujo.

## Alcance

### Incluido

- Texto de cada algoritmo: que es, en que equipo se inspira y para que usarlo.
- Un dibujo propio por efecto que recuerde al equipo o a lo que hace.
- Verlo desde el catalogo y en el efecto cargado.

### Excluido

- Fotos, logotipos o nombres de marca dentro de los dibujos.
- Explicar cada parametro.

## Requisitos funcionales

- **RF-1**: Cada tarjeta del catalogo tiene un boton que abre su informacion, sin
  cargar nada; desde alli se puede cargar o volver.
- **RF-2**: La confirmacion de carga incluye que es el efecto.
- **RF-3**: «Efectos» ensena la informacion del efecto cargado, tambien en modo
  concierto.
- **RF-4**: Las variantes dual, estereo y M/S de un efecto comparten dibujo y
  dicen en que se diferencian.

## Requisitos no funcionales

- **RNF-1**: Sin imagenes externas: los dibujos van en la app y se ven sin red.

## Criterios de aceptacion

- **CA-1**: Abrir la informacion de «Fair compressor» y volver no manda nada a la
  mesa.
- **CA-2**: A 390 px no hay desplazamiento horizontal.

## Preguntas abiertas

- Los equipos salen de la wiki de la comunidad, no de documentacion oficial
  comprobada. Los consejos de uso que la wiki no da son de criterio general.

# Spec 169: Manual de usuario

- Issue: [#169](https://github.com/marragar/xair18-control/issues/169)
- Relacionada: [#166](https://github.com/marragar/xair18-control/issues/166) (videos)
- Estado: borrador
- Autor: agente
- Fecha: 2026-12-25

## Problema

Quien usa la app (el que mezcla y los musicos) no tiene donde mirar como se hace
cada cosa. La documentacion del repo es de desarrollo.

## Historias de usuario

- Como tecnico, quiero un manual por tareas para aprender la app sin la mesa
  delante.
- Como musico, quiero una sola pagina con lo que puedo hacer desde el movil.

## Alcance

### Incluido

- Paginas en `docs/manual/`, una por tema (lista en la issue).
- Capturas y videos cortos generados por script, con datos inventados.
- Hoja aparte para los musicos.

### Excluido

- Ayuda dentro de la app y web propia (pueden venir despues).

## Requisitos funcionales

- **RF-1**: cada tema se escribe por tareas, en espanol y sin jerga de desarrollo.
- **RF-2**: las capturas y los videos se regeneran con una orden, sin mesa.
- **RF-3**: cada tema tiene un video de 1 a 2 minutos, con rotulos y voz
  sintetizada en el propio equipo.
- **RF-4**: los videos no se guardan en el repo.

## Criterios de aceptacion

- **CA-1**: Dado el repo recien clonado, cuando se siguen las instrucciones de
  `tools/manual/README.md`, entonces salen las capturas y los videos.
- **CA-2**: Dado un tema, cuando lo lee quien no conoce la app, entonces puede
  hacer lo que explica.

## Decisiones

- Los videos van adjuntos a la release `manual-videos`, que no cuenta como la
  ultima version.

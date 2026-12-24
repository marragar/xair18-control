# Spec 020: Medidor de nivel en cada tira

- Issue: [#20](https://github.com/marragar/xair18-control/issues/20)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/meters.md](../../docs/knowledge/protocol/meters.md)
- Depende de: [030-medidores](../030-medidores/spec.md)

## Problema

Sin medidor no se sabe si un canal tiene senal o esta cerca de saturar.

## Historias de usuario

- Como tecnico, quiero ver de un vistazo que canales tienen senal.

## Alcance

### Incluido

- Un medidor vertical en cada tira, entre la escala de dB y el fader: en Mezcla,
  en el master y en la tira de Canal.

### Excluido

- Marca de pico y aviso de saturacion (#34).
- La pantalla de niveles (#31, #32, #33).

## Requisitos funcionales

- **RF-1**: El medidor ensena el nivel de la tira tal como lo mide la mesa: antes
  del fader, y el del master despues.
- **RF-2**: Va de -60 a 0 dB. Verde, y amarillo a partir de -12 dB.
- **RF-3**: Las tiras estereo (aux in, retornos y master) tienen dos barras.
- **RF-4**: Si no llegan niveles, el medidor queda vacio.
- **RF-5**: Solo se piden niveles mientras hay alguna tira a la vista.

## Requisitos no funcionales

- **RNF-1**: El mando del fader no tapa el medidor en ninguno de los tres anchos
  de tira.

## Criterios de aceptacion

- **CA-1**: Dado un canal a -30 dB, su barra llega a la mitad.
- **CA-2**: Dado un canal a -6 dB, la parte alta de la barra es amarilla.
- **CA-3**: Al dejar de llegar niveles, las barras se vacian.

## Preguntas abiertas

- La maqueta no se pudo consultar al hacer la spec: el reparto exacto del
  medidor puede no coincidir.

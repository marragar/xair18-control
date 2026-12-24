# Spec 034: Picos y saturacion

- Issue: [#34](https://github.com/marragar/xair18-control/issues/34)
- Epica: [#5](https://github.com/marragar/xair18-control/issues/5)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/meters.md](../../docs/knowledge/protocol/meters.md)
- Depende de: [020-medidor-tira](../020-medidor-tira/spec.md), [031-niveles-entradas](../031-niveles-entradas/spec.md)

## Problema

Es dificil ver si algo ha saturado un momento.

## Historias de usuario

- Como tecnico, quiero saber hasta donde ha llegado cada canal aunque no lo
  estuviera mirando en ese instante.
- Como tecnico, quiero un aviso claro si algo satura.

## Alcance

### Incluido

- Marca de pico y aviso de saturacion en todos los medidores.
- Ajuste «Retención de pico»: No, 2 s (por defecto) o Siempre.

### Excluido

- Lista de lo que ha saturado y avisos con otra seccion abierta.

## Requisitos funcionales

- **RF-1**: Cada barra lleva una raya en el nivel mas alto. Con «2 s» baja al
  nivel actual a los 2 s de alcanzarse; con «Siempre» se queda; con «No» no hay.
- **RF-2**: Al llegar a -0,5 dB o mas, el medidor se pone en rojo por arriba
  durante 5 s; con «Siempre», hasta borrarlo. Con «No» tambien avisa.
- **RF-3**: Con «Siempre», en Niveles hay un boton «Borrar picos» que quita
  marcas y avisos de toda la app.
- **RF-4**: Al cambiar de mesa se borran.
- **RF-5**: Los picos solo se registran mientras la app recibe esos niveles
  (spec 030, RF-1): no hay picos de lo que no se esta ensenando.

## Requisitos no funcionales

- **RNF-1**: La saturacion no depende solo del color: el medidor lo dice tambien
  en su texto accesible, y el rojo ocupa un sitio propio.

## Criterios de aceptacion

- **CA-1**: Dado un golpe a -10 dB y despues silencio, la raya sigue en -10 y a
  los 2 s baja.
- **CA-2**: Dado un golpe a 0 dB, el aviso rojo dura 5 s.
- **CA-3**: Con «Siempre», la raya y el aviso siguen hasta «Borrar picos», tambien
  si voy a otra seccion y vuelvo.

## Preguntas abiertas

- Si la mesa llega a dar 0 dB justos al saturar, o se queda algo por debajo.

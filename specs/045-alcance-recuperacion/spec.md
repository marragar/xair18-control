# Spec 045: Que recupera cada escena

- Issue: [#45](https://github.com/marragar/xair18-control/issues/45)
- Epica: [#7](https://github.com/marragar/xair18-control/issues/7)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/snapshots.md](../../docs/knowledge/protocol/snapshots.md)
- Depende de: [043-snapshots](../043-snapshots/spec.md)

## Problema

A veces se quiere cargar una escena sin tocar, por ejemplo, las escuchas.

## Historias de usuario

- Como tecnico, quiero cargar la escena de otro dia sin pisar las escuchas de hoy.
- Como tecnico, quiero recuperar solo los niveles y dejar el sonido como esta.

## Alcance

### Incluido

- En el detalle de una escena usada, la tarjeta «Que recupera al cargar»: diez
  interruptores y tres atajos («Todo», «Sin tocar escuchas» y «Solo niveles»).
- Aviso al confirmar la carga cuando la escena no lo recupera todo.

### Excluido

- Elegir canales sueltos, DCA o los ajustes generales de la mesa: se ve si otra app
  los ha dejado fuera, y «Todo» los vuelve a meter.
- El alcance de las copias en archivo (spec 046).

## Correspondencia con la mesa

La issue pide comprobar que los interruptores corresponden al alcance real. La mesa
tiene 59 marcas por escena: unas dicen que tiras se recuperan y otras que bloques.

La maqueta dibuja ocho interruptores. Se anaden dos porque sin ellos los atajos
prometerian mas de lo que hacen:

- **Salidas de escucha** (los 6 masters de bus): aunque no se recuperen los envios,
  cargar cambiaria el volumen y el EQ de cada escucha.
- **Nombres y colores** (bloque `config`).

| Interruptor | Marcas de la mesa |
|---|---|
| Faders y panorama | `fader-pan` |
| Mutes | `mute` |
| Envios a escuchas y efectos | `bussend1..6`, `fxsend1..4` |
| EQ | `eq` |
| Gate y compresor | `dyn` |
| Efectos | `fx1..4` |
| Routing | `routing` |
| Ganancia, phantom y fuente | `source`, `input` |
| Nombres y colores | `config` |
| Salidas de escucha | `busmaster1..6` |

## Requisitos funcionales

- **RF-1**: El alcance es de cada escena y se guarda en la mesa: se lee al elegirla y
  cada cambio se escribe al momento, sin cargar ni guardar la escena.
- **RF-2**: Un interruptor cambia solo sus marcas; las demas se quedan como estaban. Si
  otra app ha dejado solo una parte de las suyas, se ve como «En parte».
- **RF-3**: Los atajos fijan las 59 marcas: «Todo» las pone todas; «Sin tocar escuchas»
  quita envios, salidas de escucha, routing y ganancia; «Solo niveles» deja faders y
  mutes de todas las tiras.
- **RF-4**: Tras escribir se relee y se ensena lo que dice la mesa; si no coincide, se
  avisa.
- **RF-5**: Si la mesa no contesta o contesta algo que no es un alcance, se dice y no se
  ofrece cambiarlo.
- **RF-6**: En modo concierto se ve y no se cambia.

## Criterios de aceptacion

- **CA-1**: Pulso «Sin tocar escuchas», cargo la escena y los envios a los buses se
  quedan como estaban.
- **CA-2**: Quito «Mutes»: la mesa recibe el alcance con solo esa marca cambiada.
- **CA-3**: Elijo un hueco vacio: no se ofrece nada.

## Preguntas abiertas

- Todo lo relativo al alcance sale del documento oficial y esta sin probar con la mesa:
  que contesta una escena recien guardada, si guardar encima lo cambia, y si la
  ganancia y el 48 V van en `source` o en `input`.

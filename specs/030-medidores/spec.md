# Spec 030: Suscripcion y decodificacion de medidores

- Issue: [#30](https://github.com/marragar/xair18-control/issues/30)
- Epica: [#5](https://github.com/marragar/xair18-control/issues/5)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Conocimiento relacionado: [/protocol/meters.md](../../docs/knowledge/protocol/meters.md)
- Depende de: [002-channel-control](../002-channel-control/spec.md)

## Problema

Los niveles no llegan como los demas parametros: hay que pedirlos, renovar la
peticion y descifrar un bloque binario.

## Historias de usuario

- Como tecnico, quiero que la app reciba los niveles de la mesa en tiempo real.
- Como desarrollador, quiero pedir un grupo de niveles y leerlos por tira, sin
  saber nada del formato de la mesa.

## Alcance

### Incluido

- El bloque de todas las tiras (`/meters/1`): 16 entradas, aux in, 4 retornos
  de efectos, 6 buses, 4 envios a efectos, LR y monitor.
- Pedirlo, renovarlo, dejar de pedirlo y mandarlo al frontend en dB.

### Excluido

- Pintarlos: tiras (#20) y pantalla de niveles (#31, #32, #33).
- Los demas bloques: los anade la spec que los use. Pico y saturacion: #34.

## Requisitos funcionales

- **RF-1**: El frontend dice que bloques quiere ver; solo se piden esos.
- **RF-2**: Mientras se quiera un bloque se renueva la peticion antes de 10 s, y
  si deja de llegar durante 1 s se vuelve a pedir.
- **RF-3**: Cada nivel llega en dB, con su punto de medida (`ch1`, `bus2`,
  `lr`...) y uno o dos canales segun sea mono o estereo.
- **RF-4**: Un bloque mal formado o mas corto de lo esperado se descarta.
- **RF-5**: Si los niveles dejan de llegar mas de 1,5 s, el frontend los da por
  perdidos: no se queda pintado el ultimo valor.

## Requisitos no funcionales

- **RNF-1**: Un aluvion de niveles no puede hacer perder cambios de faders o
  mutes: van por caminos separados.
- **RNF-2**: Sin nada que los ensene, no se piden (red Wi-Fi de la mesa).

## Criterios de aceptacion

- **CA-1**: Dado un bloque con valores conocidos, cada tira recibe el suyo en dB.
- **CA-2**: Dado un bloque pedido que deja de llegar, se vuelve a pedir solo.
- **CA-3**: Dado que se deja de pedir un bloque, deja de renovarse.

## Preguntas abiertas

- Con la mesa: orden de aux y retornos dentro de `/meters/1`, orden de bytes y
  caducidad (ver `tasks.md`).

# Spec 102: Avisos automaticos de problemas

- Issue: [#102](https://github.com/marragar/xair18-control/issues/102)
- Epica: [#11](https://github.com/marragar/xair18-control/issues/11)
- Estado: implementada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [medidores](../../docs/knowledge/protocol/meters.md)
- Depende de: [064-acoples](../064-acoples/spec.md), [083-vigilante](../083-vigilante/spec.md), [101-avisos](../101-avisos/spec.md)

## Problema

Durante el concierto el tecnico no puede vigilar todo a la vez y se entera
tarde de un acople o de un micro que ha dejado de sonar.

## Historias de usuario

- Como tecnico, quiero que la app me avise sin tener que abrir nada.
- Como tecnico, quiero elegir de que me avisa.

## Alcance

### Incluido

- Campana en la barra superior con los avisos: posible acople, mensajes de los
  musicos, mesa sin respuesta, canal que roza el maximo, sin senal o que suena
  en mute.
- Un posible acople salta encima de cualquier pantalla.
- Ajustes «Avisos automaticos» y «Como te avisa».
- Notificacion del sistema con la app en segundo plano y vibracion.

### Excluido

- Vigilar acoples con el detector apagado o en varias senales a la vez: la mesa
  analiza una sola (spec 064).
- Avisar con la app cerrada.
- Los moviles de los musicos.

## Requisitos funcionales

- **RF-1**: La campana dice cuantos avisos hay y se pone ambar si alguno urge
  (acople, musico o mesa). Con un unico aviso urgente, de musico, se lee cual es.
- **RF-2**: Cada aviso tiene «Echar un vistazo», su arreglo si lo hay y
  «Descartar». Descartado, no vuelve hasta que el problema desaparezca y
  aparezca otra vez.
- **RF-3**: Un acople que urge salta encima con «Cortar 3 dB». En modo
  «Automatico» no salta: ya se corta solo.
- **RF-4**: Si la mesa deja de mandar medidores 3 s, se avisa y la barra superior
  dice que no responde. Al volver se relee todo.
- **RF-5**: Los avisos de canal son los del Vigilante (spec 083).
- **RF-6**: Cada tipo de aviso se puede quitar en Ajustes.
- **RF-7**: Con la app en segundo plano, los avisos nuevos llegan como
  notificacion del sistema, sin sonido.
- **RF-8**: En el movil, un aviso que urge vibra.

## Requisitos no funcionales

- **RNF-1**: Un dispositivo bloqueado en una escucha y los moviles de los
  musicos no ven avisos.

## Criterios de aceptacion

- **CA-1**: Con un acople que urge, en «Mezcla» salta el aviso y «Cortar 3 dB»
  corta.
- **CA-2**: Si dejan de llegar medidores, sale «La mesa no responde».
- **CA-3**: A 390 px no hay desplazamiento horizontal.

## Preguntas abiertas

- La maqueta no dibuja la mesa desconectada: aqui espera en la campana, como el
  resto, y ademas cambia el estado de la barra superior.
- Linux: el escritorio puede poner sonido a las notificaciones; el plugin no
  deja pedir lo contrario.

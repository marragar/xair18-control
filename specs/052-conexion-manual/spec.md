# Spec 052: Conexion sin broadcast: 192.168.1.1 e IP manual

- Issue: [#52](https://github.com/marragar/xair18-control/issues/52)
- Epica: [#9](https://github.com/marragar/xair18-control/issues/9)
- Estado: implementada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83) (Conectar, ordenador y movil)
- Conocimiento relacionado: [/protocol/discovery.md](../../docs/knowledge/protocol/discovery.md)
- Depende de: [001-discovery](../001-discovery/spec.md), [068-pantalla-conexion](../068-pantalla-conexion/spec.md)

## Problema

En algunas redes (y en un futuro iOS) el broadcast no funciona: la mesa esta
ahi pero la busqueda no la encuentra y no hay otra forma de conectarse.

## Historias de usuario

- Como tecnico conectado al wifi de la mesa, quiero que aparezca aunque el
  broadcast falle.
- Como tecnico, quiero escribir la IP de la mesa cuando no aparece.

## Alcance

### Incluido

- Preguntar directamente a 192.168.1.1 en cada busqueda.
- Escribir una IP y conectarse a ella desde la pantalla de conexion.

### Excluido

- Recordar la ultima IP o la ultima mesa.
- Escribir nombres de equipo (solo direcciones IPv4).

## Requisitos funcionales

- **RF-1**: Cada busqueda pregunta, ademas de por broadcast, directamente a
  192.168.1.1, desde cada interfaz de red. Se hace a la vez, no despues: la
  busqueda no tarda mas que ahora.
- **RF-2**: Si la mesa responde a las dos preguntas aparece una sola vez.
- **RF-3**: Bajo "Buscar de nuevo" hay un bloque "¿No aparece? Escribe su IP",
  con 192.168.1.1 ya escrita, el boton "Conectar" y la frase "Si te has
  conectado al wifi de la propia mesa, es 192.168.1.1.". Se ve en todos los
  estados de la busqueda.
- **RF-4**: Al pulsar "Conectar" (o Intro) se pregunta a esa IP. Si responde
  una mesa, se conecta y se entra en la mezcla.
- **RF-5**: Si no responde en 2 s se ve "No hay ninguna mesa en <IP>." y se
  puede corregir o reintentar. La sesion que hubiera abierta no se toca.
- **RF-6**: Si lo escrito no es una IPv4 se avisa sin intentar conectar. Se
  aceptan comas en vez de puntos, porque el teclado numerico del movil en
  espanol ofrece la coma.
- **RF-7**: Mientras se pregunta o se conecta, los botones de conectar estan
  desactivados.

## Requisitos no funcionales

- **RNF-1**: A 390 px no hay desplazamiento horizontal y el campo y el boton
  miden al menos 44 px de alto.
- **RNF-2**: Probable sin hardware (adaptador simulado y UDP en loopback).

## Criterios de aceptacion

- **CA-1**: Dado que la mesa esta en 192.168.1.1 y no responde al broadcast,
  cuando busco, entonces aparece en la lista.
- **CA-2**: Dada una mesa en otra IP, cuando la escribo y pulso "Conectar",
  entonces entro en la mezcla y veo su nombre.
- **CA-3**: Dada una IP sin mesa, entonces veo el mensaje de RF-5 en unos 2 s.
- **CA-4**: Dado el texto "192.168.1", entonces veo que no es valido y no se
  envia nada.

## Preguntas abiertas

- La issue dice "si la busqueda no encuentra nada, prueba 192.168.1.1". Aqui
  se prueba siempre y a la vez (RF-1): mismo resultado sin esperar el doble.

# Spec 067: Estructura visual y navegacion segun la maqueta

- Issue: [#67](https://github.com/marragar/xair18-control/issues/67)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: implementada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83) (Mezcla, Tablet en horizontal, Mas)
- ADR relacionados: [0004](../../docs/adr/0004-frontend.md)

## Problema

La interfaz es anterior a la maqueta: no tiene sus colores, tipografia, barra
superior ni secciones. Cada pantalla nueva tendria que inventarselos.

## Historias de usuario

- Como tecnico, quiero moverme entre las secciones de la app con un toque.
- Como tecnico, quiero ver siempre a que mesa estoy conectado.
- Como desarrollador, quiero colores y controles comunes para que las
  pantallas nuevas se parezcan entre si.

## Alcance

### Incluido

- Colores del tema Noche, tipografia y controles comunes de la maqueta.
- Barra superior, menu lateral y barra inferior.
- Seccion Mas (pantallas estrechas).

### Excluido

- Rediseno de la conexion (#68) y de las tiras (#69).
- Temas Escenario y Dia, color de seleccion y ajustes (#70).
- Botones de la barra que dependen de otra funcion: deshacer (#71), modo
  concierto (#73), solos, escena, musicos y avisos. Los anade cada issue.
- Detectar que la mesa ha dejado de responder.

## Requisitos funcionales

- **RF-1**: Los colores son variables CSS con los nombres de la maqueta. Los
  componentes no escriben colores sueltos.
- **RF-2**: Texto en Barlow Semi Condensed (500 y 600) y cifras en JetBrains
  Mono (500).
- **RF-3**: Hay estilos comunes para boton (normal, principal, peligro), campo
  de texto, tarjeta y selector segmentado.
- **RF-4**: Con una mesa conectada, la barra superior muestra el titulo de la
  seccion, el nombre de la mesa con un punto de estado y el ultimo error.
  "Conectada" significa que hay una sesion abierta, no que la mesa responda.
- **RF-5**: A partir de 700 px de ancho hay un menu lateral con Mezcla, Canal,
  Escuchas, Musicos, Efectos, Niveles, Escenas, Routing, Herramientas y
  Ajustes.
- **RF-6**: Por debajo de 700 px hay una barra inferior con Mezcla, Canal,
  Escuchas, Escenas y Mas. Mas lista las otras seis secciones con una frase
  cada una, y queda marcada mientras se esta en una de ellas.
- **RF-7**: Las secciones sin hacer muestran su titulo y "Todavia no
  disponible".
- **RF-8**: Pulsar el nombre de la mesa abre la pantalla de conexion sin
  cortar la sesion; desde ella se puede volver o desconectar.
- **RF-9**: Cambiar de seccion no corta la sesion ni deja de aplicar los
  cambios que llegan de la mesa.
- **RF-10**: La pantalla de conexion y las tiras actuales siguen haciendo lo
  mismo que ahora, con los colores y la tipografia nuevos.

## Requisitos no funcionales

- **RNF-1**: La app no pide nada a internet: las fuentes van empaquetadas. En
  la red de la mesa no suele haber internet.
- **RNF-2**: Los controles de navegacion miden al menos 44 x 44 px.
- **RNF-3**: Los botones de navegacion se usan con teclado, muestran el foco y
  marcan la seccion actual (`aria-current`).

## Criterios de aceptacion

- **CA-1**: Dada una ventana de 1440 x 900 conectada, veo la barra superior, el
  menu lateral con las diez secciones y las 16 tiras en Mezcla.
- **CA-2**: Dada una ventana de 390 px de ancho, veo la barra inferior en lugar
  del menu lateral y desde Mas llego a las otras seis secciones.
- **CA-3**: Dado que estoy en otra seccion, cuando vuelvo a Mezcla, los faders
  reflejan los cambios hechos en la mesa mientras tanto.
- **CA-4**: Dado un equipo sin internet, la app se ve con sus fuentes.
- **CA-5**: Desde el nombre de la mesa puedo desconectar y volver a conectar.

## Preguntas abiertas

- Ninguna. Se decidio mostrar las secciones sin hacer (RF-7).

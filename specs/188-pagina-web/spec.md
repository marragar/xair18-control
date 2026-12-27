# Spec 188: Pagina web de la aplicacion

- Issue: [#188](https://github.com/marragar/xair18-control/issues/188)
- Epica: ninguna
- Estado: borrador
- Autor: claude-code/opus-5.6, con Marco
- Fecha: 2026-12-27
- Depende de: [169-manual-usuario](../169-manual-usuario/spec.md) (mesa simulada y capturas)

## Problema

Quien oye hablar de la app solo encuentra el repositorio: no ve que hace, si le
sirve ni como descargarla, y el manual queda escondido entre el codigo.

## Historias de usuario

- Como musico o tecnico quiero ver y probar la app antes de instalarla.
- Como tecnico quiero saber que pasa en directo si se apaga el ordenador o se
  cae la red.
- Como usuario quiero llegar al manual y a la descarga en un clic.

## Alcance

### Incluido

- Una pagina en espanol: portada, «¿Y si algo falla en directo?», «Un sabado de
  bolo», lo que ve el musico, herramientas, descarga y autores.
- La app de verdad funcionando en la pagina, sobre la mesa simulada del manual.
- Publicacion en GitHub Pages.

### Excluido

- El manual en HTML: se enlaza al de GitHub, en otra pestana.
- Otros idiomas, analitica y dominio propio.

## Requisitos funcionales

- **RF-1**: La portada ensena una captura de la mezcla; al pulsarla, la sustituye
  la app con la mesa simulada, ya conectada.
- **RF-2**: En esa demo los medidores siguen a faders, mutes, envios y ganancia, y
  el principal y los buses suman lo que les llega. Las capturas y los videos del
  manual no cambian.
- **RF-3**: «¿Y si algo falla?» ensena que se corta y que sigue sonando en cada
  caso; se avanza con el scroll o pulsando.
- **RF-4**: «Un sabado de bolo» se recorre en horizontal, con acceso directo a
  cada momento.
- **RF-5**: Las herramientas van en desplegables por momento y cada una enlaza a
  su apartado del manual.
- **RF-6**: Se dice que no es oficial y que hay funciones sin probar con una mesa.

## Requisitos no funcionales

- **RNF-1**: Sin peticiones a terceros: letra, imagenes y codigo van en la pagina.
- **RNF-2**: La demo no se descarga hasta que se usa (la del musico, al acercarse).
- **RNF-3**: Con «reducir movimiento», o sin JavaScript, se lee todo igual.
- **RNF-4**: Se maneja con teclado y no desborda a 390 px.

## Criterios de aceptacion

- **CA-1**: Dada la demo abierta, cuando se silencia un canal, su medidor cae y el
  del principal baja; al mover su fader, el medidor sube o baja con el.
- **CA-2**: Dada la demo con todos los canales en mute, el principal queda a cero.
- **CA-3**: Servida desde `/xair18-control/`, no hay ningun error 404.
- **CA-4**: Todos los enlaces al manual llevan a un apartado que existe.

## Preguntas abiertas

- En la mesa de verdad los medidores de canal son antes del fader
  ([meters](../../docs/knowledge/protocol/meters.md)): la demo exagera a proposito.

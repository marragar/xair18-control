# 9. Si algo falla

[← Índice](README.md)

**[▶ Vídeo de este tema](https://github.com/marragar/xair18-control/releases/download/manual-videos/09-si-algo-falla.mp4)** (se descarga al pulsarlo)

**Lo primero: el sonido lo hace la mesa.** Si la aplicación se cierra, el
ordenador se apaga o se pierde la red, sigue sonando como estaba.

| Qué pasa | Dónde mirar |
|---|---|
| La app no encuentra la mesa | [No encuentra la mesa](#no-encuentra-la-mesa) |
| Arriba pone «no responde» | [La mesa no responde](#la-mesa-no-responde) |
| Un instrumento o micro no suena | [Un canal no se oye](#un-canal-no-se-oye) |
| Un músico no oye su monitor | [Un monitor no suena](#un-monitor-no-suena) |
| Un micro pita o algo distorsiona | [Pita o distorsiona](#pita-o-distorsiona) |
| No me deja mover un control | [No me deja cambiar algo](#no-me-deja-cambiar-algo) |
| Algo se mueve solo | [Algo cambia solo](#algo-cambia-solo) |
| He tocado algo y ahora suena mal | [Volver atrás](#volver-atrás) |
| Se ha cerrado la app | [Se ha cerrado la aplicación](#se-ha-cerrado-la-aplicación) |
| Un móvil de músico no carga | [Músicos: si no carga](08-musicos.md#si-no-carga) |

## No encuentra la mesa

Sigue los pasos de [Primeros pasos](01-primeros-pasos.md#si-la-mesa-no-aparece):
mesa encendida, misma red, **Buscar de nuevo** o escribir la IP. Además:

- Si el ordenador tiene una **VPN** conectada, apágala y prueba otra vez.
- En Windows, comprueba que el firewall deja pasar la aplicación.

## La mesa no responde

![La aplicación avisando de que la mesa no responde](img/09-no-responde.png)

Arriba, junto al nombre, pone **no responde**, y la campana lo avisa. Mientras
dure, lo que muevas en la app no llega a la mesa.

1. ¿La mesa y el router tienen corriente?
2. ¿Está bien el cable entre ellos?
3. ¿El ordenador sigue en esa wifi? A veces se cambia solo a otra.

Cuando vuelve, la aplicación **lo lee todo otra vez**: repasa lo que hubieras
tocado durante el corte. Si no vuelve, toca el nombre de la mesa arriba,
**Desconectar** y conecta de nuevo (la mesa puede haber cambiado de IP).

## Un canal no se oye

Mira en este orden:

![El previo de un canal con las cuatro cosas que mirar](img/09-entrada.png)

1. **Mute** del canal (1) y del **principal**. ¿Está subido el mando de los dos?
2. ¿Se mueve su medidor? Si **no**, no le llega señal:
   - **Entrada** (2): tiene que estar en **Analógica**. En **USB** escucha al
     ordenador, no a su conector. Pasa si se quedó puesta la
     [Prueba sin músicos](07-herramientas.md#prueba-sin-músicos).
   - El cable, el micro o el instrumento.
   - La **ganancia** (3) demasiado baja.
   - **48 V** (4), si es un micro de condensador o una caja de inyección activa.
3. Si el medidor **sí** se mueve pero no suena: prueba a quitar el **Gate**, y
   revisa en **Routing** por dónde sale el principal.

El **Solo** no quita nada de la sala: solo afecta a tus auriculares. La
aplicación no muestra los grupos **DCA** ni de mute de la mesa: si alguien los
usó desde otra app o desde otro equipo, míralo allí.

## Un monitor no suena

En **Escuchas**, elige el monitor:

1. ¿Su volumen está subido y sin **Mute**? Un monitor recién
   [copiado](04-monitores.md#copiar-un-monitor-en-otro) se queda en mute.
2. ¿Tiene subida la barra del canal que falta?
3. Si ese canal está en **Post fader**, bajarlo en la sala lo baja también en el
   monitor ([pre y post](04-monitores.md#un-canal-en-todos-los-monitores)).

## Pita o distorsiona

- **Pita (acople):** baja primero el mando de ese micro, o el volumen del
  monitor. Después, [Detector de acoples](07-herramientas.md#detector-de-acoples)
  para quitar la frecuencia.
- **Distorsiona:** casi siempre es la ganancia. Bájala en el previo del canal, o
  pulsa **Bajar** en el aviso «roza el máximo» del
  [Vigilante](07-herramientas.md#vigilante-y-avisos).

## No me deja cambiar algo

- **Modo concierto** puesto: arriba pone **En concierto**. Púlsalo y
  **Desbloquear**.
- Es un monitor **enlazado** como copia exacta: pulsa **Soltar**.
- El dispositivo está **bloqueado** en una escucha: **Salir del bloqueo**.

## Algo cambia solo

Mira primero en **Herramientas → Copias y registro → Quién ha tocado qué**: dice
si has sido **Tú**, el **móvil** de un músico u **Otra app**.

Si no es nadie, puede ser algo que dejaste puesto:

- Un [grupo](02-mezclar.md#grupos) o un
  [monitor enlazado](04-monitores.md#enlazar-monitores).
- Una [macro](07-herramientas.md#macros) que se dispara sola.
- [GainAssist](07-herramientas.md#gainassist), que mueve el mando al cambiar la
  ganancia.
- El detector de acoples en **Automático**.
- Una escena cargada desde la mesa o desde otra aplicación.

## Volver atrás

De lo más pequeño a lo más grande:

1. **Deshacer**, arriba: tu último cambio.
2. **Herramientas → [Qué ha cambiado](06-escenas.md#qué-ha-cambiado)**: devuelve
   solo lo que elijas.
3. Volver a cargar la [escena](06-escenas.md#escenas).
4. Poner una [copia](06-escenas.md#copias): se guarda una sola cada pocos
   minutos.

## Se ha cerrado la aplicación

El sonido no se corta. Ábrela otra vez: entra en la última mesa y conserva tus
ajustes, grupos y enlaces. Lo que hay que volver a encender es
**[Servir las escuchas](08-musicos.md#servir-las-escuchas)**.

**Plan B:** ten a mano en otro dispositivo la aplicación oficial de Behringer
(X AIR), por si el ordenador falla en mitad de un concierto.

## Mensajes en inglés

Algunos errores de conexión salen todavía en inglés:

| Mensaje | Qué significa |
|---|---|
| `timed out waiting for the mixer` | La mesa no ha contestado a tiempo |
| `not connected to the mixer` | No hay conexión con ninguna mesa |
| `transport error: …` | Problema de red del ordenador |

En los tres casos, revisa la red y vuelve a conectar.

## Si sigue fallando

Cuéntalo en
[las incidencias del proyecto](https://github.com/marragar/xair18-control/issues)
con:

- La versión de la app (**Ajustes → Versión**) y tu sistema.
- El modelo y firmware de la mesa (salen en la pantalla de conexión).
- Qué hiciste, qué esperabas y qué pasó.

Las incidencias son públicas: no pongas contraseñas ni datos personales.

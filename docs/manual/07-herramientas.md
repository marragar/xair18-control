# 7. Herramientas

[← Índice](README.md)

Las herramientas están en **Herramientas** (en el móvil, dentro de **Más**). Van
de una en una: elige en el menú de la izquierda. Ninguna es obligatoria; cada una
resuelve un problema concreto.

**Vídeos de este tema** (se descargan al pulsarlos):
[▶ Antes de tocar](https://github.com/marragar/xair18-control/releases/download/manual-videos/07-preparar.mp4) ·
[▶ Durante el concierto](https://github.com/marragar/xair18-control/releases/download/manual-videos/07-en-directo.mp4)

## ¿Cuál necesito?

| Me pasa esto | Herramienta | Momento |
|---|---|---|
| Tengo que decir qué se conecta y dónde | [Hoja de escenario](#hoja-de-escenario) | Antes del bolo |
| Ajustar la ganancia de 16 canales lleva mucho | [Ganancias guiadas](#ganancias-guiadas) | Prueba de sonido |
| Un micro o un monitor pita | [Detector de acoples](#detector-de-acoples) | Prueba y directo |
| Un instrumento se «pierde» detrás de otro | [Choques de frecuencias](#choques-de-frecuencias) | Prueba de sonido |
| La sala retumba o suena áspera | [Auto EQ de sala](#auto-eq-de-sala) | Al montar, sala vacía |
| Quiero ajustar la mezcla y no están los músicos | [Prueba sin músicos](#prueba-sin-músicos) | Después de un ensayo |
| No quiero tocar algo sin querer | [Modo concierto](#modo-concierto) | Directo |
| No quiero que se me pase un fallo | [Vigilante](#vigilante-y-avisos) | Directo |
| Hago siempre los mismos cambios juntos | [Macros](#macros) | Directo |
| Tengo que tocar la ganancia sin cambiar la mezcla | [GainAssist](#gainassist) | Directo |
| Charla o presentación con varios micros | [Automezcla de voces](#automezcla-de-voces) | Actos hablados |
| Tengo altavoces delante y detrás | [Panorama surround](#panorama-surround) | Montajes especiales |
| Dos músicos quieren el mismo monitor | [Copiar y enlazar escuchas](04-monitores.md#copiar-un-monitor-en-otro) | Prueba |
| Cambiar de sonido entre canciones | [Lista del concierto](06-escenas.md#la-lista-del-concierto) | Directo |
| Quiero el delay al ritmo de la canción | [Tempo para el delay](05-efectos.md#el-delay-al-tempo-de-la-canción) | Directo |
| «Antes sonaba de otra manera» | [Qué ha cambiado](06-escenas.md#qué-ha-cambiado) | Cuando sea |
| Quiero poder volver atrás | [Copias y registro](06-escenas.md#copias) | Siempre |

# Antes de tocar

## Hoja de escenario

**Para qué:** una lista en PDF de qué va en cada entrada y qué sale por cada
salida de monitor.

**Cuándo:** antes del concierto, para montar sin preguntar, o para mandarla a la
sala o al técnico que os vaya a recibir.

**Cómo:** ponle título y escribe qué se conecta en cada entrada (micro, caja de
inyección...). Los nombres, colores, símbolos y 48 V salen de tus canales.
**Guardar PDF** y, en el diálogo de imprimir, elige guardar como PDF.

![La hoja de escenario](img/07-hoja.png)

## Ganancias guiadas

**Para qué:** dejar la ganancia de cada canal en su sitio: con señal fuerte y sin
saturar. La app apunta a un pico de −12 dB.

**Cuándo:** **lo primero** de la prueba de sonido, antes de ecualizar y de hacer
monitores, porque cambiar la ganancia después lo mueve todo.

**Cómo:**

1. Que cada músico toque fuerte, como tocará de verdad, unos segundos.
2. Mira la propuesta de cada canal (**Subir** o **Bajar** tantos dB).
3. Aplícala canal a canal o con **Aplicar todas**.
4. Vuelve a medir: de una vez no corrige más de 12 dB.

![Las ganancias propuestas](img/07-ganancias.png)

**Ojo:** cuenta el pico más alto desde que empezaste; **Empezar de nuevo** lo borra.
Los canales que entran por USB no se miden. En una prueba de sonido desde cero,
deja **GainAssist** apagado, o los faders se moverán para compensar.

## Detector de acoples

**Para qué:** saber **qué frecuencia** está pitando y bajarla solo en ese punto,
en vez de bajar el monitor entero.

**Cuándo:**

- **En la prueba**, para «limpiar» los monitores: abre el micro, sube el monitor
  poco a poco y corta lo que vaya apareciendo. Ganas volumen antes de acoplar.
- **En directo**, como red de seguridad.

**Cómo:**

1. **Escuchar**: el monitor que te preocupa, o **Por turnos** (principal y los
   seis buses, unos segundos cada uno).
2. Elige qué hacer cuando encuentre algo:
   - **Avisar**: solo te lo dice.
   - **Proponer** (lo normal): aparece **Cortar 3 dB** y decides tú.
   - **Automático**: corta solo, cuando el pitido crece o es muy fuerte.
3. **Cortar como mucho** 3, 6 o 9 dB: el tope de cada zona.
4. **Vigilar ahora**. Mientras vigila, lo ves arriba estés donde estés.

![El detector con un acople en el monitor de la voz](img/07-acoples.png)

Cada corte queda en **Cortes hechos** y **Deshacer** lo devuelve.

**Ojo:** una nota larga y limpia puede parecer un acople; por eso conviene
**Proponer** si no conoces la sala. Solo vigila con la app abierta, y una señal
cada vez. No sustituye a colocar bien los monitores.

## Choques de frecuencias

**Para qué:** ver en qué zona se tapan dos instrumentos.

**Cuándo:** cuando subir el volumen no arregla que algo no se oiga: el bajo con
el bombo, la guitarra con la voz, el teclado con la guitarra.

**Cómo:** elige los dos canales, haz que toquen y pulsa **Medir**. Mide uno y
luego el otro, 5 segundos cada uno. Después baja un poco esa zona en **uno** de
los dos (**Canal → EQ**): normalmente en el que menos la necesite.

![El bombo y el bajo chocando en los graves](img/07-choques.png)

**Ojo:** no cambia nada por sí sola. Para antes el detector de acoples.

## Auto EQ de sala

**Para qué:** corregir lo que la sala y los altavoces hacen de más, ecualizando el
**principal**.

**Cuándo:** al montar en un sitio nuevo, con los altavoces en su posición final y
la sala en silencio. No sirve para los monitores.

**Necesitas** un micrófono de medición en un canal (si es de condensador, con sus
48 V) puesto donde estará el público.

**Cómo:**

1. **Silencia** el canal del micro: si suena por los altavoces, se acopla. La app
   no deja medir si está abierto.
2. Elige **Canal del micro** y **Curva**: plana, o con más graves y agudos suaves.
3. El ruido rosa puede salir del ordenador (conecta su salida de audio a la mesa
   y que suene por el principal) o ponerlo tú desde fuera. **Empieza con los
   altavoces bajos.**
4. **Empezar medición**, mira la propuesta y **Aplicar al principal** o
   **Descartar**.

![La corrección propuesta](img/07-autoeq.png)

**Ojo:** sustituye el ecualizador gráfico del principal y el paramétrico deja de
actuar. **Deshacer** lo deja como estaba. Mide un solo punto: escucha después y
retoca con el oído.

## Prueba sin músicos

**Para qué:** que la mesa «escuche» una grabación del ensayo en lugar de los
micros, y mezclar con calma.

**Cuándo:** para preparar un concierto o probar ecualización y efectos sin
reunir al grupo.

**Cómo:**

1. En el ensayo, graba los 16 canales por **USB** con un programa de grabación
   (esta app no graba ni reproduce). En **Routing → USB** se ve qué recibe el
   ordenador.
2. Otro día, conecta el ordenador a la mesa por USB, activa **Todos los canales
   desde el ordenador** y reproduce la grabación.
3. Al acabar, apágalo: cada canal vuelve a la entrada que tenía.

![La prueba sin músicos](img/07-prueba.png)

**Ojo:** con la entrada en USB, la ganancia del previo no actúa, así que no
ajustes ganancias de esta manera. Y apágalo antes de tocar en vivo, o los micros
no sonarán.

# Durante el concierto

## Modo concierto

**Para qué:** que no se cambie nada importante de un dedazo.

**Cuándo:** desde que acaba la prueba de sonido hasta que termina el concierto.

**Cómo:** **Modo concierto**, arriba a la derecha. Para salir, **En concierto** y
**Desbloquear**.

![El modo concierto en la pantalla de un canal](img/07-concierto.png)

Siguen funcionando faders, mutes, solos, envíos, la lista del concierto, las
macros y el tempo del delay. Se bloquea lo que se ajusta en la prueba: ganancia,
48 V, ecualizador, gate, compresor, efectos, routing, copias de escuchas... No
impide cambios hechos desde la mesa o desde otra aplicación.

**Ojo:** el detector de acoples sigue pudiendo cortar, que para eso está. Y
**Auto EQ de sala** tampoco se bloquea: no la uses en directo.

## Vigilante y avisos

**Para qué:** que te enteres de lo que va mal aunque estés mirando otra cosa.

**Cuándo:** durante todo el concierto. No hay que encender nada: los avisos salen
en la **campana** de arriba.

| Aviso | Qué pasa | Arreglo |
|---|---|---|
| **Roza el máximo** | Ha llegado a −3 dB en los últimos segundos | **Bajar** 3 dB de ganancia |
| **Casi no da señal** | El fader está abierto y no llega nada | **Ver canal**: cable, micro o pila |
| **Suena, pero está en mute** | Le llega señal y está silenciado | **Abrir** |

![El vigilante](img/07-vigilante.png)

La campana reúne además el aviso de que la mesa no responde, los mensajes de los
músicos, los móviles nuevos y los acoples. En **Ajustes** eliges de cuáles avisa.

![Los avisos de la campana](img/07-avisos.png)

**Ojo:** un instrumento que no está tocando en ese momento también sale como sin
señal. En **Modo concierto** no se puede **Bajar** la ganancia.

## Macros

**Para qué:** hacer varios cambios con un toque.

**Cuándo:** para cosas que repites: el **descanso** (silenciar voces y subir la
música), una **presentación** (abrir un micro y bajar el resto), un **solo**
(subir un instrumento unos dB y volver).

**Cómo:** **Nueva macro**, ponle nombre y añade pasos: elige **Qué hace**
(silenciar, abrir, poner o mover un fader o un envío), marca los canales y
**Añadir a la macro**. Cierra con **Listo** y úsala pulsando su nombre.
**Deshacer** la revierte entera.

![La macro del descanso](img/07-macro.png)

Con **Dispararla sola** salta cuando un fader cruza un nivel o un canal se abre o
se silencia. Por ejemplo, que la música se silencie al abrir el micro del
presentador.

**Ojo:** las macros se guardan en este dispositivo y solo se disparan solas con
la app abierta.

## GainAssist

**Para qué:** cambiar la ganancia sin que cambie lo que se oye: la app compensa el
fader, los envíos que salen antes del fader y los umbrales de gate y compresor.

**Cuándo:** a mitad de concierto, si un canal empieza a saturar o se queda corto
y ya tienes la sala y los monitores hechos.

**Cómo:** actívalo en **Herramientas → GainAssist** y cambia la ganancia como
siempre en **Canal**.

**Ojo:** solo compensa los cambios hechos desde esta app, no los de la mesa. No
actúa en canales por USB. Y en **Modo concierto** la ganancia está bloqueada:
sal de él para cambiarla.

## Automezcla de voces

**Para qué:** abrir solo el micro de quien habla y bajar los demás, para evitar
ruido y acoples sin estar pendiente.

**Cuándo:** charlas, mesas redondas, presentaciones. **No** con un grupo
cantando: bajaría los coros cuando canta la voz principal.

**Cómo:** activa **Automezcla**, marca los micros que hablan y, si alguien debe
mandar más (quien modera), súbele la **Prioridad**. La mezcla la hace la mesa.

![La automezcla con dos micros](img/07-automix.png)

## Panorama surround

**Para qué:** colocar un canal entre cuatro altavoces: izquierda, derecha, delante
y detrás.

**Cuándo:** solo si tu montaje tiene altavoces también detrás del público. Con dos
altavoces delante, usa el panorama normal.

**Cómo:**

1. Elige el canal y dos parejas de buses: **Delante** y **Detrás**.
2. Si lo pide, **enlaza** cada pareja, y sube algo el envío del canal a esos buses.
3. En **Routing**, saca cada bus por el conector de su altavoz.
4. Mueve **Izquierda / derecha** y **Detrás / delante**.

![El panorama surround](img/07-surround.png)

**Ojo:** gasta cuatro de los seis buses, que ya no sirven como monitores.

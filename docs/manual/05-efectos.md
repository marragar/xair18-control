# 5. Efectos y salidas

[← Índice](README.md)

**[▶ Vídeo de este tema](https://github.com/marragar/xair18-control/releases/download/manual-videos/05-efectos.mp4)** (se descarga al pulsarlo)

La mesa tiene **cuatro procesadores de efectos**, de **FX 1** a **FX 4**. Cada
uno lleva cargado un efecto (una reverb, un delay, un chorus...) y los canales le
mandan la parte de señal que quieras.

## Los efectos

Entra en **Efectos**.

![La pantalla Efectos con sus partes numeradas](img/05-efectos.png)

1. Los **cuatro procesadores**: elige cuál quieres ver.
2. **Cambiar efecto** abre el catálogo. Debajo están los ajustes del que hay
   cargado.
3. **Quién manda a este efecto** y cuánto. Si falta un canal, súbele el envío
   desde **Canal → Envíos** o desde los mandos de la mezcla.
4. **Vuelta a la mezcla**: cuánto se oye el efecto en la sala, con su **Mute**.

Los rangos de los ajustes todavía están por confirmar con la mesa, y la propia
pantalla lo avisa: fíate del oído.

## Cambiar de efecto

Pulsa **Cambiar efecto**. Puedes filtrar por familias, buscar por nombre y marcar
favoritos con la estrella.

![El catálogo de efectos](img/05-catalogo.png)

Antes de cargarlo pregunta, porque sustituye al que había y sus ajustes se pueden
perder.

### Si no conoces un efecto

Cada tarjeta tiene un botón **?**: cuenta qué es, en qué equipo real se inspira y
para qué se suele usar, sin cargar nada. Desde esa ficha puedes **Cargar** o
**Volver**. Del efecto ya cargado tienes lo mismo en **Qué es este efecto**,
también en modo concierto.

El dibujo de cada efecto recuerda a ese equipo: los compresores con sus vúmetros,
el órgano con su altavoz giratorio, la válvula encendida.

## El delay al tempo de la canción

En **Herramientas → Tempo para el delay**, pulsa **Marca aquí** al ritmo de la
canción, elige la figura y pulsa **Poner el delay de FX 2 a … ms** (saldrá el
número del procesador que tenga el delay).

![Marcando el tempo](img/05-tempo.png)

## Insertar un efecto en un canal

Además de mandarle señal, puedes hacer que un canal **pase entero** por un
procesador, por ejemplo por un de-esser para la voz. En **Canal → Insert**, elige
el procesador y actívalo. También valen los buses y el principal.

![El insert de la voz](img/05-insert.png)

Mejor usa un procesador que no estés usando como efecto de envío. Si otra tira ya
lo tiene insertado, la lista lo dice.

## Qué sale por cada conector

En **Routing → Salidas aux y LR** eliges qué mezcla sale por cada salida: un
monitor, el principal, un canal suelto...

![Las salidas aux, con el bus del subgrave en la sexta](img/05-salidas.png)

El cambio se oye **al momento**, sin preguntar. Si te equivocas, **Deshacer**.

### Un subgrave con su propio envío

1. Reserva un bus para él y ponle nombre, por ejemplo **Sub**, en **Canal**.
2. En **Salidas aux y LR**, saca ese bus por el conector donde está el
   subgrave.
3. En **Escuchas**, elige **Sub** y sube solo lo que deba sonar ahí.
4. Si quieres que siga a la sala cuando muevas un canal, pon esos envíos en
   **Post fader** (**Canal → Envíos**). Ojo: el botón **Escuchas en pre fader**
   también cambia este bus.

![El envío al subgrave: solo el bajo y el bombo](img/05-subgrave.png)

El bus manda esos canales enteros: comprueba que el subgrave, o su filtro, se
quede solo con los graves.

## Las otras pestañas de Routing

- **Entradas**: si cada canal escucha su conector o el ordenador (USB).
- **Ultranet**: los 16 canales para monitores personales.
- **USB**: lo que recibe el ordenador al grabar.
- **Enlaces estéreo**: dos tiras vecinas que se mueven como una. Al enlazar, la
  mesa puede copiar los ajustes de la primera en la segunda.

En **Modo concierto** puedes mover envíos y vueltas, pero no cambiar de efecto,
de insert ni de salidas.

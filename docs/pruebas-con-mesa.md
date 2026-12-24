# Pruebas con la mesa real

Lo que esta hecho pero no comprobado con una mesa o con aparatos de verdad,
reunido de las tareas sin marcar de `specs/`. El numero entre parentesis es la
spec, donde esta el detalle. Va **de lo mas arriesgado a lo menos**: si algo de
los primeros bloques falla, lo de despues puede no significar nada.

Al fallar algo, apuntar: que se hizo, que se esperaba, que paso y, si es de la
mesa, lo que imprime `cargo run -p xair-infra-osc --example sniff` (ver la skill
`verificar-con-mesa`). Un fallo por issue, con la etiqueta `bug`.

## Antes de empezar

- [ ] Guardar el estado de la mesa en un snapshot libre **desde la app oficial**,
      no desde esta: aqui las escenas son parte de lo que se prueba.
- [ ] PA apagado o muy bajo y auriculares fuera de las orejas en los bloques 2 y 4.
- [ ] Tener a mano otra app que controle la mesa (X AIR Edit o Mixing Station)
      para comparar y para mover cosas «desde fuera».
- [ ] Apuntar modelo y firmware de la mesa.
- [ ] Para los musicos: dos moviles (uno iPhone) y la IP del ordenador reservada
      en el router.

## 1. Lo basico (si falla, parar)

### Conexion

- [ ] La busqueda arranca sola y encuentra la mesa (052, 068).
- [ ] Escribiendo la IP se entra; una IP sin mesa avisa en unos 2 s (052).
- [ ] Desde el nombre de la mesa se puede desconectar y volver (067).
- [ ] Al reabrir la app vuelve a entrar sola (049).

### Mezcla

- [ ] Nombres, colores, paneos y faders coinciden con la mesa al conectar
      (012, 013).
- [ ] Los dB que ensena la app son los de la otra app, probar +10, 0, -10 y -30
      (027, 069).
- [ ] Faders y mute de entradas, buses, retornos, aux y Principal mueven la mesa
      y suenan (016, 017, 018).
- [ ] Los cambios hechos desde fuera se ven sin reconectar, tambien tras un par
      de minutos sin tocar nada y al volver de otra seccion (012-018, 067).
- [ ] Al arrastrar un fader no salta hacia atras (002).
- [ ] «Solo» y «Quitar solos» (014).
- [ ] Nombre y color cambiados aqui llegan a la mesa (012).
- [ ] Enlazar buses 1-2 en la mesa hace aparecer su paneo (016).

## 2. Lo que puede hacer dano o cambiar mucho el sonido

### Canal: previo

- [ ] Subir ganancia sube la de la mesa; los 48 V solo tras confirmar (015).
- [ ] Un canal alimentado por otra entrada no ensena previo (015).

### Escenas y copias (sin altavoces)

- [ ] Guardar una copia, cargar otra escena, poner la copia: vuelve todo y no
      queda nada sin poner. Anotar lo que tarda (046).
- [ ] Copia completa: cambiar el algoritmo de un efecto y sus parametros, un
      envio a FX, un insert, un enlace y la senal de un aux y de un USB; poner
      la copia y comprobar en la otra app que vuelve todo (164).
- [ ] Al poner un enlace que faltaba: que copia la mesa de una tira a la otra y
      si queda como en la copia (164).
- [ ] Al cambiar de algoritmo desde una copia entran todos los parametros, y
      cuanto tarda la lectura completa (164).
- [ ] «Que ha cambiado» > «Salidas»: devolverlas deja cada salida como estaba
      (164).
- [ ] Que contesta `/-snap/NN/scope`, si guardar encima lo cambia y que marca
      llevan ganancia y 48 V (045).
- [ ] «Que ha cambiado» tras cargar una escena: cuanto tarda y si afecta a los
      medidores o a otra app conectada (085).
- [ ] Copias automaticas y registro durante un ensayo, con otra app conectada
      (086).
- [ ] Lista del concierto: pasar de cancion (081).

### Cambios de muchos valores a la vez

- [ ] Una macro larga llega entera (063).
- [ ] Copiar gate, compresor y EQ a varios canales llega entero (061).
- [ ] Copiar una escucha a varios buses no pierde mensajes (060).
- [ ] Aplicar un preset no pierde valores, y suena razonable (074).
- [ ] Deshacer, con otro aparato moviendo el mismo control (071).

### GainAssist y automezcla

- [ ] Con GainAssist, subir y bajar la ganancia no cambia lo que se oye en la
      Principal ni en las escuchas; anotar cuanto tarda en compensar (059).
- [ ] GainAssist en una pareja enlazada (059).
- [ ] Automezcla: dos micros se reparten de verdad; rango de `automix/weight`,
      grupos y `amixenable` (080).

### Topes de los musicos

- [ ] Con tope 0 dB o -6 dB, desde el movil no se puede pasar de ahi (077).
- [ ] «Mas de mi»: oir si los pasos de 2 y 1 dB y la entrada a -30 dB sirven
      (100).
- [ ] Ojo: el volumen general del musico **no tiene tope** (ADR 0010).

## 3. Direcciones que nunca se han confirmado

### Canal

- [ ] Low-cut en 20, 100 y 400 Hz; trim en -18, 0 y +18 dB; polaridad (022).
- [ ] Gate: **orden de los modos**, extremos, lista de fuentes y filtros (023).
- [ ] Compresor: ratios, paso de la mezcla, extremos y forma del knee (024).
- [ ] EQ: orden de los tipos, sentido del Q y si actua en shelves y cortes (025).
- [ ] EQ y dinamica de buses y Principal, con las bandas 5 y 6 (026).
- [ ] Insert: se lee y escribe, lista de huecos, dos tiras en el mismo hueco y
      envios a un procesador usado como insert (029).
- [ ] Fuente USB de una entrada (054).

### Envios y escuchas

- [ ] Cambiar un envio cambia lo que suena en ese bus: entradas, aux y retornos
      (027, 047).
- [ ] Con buses enlazados, si el envio a uno mueve el del otro (027).
- [ ] Envios a FX1-FX4 en ese orden, tambien desde el aux (028).

### Efectos

- [ ] Leer y cambiar el efecto de cada procesador; si al cambiar se reinician los
      parametros y si todos caben en los cuatro (036, 037).
- [ ] Nombres, rangos y escalas contra la pantalla de la otra app: reverbs (038),
      delays (039), modulacion (040), dinamica y EQ (041) y resto (042).
- [ ] Dudas concretas: parametros de «Mood filter» (037, 040), orden de bandas de
      los GEQ (041), de-esser estereo (041), primer parametro del 3-tap (039).
- [ ] El tempo del delay suena al tempo marcado (042, 082).

### Routing

- [ ] Fuente de las salidas aux, Principal, Ultranet y USB cambia lo que sale por
      cada una (055, 056, 057).
- [ ] Enlaces estereo de canales y buses, y que ajustes copia la mesa (058).

### Medidores

- [ ] Cada tira, entrada, USB y salida mueve su medidor y no otro (020, 030, 031,
      033).
- [ ] Entrada y salida de cada efecto (032).
- [ ] Saturando una entrada a proposito, que nivel marca el aviso de pico (034).
- [ ] Reduccion de gate y compresor: signo, orden y que manda si estan quitados
      (035).

## 4. Herramientas

- [ ] Detector de acoples: las 100 bandas van de 20 Hz a 20 kHz, y el umbral se
      ajusta bien con un micro (064).
- [ ] Ganancias guiadas: el pico coincide con lo que se toca, tambien en mute y
      con puerta (078).
- [ ] Choques de frecuencias: un tono conocido sale donde toca; con instrumentos,
      si el umbral sirve (079).
- [ ] Analizador: cada tira elegida y bandas correctas (075).
- [ ] Auto EQ de sala, **empezando muy bajo**: el ruido suena, por cable se ve
      plano y con micro de medicion propone algo sensato (065).
- [ ] Panorama surround con cuatro cajas (066).
- [ ] Vigilante: avisa de «suena en mute» y en un ensayo no avisa de mas (083).
- [ ] Prueba sin musicos: grabar un ensayo y reproducirlo (084).
- [ ] Avisos automaticos: apagar la mesa, un acople y un canal en mute; sale la
      notificacion del sistema (102).

## 5. Musicos, con moviles de verdad

- [ ] El QR se escanea con Android y con iPhone y abre la escucha (076, 077).
- [ ] Los faders y graficos se manejan bien con el dedo y desplazar la pantalla no
      mueve ningun nivel (025, 026, 053, 070).
- [ ] Cerrar la app, abrirla y servir: los moviles vuelven solos, con sus
      permisos (160).
- [ ] Al entrar un movil nuevo sale un aviso en la campana (157).
- [ ] «Avisar al tecnico» llega y el aviso se ve lo bastante (101).
- [ ] Cortafuegos en el sistema que vayais a usar (076).
- [ ] Alcance del wifi desde donde toca cada uno y desde la mesa de mezcla.

## 6. Sin mesa

- [ ] Publicar la primera version; probar los instaladores en Windows y Linux y
      que desde ellos se sirven las escuchas (076, 131).
- [ ] Secretos de firma en el repo y actualizacion entre dos versiones reales
      (132, `docs/publicar-version.md`).
- [ ] «Guardar PDF» de la hoja de escenario (087) y «Abrir otro archivo» en copias
      (046).
- [ ] Atajos en Windows y Linux con teclado espanol (072).
- [ ] La app se ve fluida con los medidores en marcha (020).
- [ ] Los dibujos se parecen a los de la maqueta (103).

## Al terminar

- Dejar la mesa como estaba (el snapshot del principio).
- Pasar a `stable` en `docs/knowledge/` lo comprobado, con su entrada en
  `log.md`, y marcar las tareas en `specs/`.

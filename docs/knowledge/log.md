# Directory Update Log

## 2026-12-26

* **Efectos** (spec 179): anotado en que equipo se inspira cada algoritmo, segun la wiki de la comunidad ([efectos](/protocol/effects.md)).

## 2026-12-24

* **Avisos** (spec 102): la app da la mesa por perdida tras 3 s sin `/meters/1`, sin probar ([medidores](/protocol/meters.md)).
* **Automezcla** (spec 080): la app usa `automix/group`, `automix/weight` y `/config/amixenable/X`, sin probar; las fuentes no coinciden en el rango del peso ([procesado](/protocol/channel-processing.md)).
* **Ganancias guiadas** (spec 078): la app toma el pico de cada entrada de `/meters/1`; falta ver si se mide antes del mute y de la puerta ([medidores](/protocol/meters.md)).
* **Surround** (spec 066): la app escribe el paneo de envio en el bus impar de una pareja enlazada y el mismo nivel en los dos, sin probar ([procesado](/protocol/channel-processing.md)).
* **Envios USB** (spec 057): la app lee y escribe `usb/NN/src`, sin probar ([routing](/protocol/routing.md)).
* **Ultranet** (spec 056): la app lee y escribe `p16/NN/src`, sin probar ([routing](/protocol/routing.md)).
* **Salidas** (spec 055): tabla de senales de la principal y de Ultranet, y la app lee y escribe las aux y la principal, sin probar ([routing](/protocol/routing.md)).
* **Fuente del canal** (spec 054): la app lee y escribe `preamp/rtnsw`, sin probar la escritura ([routing](/protocol/routing.md)).
* **Registro de cambios** (spec 086): ventana que se da por parte de una escena cargada desde otra app, sin medir ([escenas](/protocol/snapshots.md)).
* **Alcance de las escenas** (spec 045): que indice de las 59 marcas es cada bloque, del documento oficial y sin probar ([escenas](/protocol/snapshots.md)).
* **Espectro** (spec 075): la app elige la senal con `/-stat/rta/source` y pinta `/meters/4`; la numeracion a partir de los retornos es una suposicion ([medidores](/protocol/meters.md)).
* **Buses y LR** (spec 026): la app usa las 6 bandas, `eq/mode`, las 31 bandas de `geq` y `dyn`, sin probar con la mesa ([procesado](/protocol/channel-processing.md)).
* **Verificado** (2026-12-24): guardar, renombrar, cargar y borrar [escenas](/protocol/snapshots.md), y poner una copia.
* **Verificado** (2026-12-24): escritura del [procesado de canal](/protocol/channel-processing.md) en una entrada y [rafagas](/protocol/osc-transport.md) sin perdidas.
* **Verificado** (2026-12-24, solo lectura): orden de `gate/mode` por su valor de fabrica, formato y caducidad de los [medidores](/protocol/meters.md) y direcciones de [escenas](/protocol/snapshots.md).
* **Resto de efectos** (spec 042): descritos los combinados, el combinator, los de color, amplis y pitch; quedan descritos los 61, ninguno probado con la mesa ([efectos](/protocol/effects.md)).
* **Dinamica y ecualizacion** (spec 041): descritos los algoritmos 27 a 38 y 41 a 47 sin probar con la mesa; las bandas de los GEQ son una suposicion ([efectos](/protocol/effects.md)).
* **Modulacion** (spec 040): descritos los algoritmos 13 a 20 sin probar con la mesa; el mood filter tiene 14 parametros segun el codigo de Maillot, no 8 ([efectos](/protocol/effects.md)).
* **Delays** (spec 039): descritos 3-tap, 4-tap y modulation delay con los rangos de Maillot, sin probar con la mesa ([efectos](/protocol/effects.md)).
* **Reverbs** (spec 038): descritos los parametros de los algoritmos 1 a 9 con los rangos de Maillot, sin probar con la mesa; en algunos la fuente se contradice ([efectos](/protocol/effects.md)).
* **Enlaces estereo** (spec 058): la app escribe `/config/chlink` y `/config/buslink` y lee tambien el de las entradas. La escritura no se ha probado con la mesa ([routing](/protocol/routing.md)).
* **Insert** (spec 029): la app lee y escribe `.../insert/sel` e `insert/on` en entradas, buses y master con las listas de Maillot. Sin probar con la mesa ([procesado de canal](/protocol/channel-processing.md)).
* **Efectos** (spec 037): la app lee y escribe `/fx/N/par/NN` (float 0..1 o entero) y describe Hall y Stereo delay con los rangos de Maillot. Sin probar con la mesa ([efectos](/protocol/effects.md)).

## 2026-12-23

* **Update**: la app tambien separa 10 ms cada consulta de la ultima escritura ([transporte](/protocol/osc-transport.md)) y deja 200 ms tras guardar, renombrar o borrar una escena ([escenas](/protocol/snapshots.md)). Sin medir con la mesa.
* **Update**: no hay forma publicada de leer una escena sin cargarla ([escenas](/protocol/snapshots.md), spec 085): se compara con el estado al cargarla.
* **Update**: la app guarda la mesa en un archivo y la recupera ([escenas](/protocol/snapshots.md), spec 046). Sin probar con la mesa.
* **Update**: la app lista, carga, guarda, renombra y borra escenas con `/-snap/...` ([escenas](/protocol/snapshots.md), specs 043 y 044). Sin probar con la mesa.
* **Update**: la app separa 10 ms sus escrituras ([transporte](/protocol/osc-transport.md), spec 074): un preset son unos 45 valores seguidos. Falta comprobar con la mesa que baste.
* **Update**: la app lee y cambia compresor y EQ de 4 bandas (specs 024 y 025) y pide `/meters/6`, lo que bajan gates y compresores ([medidores](/protocol/meters.md), spec 035). Sin probar con la mesa: paso de `dyn/mix`, orden de `eq/N/type` y signo de `/meters/6`.
* **Update**: listas y pasos de [procesado de canal](/protocol/channel-processing.md) y tablas de fuentes de [routing](/protocol/routing.md), de un programa de la comunidad. El orden de los modos del gate no coincide entre fuentes.
* **Update**: la app lee y cambia low-cut, trim de USB y polaridad (spec 022). Sin probar con la mesa.
* **Update**: la app pide y descifra `/meters/1`, `/2`, `/3` y `/5` ([medidores](/protocol/meters.md), specs 030 a 033). Orden de bytes, de aux y de retornos sin verificar. `sniff --meters N` los ensena.
* **Efectos** (spec 036): la app lee y escribe `/fx/N/type` como entero 0..60 y muestra la tabla de algoritmos. Sin probar con la mesa ([efectos](/protocol/effects.md)).
* **Envios a efectos** (spec 028): la app lee y escribe `/ch/NN/mix/07..10/level` y `/tap` como FX1-FX4, y en `/rtn/aux` por analogia. Sin probar con la mesa ([procesado de canal](/protocol/channel-processing.md)).
* **Envios** (spec 027): la app lee y escribe `/{ch,rtn}/.../mix/01..06/level` y `/tap`. En retornos y aux, por analogia: sin verificar ([procesado de canal](/protocol/channel-processing.md)).
* **Update**: la app lee y cambia `/headamp/NN/{gain,phantom}` (spec 015) suponiendo `insrc` = canal - 1. Sin probar con la mesa.
* **Update**: la app muestra aux in y retornos FX por `/rtn` (spec 018). Sin verificar.
* **Update**: la app controla los 6 buses y lee su enlace (spec 016). Direcciones `/bus/N` sin verificar.
* **Update**: la app controla el master por `/lr` (spec 017). Direcciones sin verificar.
* **Update**: solo de las entradas y «quitar solos» en la app (spec 014). Sin probar con la mesa.
* **Update**: la app lee y escribe el paneo de las entradas (spec 013). La escritura no se ha probado con la mesa.
* **Update**: la app lee y escribe nombre y color de las entradas (spec 012). La escritura no se ha probado con la mesa.
* **Update**: [descubrimiento](/protocol/discovery.md): la app pregunta tambien a `192.168.1.1` en cada busqueda y permite escribir la IP (spec 052). Sin probar con la mesa.

## 2026-12-09

* **Verificado**: tabla del punto de envio (`tap` 0..5), solo (`/-stat/solosw/NN` y `/-stat/solo`, ambos notificados) y entrada USB del aux in. El routing de las salidas aux sigue sin capturar.
* **Verificado** con la mesa y el ejemplo `sniff`: ganancia de preamp (lineal -12..+60 dB, pasos de 0,5 dB), panorama, envios a buses y efectos y su punto de envio, color (0..15), low-cut y entrada USB en [procesado de canal](/protocol/channel-processing.md); existen las direcciones de [routing](/protocol/routing.md) y de enlaces estereo. La mesa descarta consultas en rafaga ([transporte](/protocol/osc-transport.md)) y los eventos pueden llegar duplicados ([keepalive](/protocol/keepalive.md)).
* **Update**: nuevos conceptos [routing](/protocol/routing.md) y [herramientas de Mixing Station](/reference/mixing-station-tools.md): casi todas son logica de la app (se pueden implementar aqui); RF devices y SuperRack dependen de equipos o programas externos.
* **Update**: nuevos conceptos en `draft` a partir de documentacion: [procesado de canal](/protocol/channel-processing.md), [efectos](/protocol/effects.md) (61 algoritmos), [medidores](/protocol/meters.md) y [escenas](/protocol/snapshots.md). Medidores y escenas salen del documento oficial de Music Group; procesado y efectos, de fuentes de la comunidad.
* **Update**: nuevo concepto [app en movil y tablet](/platform/mobile.md): Android se compila desde Windows; iOS necesita un Mac y el broadcast en iOS necesita un permiso especial de Apple.

## 2026-12-08

* **Verificado**: primera prueba con hardware real (XR18V2, firmware 1.19, modo punto de acceso en `192.168.1.1`).
* **Update**: [descubrimiento](/protocol/discovery.md) pasa a `stable`. En Windows hay que enviar `/xinfo` desde cada interfaz: con Ethernet y Wi-Fi en la misma subred, el broadcast sin ligar no llega a la mesa. El modelo real es `XR18V2`.
* **Update**: [keepalive](/protocol/keepalive.md) y [direcciones de canal](/protocol/channel-addresses.md) pasan a `stable`. Los cambios hechos desde Mixing Station llegan como eventos, y las respuestas a nuestras consultas tambien aparecen en el flujo de eventos.
* **Verificado**: la [curva del fader](/protocol/fader-curve.md) pasa a `stable`. Los dB que muestra la app coinciden con Mixing Station.
* **Verificado**: mover faders y mute desde la app cambia la mesa, y la suscripcion sigue viva tras un minuto en reposo (spec 002, CA-1 a CA-5).


* Creado el bundle con los conceptos iniciales del protocolo: transporte OSC, descubrimiento (`/xinfo`), keepalive (`/xremote`), direcciones de canal y curva de fader.
* Creado el glosario.
* Todo el contenido en `status: draft`: escrito a partir de documentacion comunitaria, sin verificar con un XR18 real.

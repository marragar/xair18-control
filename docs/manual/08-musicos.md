# 8. Músicos desde el móvil

[← Índice](README.md)

Vídeos (se descargan al pulsarlos):

- **[▶ Para quien mezcla: servir las escuchas](https://github.com/marragar/xair18-control/releases/download/manual-videos/08-invitar.mp4)**
- **[▶ Para el músico: tu escucha en el móvil](https://github.com/marragar/xair18-control/releases/download/manual-videos/08-movil.mp4)**

Cada músico abre su **escucha** (su monitor) en el navegador de su móvil y se la
ajusta. No instala nada, sirve en Android y en iPhone, y solo puede tocar lo
suyo: ni la sala, ni los otros monitores, ni las ganancias.

Para dar a cada músico: **[la hoja de los músicos](hoja-musicos.md)**, una sola
página.

## Antes: la red

Los móviles hablan con **tu ordenador**, no con la mesa. Así que:

- El ordenador tiene que estar encendido, con la aplicación abierta y conectada.
- Los móviles tienen que estar **en la misma red que el ordenador**.
- Esa red tiene que llevar **contraseña** y no ser la del público. La conexión
  de los móviles no va cifrada.

Lo más sencillo es que los músicos usen la wifi del router de la mesa, pero
entonces cualquiera de ellos podría controlar **toda la mesa** con otra
aplicación. Lo más seguro es una wifi aparte para ellos, con el ordenador
conectado a las dos (por ejemplo, por cable a la mesa y por wifi a la de los
músicos). Una red «de invitados» no suele valer: no deja que un móvil llegue a
otro equipo.

## Servir las escuchas

Entra en **Músicos**.

![La pantalla Músicos con sus partes numeradas](img/08-servir.png)

1. **Servir las escuchas**: enciéndelo. Hay que hacerlo cada vez que abras la
   aplicación.
2. Elige el monitor. Debajo de cada nombre se ve quién lo está usando.
3. **El código QR** de ese monitor. El músico lo escanea con la cámara y se le
   abre su escucha. Si no puede, usa **Copiar** y mándale la dirección.
4. **Lo suyo**: marca los canales de ese músico (su micro, su instrumento). Le
   salen los primeros y son lo que sube su botón **Más de mí**.

Cada monitor tiene su propio código: enseña a cada músico el suyo.

**Si tu ordenador está en dos redes**, debajo de la dirección hay una lista para
elegir cuál. Elige la de la wifi de los músicos **antes de enseñar el código**, y
compruébalo cada vez que vuelvas a esta pantalla: la primera que propone es la
de la mesa.

## Qué puede tocar cada uno

Cuando un móvil entra, aparece debajo de **Lo suyo**.

![Los permisos de un móvil conectado](img/08-permisos.png)

- **Puede tocar su volumen general**: el de todo su monitor, con su **Mute**. De
  entrada, sí.
- **Hasta dónde puede subir cada canal**: **−6 dB**, **0 dB** (de entrada) o
  **Sin tope**. Lo que ya esté por encima del tope solo lo puede bajar.

El tope es de cada canal, **no del volumen general**: con auriculares de
botón, piensa si conviene quitarle ese permiso.

## Pausar, quitar y olvidar

| Botón | Qué hace | Cuándo usarlo |
|---|---|---|
| **Pausar** | Ese móvil no puede ver ni tocar nada hasta **Dejar entrar** | Está tocando cosas en mal momento |
| **Quitar acceso** | Lo saca; los demás siguen dentro | Ya no debe entrar |
| **Olvidar a todos** (abajo del todo) | Saca a todos | Cambia el grupo o acaba el festival |

Los tres **cambian el código QR** de los monitores afectados: el que tuvieras
impreso o enviado deja de valer.

La aplicación recuerda los móviles, sus permisos y los códigos aunque la cierres:
la próxima vez, enciende **Servir las escuchas** y los músicos entran solos. Si
uno escanea un código **nuevo**, cuenta como un móvil nuevo y vuelve a los
permisos de entrada.

## Cuando un músico avisa

Desde el móvil puede mandar **No me oigo**, **Hay un pitido**, **Está muy alto**
o **Necesito ayuda**. La campana de arriba se pone en ámbar con el mensaje, estés
en la pantalla que estés.

![El aviso de un músico en la pantalla Músicos](img/08-aviso.png)

En **Músicos**, **Ir a su escucha** te lleva a su monitor, y **Visto** quita el
aviso (también en su móvil).

La campana avisa además cuando **entra un móvil nuevo**: si no esperabas a
nadie, mira quién es. Las dos cosas se pueden apagar en **Ajustes**.

Lo que cambia cada móvil queda apuntado en
[el registro](06-escenas.md#quién-ha-tocado-qué).

## Si no carga

- ¿El móvil está en la misma wifi que el ordenador, y con la dirección de esa
  red elegida?
- ¿El cortafuegos del ordenador deja pasar el puerto que dice la pantalla
  (normalmente el 8080)?
- ¿Sigue encendido **Servir las escuchas**?
- Si el ordenador ha cambiado de dirección, los códigos de antes ya no llevan a
  él: que escaneen otra vez. Reservar la dirección del ordenador en el router lo
  evita.

Si cierras la aplicación o se pierde la red, **el sonido sigue igual**; lo único
que no pueden hacer es ajustar hasta que vuelva.

---

¿Prefieres dejarle a un músico un dispositivo tuyo en vez de usar su móvil? Ver
[Dejar el dispositivo a un músico](04-monitores.md#dejar-el-dispositivo-a-un-músico).

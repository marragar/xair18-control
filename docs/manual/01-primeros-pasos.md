# 1. Primeros pasos

[← Índice](README.md)

**[▶ Vídeo de este tema](https://github.com/marragar/xair18-control/releases/download/manual-videos/01-primeros-pasos.mp4)** (1 minuto; se descarga al pulsarlo)

## Antes de empezar

Necesitas:

- La mesa X Air 18, encendida.
- Un ordenador con Windows, macOS o Linux.
- Que los dos estén **en la misma red**. Hay dos formas:
  - **Con un router** conectado a la mesa con un cable. Es la recomendable en
    directo: llega más lejos y aguanta mejor.
  - **Con la wifi de la propia mesa.** Sirve para ensayar o estando cerca.

## Instalar

Descarga el archivo de tu sistema desde la
[última versión publicada](https://github.com/marragar/xair18-control/releases/latest).

| Sistema | Archivo | Qué hacer |
|---|---|---|
| Windows | el que acaba en `-setup.exe` | Abrirlo. Si dice «Editor desconocido», pulsa *Más información* → *Ejecutar de todas formas*. |
| macOS | el que acaba en `.dmg` | Abrirlo y arrastrar la app a *Aplicaciones*. Si no deja abrirla, permítela en *Ajustes del sistema* → *Privacidad y seguridad*. |
| Linux | el `.AppImage` | Darle permiso de ejecución y abrirlo. También hay `.deb` y `.rpm`. |

La primera vez, **Windows preguntará si permites la app en el firewall**:
permítela en redes privadas. Si no, no encontrará la mesa.

Cuando haya una versión nueva, la app lo avisa arriba y se actualiza con el
botón **Actualizar**. No lo hagas en mitad de un concierto: se cierra y vuelve a
abrirse.

## Conectar con la mesa

Al abrir la app, busca la mesa sola. Cuando aparezca, pulsa **Conectar**.

![La mesa encontrada, con el botón Conectar](img/01-elegir-mesa.png)

La próxima vez entrará directamente en esa mesa.

### Si la mesa no aparece

1. Comprueba que está encendida y que el ordenador está en su red.
2. Pulsa **Buscar de nuevo**.
3. Si sigue sin salir, escribe su dirección IP y pulsa **Conectar**. Con la wifi
   de la propia mesa es `192.168.1.1`. Con un router, mírala en la lista de
   equipos conectados del router.

![Ninguna mesa encontrada y la IP escrita a mano](img/01-escribir-ip.png)

## La pantalla principal

![La pantalla de mezcla con sus partes numeradas](img/01-mezcla.png)

1. **Menú**: las distintas pantallas. Ahora estás en *Mezcla*.
2. **Capas**: qué canales se ven. *Entradas*, *Retornos*, *Buses*, *Mi capa*
   (los que tú elijas) y *Grupos*.
3. **Un canal**, con su nombre y su color. Toca el nombre para ajustarlo a fondo.
4. **Principal (LR)**: el volumen de todo lo que sale a la sala. Siempre a la
   vista.
5. **Conexión**: a qué mesa estás conectado. Tócala para cambiar de mesa o
   desconectar.
6. **Deshacer**: recupera lo anterior si te equivocas.

### Lo básico

- **Subir o bajar un canal:** arrastra su mando. Solo se mueve si lo agarras,
  para evitar saltos sin querer.
- **Dejarlo a 0 dB:** toca dos veces el mando.
- **Silenciarlo:** pulsa **Mute**. Se queda en rojo hasta que lo pulses otra vez.
- **Ver los canales que no caben:** desliza las tiras hacia un lado, o usa la
  rueda del ratón.

Todo lo que cambies se cambia en la mesa al momento, y lo que se cambie desde
otro sitio aparece también aquí.

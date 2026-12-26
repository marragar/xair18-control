# 4. Monitores

[← Índice](README.md)

**[▶ Vídeo de este tema](https://github.com/marragar/xair18-control/releases/download/manual-videos/04-monitores.mp4)** (se descarga al pulsarlo)

Cada **monitor** (cuña o auriculares de un músico) es un bus de la mesa, del
**B1** al **B6**, con su propia mezcla. En la aplicación se llaman **escuchas**.

Un bus no tiene por qué ser un monitor: si uno va a un subgrave u otro equipo,
sus envíos se ajustan igual. Nada de esto necesita móviles conectados.

## Ajustar un monitor

Entra en **Escuchas**.

![La pantalla Escuchas con sus partes numeradas](img/04-escuchas.png)

1. **¿De quién?**: elige el monitor.
2. **Volumen** del monitor entero, con su **Mute**.
3. **Cuánto se oye cada canal** en ese monitor. Por ejemplo, para que quien
   canta se oiga más, sube la barra **Voz** en su monitor.
4. **Bloquear en esta**: deja el dispositivo solo para este monitor (más abajo).

Lo que muevas aquí no cambia lo que suena en la sala.

También puedes ajustar los monitores con los mandos de la mezcla, eligiendo
**B1** a **B6** arriba ([Mezclar](02-mezclar.md#mandar-a-monitores-y-efectos)).

## Un canal en todos los monitores

En **Canal → Envíos** ves a la vez cuánto manda un canal a cada monitor y a cada
efecto.

![Los envíos del canal de la voz](img/04-envios-canal.png)

A la derecha de cada envío se elige desde dónde sale la señal:

- **Pre fader**: el mando del canal en la mezcla de la sala no cambia el monitor.
  Es lo normal en monitores. El botón **Escuchas en pre fader** lo pone en los
  seis de golpe.
- **Post fader**: si bajas el canal en la sala, baja también ahí. Es lo normal
  en los efectos (**Efectos en post fader**).

## Copiar un monitor en otro

Útil cuando dos músicos quieren oír casi lo mismo. Ve a **Herramientas → Copiar
y enlazar escuchas**.

![Copiando el monitor de la voz en el del coro](img/04-copiar.png)

1. En **Desde**, elige el monitor que quieres copiar, o **Principal** para partir
   de la mezcla de la sala.
2. En **Hacia**, elige uno o varios monitores.
3. Pulsa **Copiar una vez** y confirma con **Sí, hacerlo**.

El destino **queda en mute**, para que nadie reciba un susto: quítaselo en
**Escuchas** cuando vayas a usarlo. **Poner destino a cero** apaga todos sus
envíos.

Se copia cuánto se oye cada canal, no el volumen del monitor. **No se puede
deshacer.**

## Enlazar monitores

Con **Enlazar**, el destino sigue al origen mientras trabajas. Hay dos tipos:

- **Copia exacta**: el destino queda igual que el origen y no se puede tocar.
- **Mantener diferencias**: si subes 3 dB en el origen, el destino sube 3 dB
  desde donde estuviera, y puedes retocarlo.

El monitor enlazado lo avisa arriba, con un botón **Soltar**.

![El monitor del coro siguiendo al de la voz](img/04-enlazada.png)

Los enlaces los mantiene **esta aplicación**, no la mesa:

- Solo funcionan mientras está abierta y conectada.
- Solo se copia lo que muevas tú desde ella. Lo que mueva un músico desde su
  móvil, u otra aplicación, no.

En **Modo concierto** no se puede copiar ni enlazar.

## Dejar el dispositivo a un músico

En **Escuchas**, elige su monitor y pulsa **Bloquear en esta**. La pantalla pasa
a ser solo la suya, y sigue así aunque se cierre la aplicación.

![Un dispositivo bloqueado en el monitor de la voz](img/04-bloqueada.png)

- **Más de mí** sube un poco lo suyo y baja un poco el resto. **Menos de mí**,
  al revés.
- Para que aparezcan esos botones hay que decir cuál es su canal: en
  **Músicos**, elige su monitor y márcalo en **Lo suyo**. No hace falta encender
  **Servir las escuchas**.
- Para volver: **Salir del bloqueo** y **Salir**. No pide contraseña, así que
  evita que toque lo demás sin querer, pero no lo impide.

Si un dispositivo es siempre del mismo músico, en **Ajustes → Quién lo usa**
elige **Músico** y **Su escucha**: al conectar entrará ahí directamente.

Para que cada músico use su propio móvil, sin dejarle tu ordenador, está
[Músicos desde el móvil](08-musicos.md).

# Directory Update Log

## 2026-12-08

* **Verificado**: primera prueba con hardware real (XR18V2, firmware 1.19, modo punto de acceso en `192.168.1.1`).
* **Update**: [descubrimiento](/protocol/discovery.md) pasa a `stable`. En Windows hay que enviar `/xinfo` desde cada interfaz: con Ethernet y Wi-Fi en la misma subred, el broadcast sin ligar no llega a la mesa. El modelo real es `XR18V2`.
* **Update**: [keepalive](/protocol/keepalive.md) y [direcciones de canal](/protocol/channel-addresses.md) pasan a `stable`. Los cambios hechos desde Mixing Station llegan como eventos, y las respuestas a nuestras consultas tambien aparecen en el flujo de eventos.
* **Verificado**: la [curva del fader](/protocol/fader-curve.md) pasa a `stable`. Los dB que muestra la app coinciden con Mixing Station.
* **Verificado**: mover faders y mute desde la app cambia la mesa, y la suscripcion sigue viva tras un minuto en reposo (spec 002, CA-1 a CA-5).


* Creado el bundle con los conceptos iniciales del protocolo: transporte OSC, descubrimiento (`/xinfo`), keepalive (`/xremote`), direcciones de canal y curva de fader.
* Creado el glosario.
* Todo el contenido en `status: draft`: escrito a partir de documentacion comunitaria, sin verificar con un XR18 real.

# Directory Update Log

## 2026-12-09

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

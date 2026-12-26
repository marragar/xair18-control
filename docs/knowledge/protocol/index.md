# Protocolo OSC del X Air

## Transporte

* [Transporte OSC sobre UDP](/protocol/osc-transport.md) - Puerto 10024, formato de mensaje, consultas y respuestas

## Sesion

* [Descubrimiento con /xinfo](/protocol/discovery.md) - Localizar mezcladores por broadcast o preguntando a una IP
* [Keepalive con /xremote](/protocol/keepalive.md) - Suscripcion a cambios, renovar cada menos de 10 s

## Parametros

* [Direcciones de canal](/protocol/channel-addresses.md) - Rutas OSC de fader, mute y nombre por canal
* [Curva del fader](/protocol/fader-curve.md) - Conversion entre valor normalizado 0..1 y dB
* [Procesado de canal](/protocol/channel-processing.md) - Preamp, low-cut, gate, compresor, EQ, insert y diferencias entre tiras
* [Efectos](/protocol/effects.md) - Los 4 procesadores, los 61 algoritmos, sus parametros y en que equipos se inspiran
* [Medidores](/protocol/meters.md) - Suscripcion /meters y bloques de medidores en binario
* [Escenas](/protocol/snapshots.md) - Los 64 snapshots internos: guardar, cargar y alcance
* [Routing](/protocol/routing.md) - Fuente de cada canal, USB y salidas (aux, LR, P16, USB)

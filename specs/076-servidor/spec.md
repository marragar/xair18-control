# Spec 076: Servir la escucha de cada músico desde el ordenador

- Issue: [#76](https://github.com/marragar/xair18-control/issues/76)
- Epica: [#8](https://github.com/marragar/xair18-control/issues/8)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [048-bloqueo](../048-bloqueo/spec.md)

## Problema

La app se ejecuta en un ordenador y cada musico necesita ajustar lo suyo desde su movil, tambien con iPhone y sin instalar nada (ADR 0006).

## Historias de usuario

- Como tecnico quiero encender las escuchas y dar a cada musico su direccion.
- Como musico quiero abrirla en el navegador y ajustar solo mi escucha.

## Alcance

### Incluido

- Servidor HTTP y WebSocket dentro de la app, con la misma interfaz compilada.
- Vista "Musicos": encender o apagar y una direccion por bus.
- Vista del musico: la escucha bloqueada de la spec 048, en tiempo real.
- Reglas del musico comprobadas en el ordenador.

### Excluido

- QR, lista de conectados, pausar, quitar acceso y permisos (spec 077).
- HTTPS y acceso desde fuera de la red local.

## Requisitos funcionales

- **RF-1**: El servidor esta apagado hasta que se enciende y escucha en el puerto 8080 (o el primero libre de los diez siguientes).
- **RF-2**: Cada bus tiene una invitacion aleatoria de 128 bits; sin ella no se lee ni se toca nada.
- **RF-3**: Un movil solo puede leer las tiras, leer y cambiar los envios a su bus, y el volumen y el mute de su bus. Cualquier otra orden se rechaza.
- **RF-4**: Lo que cambia un movil, la ventana de la app o la mesa llega a todos los demas.
- **RF-5**: Al apagar el servidor se corta a los moviles; el movil lo dice y reintenta.
- **RF-6**: Al conectar o desconectar la mesa los moviles vuelven a leerlo todo.
- **RF-7**: La vista ofrece las IPv4 del equipo, primero la de la red de la mesa y al final las de VPN y contenedores.

## Criterios de aceptacion

- **CA-1**: Con la app y una mesa falsa, un navegador con la invitacion del bus 2 ve su escucha, cambia un envio y la mesa falsa lo recibe.
- **CA-2**: El cambio hecho en la app aparece en el movil.
- **CA-3**: Una invitacion falsa, una orden sobre otro bus o sobre un canal se rechazan.
- **CA-4**: El servidor no entrega ficheros de fuera de la interfaz.

## Preguntas abiertas

- Ninguna.

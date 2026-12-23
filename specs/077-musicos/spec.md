# Spec 077: Músicos conectados: invitar y dar permisos

- Issue: [#77](https://github.com/marragar/xair18-control/issues/77)
- Epica: [#8](https://github.com/marragar/xair18-control/issues/8)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [076-servidor](../076-servidor/spec.md)

## Problema

Quien lleva el sonido necesita decidir quien entra en cada escucha y hasta donde puede tocar.

## Historias de usuario

- Como tecnico quiero invitar a un musico con un QR, ver quien esta conectado y pausarle o quitarle el acceso.
- Como tecnico quiero decidir si toca su volumen general, hasta donde sube cada canal y cuales son sus canales.
- Como musico quiero ver mis canales primero y saber que limite tengo.

## Alcance

### Incluido

- QR y direccion de cada bus.
- Lista de moviles por bus con estado, pausar y quitar acceso.
- Permisos por movil: volumen general y tope de subida (-6 dB, 0 dB o sin tope).
- "Lo suyo": canales de cada bus, guardados en el equipo del tecnico.
- "Invitar a un musico" desde Escuchas.

### Excluido

- "Mas de mi" (#100) y "Avisar al tecnico" (#101).
- Poner nombre a los moviles.
- Contador de musicos en la cabecera.
- Recordar moviles y permisos al reiniciar la app.

## Requisitos funcionales

- **RF-1**: El QR contiene la direccion del bus, con su codigo de invitacion.
- **RF-2**: Al entrar, la invitacion se canjea por un codigo propio del movil, que guarda su navegador.
- **RF-3**: Un movil nuevo puede tocar su volumen general y sube cada canal como mucho a 0 dB.
- **RF-4**: Los cambios de permisos llegan al movil sin recargar.
- **RF-5**: Lo que ya este por encima del tope solo se puede bajar.
- **RF-6**: En pausa, el movil no lee ni toca nada.
- **RF-7**: Pausar o quitar el acceso renueva la invitacion del bus; los demas moviles siguen dentro.
- **RF-8**: Se recuerdan como mucho 64 moviles.

## Criterios de aceptacion

- **CA-1**: El QR de la pantalla decodifica la direccion que se muestra.
- **CA-2**: Con tope 0 dB, pedir el maximo deja el envio en 0 dB, en la mesa y en el movil.
- **CA-3**: Al pausar, el movil lo dice; al dejarle entrar, vuelve a su escucha.
- **CA-4**: Al quitar el acceso, ni su codigo ni la invitacion anterior sirven.

## Preguntas abiertas

- Ninguna.

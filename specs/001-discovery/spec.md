# Spec 001: Descubrir el mezclador en la red local

- Issue: [#1](https://github.com/marragar/xair18-control/issues/1)
- Epica: [#3](https://github.com/marragar/xair18-control/issues/3)
- Estado: implementada
- Autor: claude-code/opus-5.5 (esqueleto inicial)
- Fecha: 2026-12-08
- Conocimiento relacionado: [/protocol/discovery.md](../../docs/knowledge/protocol/discovery.md), [/protocol/osc-transport.md](../../docs/knowledge/protocol/osc-transport.md)
- ADR relacionados: [0002](../../docs/adr/0002-arquitectura-hexagonal-por-crates.md), [0004](../../docs/adr/0004-frontend.md)

## Problema

Para controlar el mezclador, el usuario necesita saber su IP. Buscarla a mano
(router, app oficial) es incomodo y propenso a errores. La app debe encontrar
sola los X Air de la red local y mostrarlos para que el usuario elija uno.

## Historias de usuario

- Como tecnico de sonido, quiero que al abrir la app aparezcan los mezcladores
  de mi red para conectarme sin conocer su IP.
- Como tecnico de sonido, quiero poder repetir la busqueda si encendi la mesa
  despues de abrir la app.
- Como tecnico con varias mesas, quiero distinguirlas por nombre y modelo.

## Alcance

### Incluido

- Busqueda por broadcast de `/xinfo` en UDP 10024.
- Lista de resultados con nombre, modelo, IP y firmware.
- Estado de "buscando", lista vacia y error.
- Boton para repetir la busqueda.

### Excluido

- Conectar al mezclador y mantener la sesion (spec futura).
- Introducir una IP a mano (spec futura; util cuando el broadcast no funciona).
- Recordar el ultimo mezclador usado.
- Busqueda continua en segundo plano.

## Requisitos funcionales

- **RF-1**: Al iniciar la app se lanza automaticamente una busqueda.
- **RF-2**: La busqueda envia `/xinfo` por broadcast y escucha respuestas
  durante un timeout configurable (por defecto 2 s).
- **RF-3**: Cada respuesta `/xinfo` valida se convierte en un `MixerInfo`
  (IP de origen, nombre, modelo, firmware).
- **RF-4**: Los resultados no contienen duplicados (misma IP) y se devuelven
  ordenados por IP.
- **RF-5**: Las respuestas mal formadas se ignoran sin abortar la busqueda.
- **RF-6**: Un timeout de 0 es una entrada invalida.
- **RF-7**: El usuario puede repetir la busqueda; mientras hay una en curso, el
  boton esta deshabilitado.
- **RF-8**: Un fallo de red (no se puede abrir el socket o enviar) se muestra
  como error con opcion de reintentar.
- **RF-10**: La busqueda envia `/xinfo` a `255.255.255.255` desde un socket
  ligado a CADA interfaz IPv4 no loopback (en Windows el broadcast sin ligar
  sale solo por la interfaz de menor metrica; verificado 2026-12-08 con
  Ethernet y Wi-Fi en la misma subred). Se recuerda por que interfaz local
  respondio cada mezclador para conectarse despues por ella (spec 002).
- **RF-9**: Comando Tauri `discover_mixers(timeout_ms: u32) -> MixerInfoDto[]`
  que solo llama al caso de uso `DiscoverMixers`.

## Requisitos no funcionales

- **RNF-1**: La busqueda termina en el timeout configurado + 100 ms como maximo.
- **RNF-2**: No bloquea la UI (asincrona).
- **RNF-3**: Funciona en Windows, macOS y Linux.
- **RNF-4**: Probable sin hardware: caso de uso con `infra-fake`, adaptador
  con un servidor UDP en loopback.

## Criterios de aceptacion

- **CA-1**: Dado un XR18 encendido en la misma subred, cuando abro la app,
  entonces en menos de 3 s veo una fila con su nombre, modelo `XR18`, su IP y
  su firmware.
- **CA-2**: Dado que no hay mezcladores, cuando termina la busqueda, entonces
  veo un mensaje "No se encontro ningun mezclador" y un boton "Buscar de nuevo".
- **CA-3**: Dado que un mezclador responde dos veces, cuando termina la
  busqueda, entonces aparece una sola vez.
- **CA-4**: Dado que hay dos mezcladores, entonces aparecen ambos ordenados por
  IP.
- **CA-5**: Dado que la red no esta disponible, cuando busco, entonces veo un
  error legible y puedo reintentar.
- **CA-6**: Dado un datagrama `/xinfo` con menos de 4 strings, entonces se
  ignora y el resto de respuestas se procesan.

## Preguntas abiertas

- En equipos con varias interfaces, basta `255.255.255.255` o hay que enviar al
  broadcast de cada interfaz? (verificar en Windows con hardware).
- Hace falta pedir permiso de firewall en Windows al primer arranque?
- Que IP tiene el XR18 en modo punto de acceso propio?

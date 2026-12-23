# Plan 052: Conexion sin broadcast

Spec: [spec.md](spec.md)

## Enfoque

El mismo `/xinfo`, enviado a una IP concreta. La busqueda anade 192.168.1.1
como segundo destino; la IP manual usa una operacion nueva que devuelve los
datos de la mesa, y despues se conecta por el camino de siempre.

## Cambios por capa

### domain

- Ninguno.

### application

- `DiscoveryPort::probe(ip, timeout) -> Result<Option<MixerInfo>, PortError>`.
- Caso de uso `FindMixer::execute(ip, timeout)`; timeout cero es invalido.

### infra-osc

- `discover`: cada socket envia a `255.255.255.255` y a `192.168.1.1`. Que
  falle el segundo envio no es un error.
- `probe`: `/xinfo` a `ip:10024` desde cada interfaz y desde un socket sin
  ligar (IP en otra red). Vuelve con la primera respuesta y apunta la
  interfaz para la conexion.

### infra-fake

- `FakeDiscovery::probe`: la mesa de la lista con esa IP, si la hay.

### app Tauri (comandos)

- Comando `find_mixer(ip, timeout_ms) -> MixerInfoDto | null`.

### frontend

- `mixerClient.findMixer`, y el bloque de IP manual en `DiscoveryView.svelte`.

## Conocimiento (docs/knowledge)

- `/protocol/discovery.md` (`stable`): el unicast a 192.168.1.1 ya esta
  verificado desde Windows. Anadir que la app lo usa.

## Estrategia de pruebas

- application: `FindMixer` con el fake (encontrada, no encontrada, sin red,
  timeout cero).
- infra-osc: loopback de `probe` (responde / no responde); que la busqueda
  apunta a los dos destinos.
- Frontend: navegador sin ventana con Tauri simulado, 1440 y 390 px.

## Riesgos y alternativas

- En Linux y macOS, con cable y wifi en la misma subred 192.168.1.x, ligar el
  socket a una interfaz puede no bastar para que el paquete salga por ella. Es
  la misma limitacion que ya tiene la busqueda; solo verificado en Windows.
- Alternativa descartada: probar 192.168.1.1 despues del broadcast (duplica la
  espera cuando no hay mesa).

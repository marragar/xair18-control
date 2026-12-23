# Plan 068: Redisenar la pantalla de conexion

Spec: [spec.md](spec.md)

## Enfoque

Solo cambia `DiscoveryView.svelte` (marcado, textos y estilos), con las clases
comunes de la spec 067. Los stores, el cliente y el backend no cambian.

## Cambios por capa

`domain`, `application`, `infra-*` y la app Tauri no cambian.

### frontend

- `DiscoveryView.svelte`.

## Conocimiento (docs/knowledge)

Nada.

## Estrategia de pruebas

- `npm run check` y `npm run build`.
- Navegador sin ventana a 1440 y 390 px, simulando Tauri: buscando, vacio,
  error de busqueda, error de conexion, una y dos mesas y con sesion abierta.
- Con la mesa: CA-1 y CA-2.

## Riesgos y alternativas

- La rama sale de la de la #67: los cambios de su revision hay que traerlos.

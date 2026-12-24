# Plan 055: Salidas aux y LR

Spec: [spec.md](spec.md)

## Enfoque

Una pieza comun para todas las salidas (tambien #56 y #57): una salida es un
tipo y un numero, y su senal el indice que usa la mesa. Los nombres de las
senales los pone el frontend.

## Cambios por capa

- domain: `OutputKind`, `Output`, `Route`.
- application: `get_route`/`set_route` en el puerto, `GetRoutes`, `SetRoute`,
  evento `RouteChanged`, linea en el registro.
- infra: `/routing/aux/NN/src` y `/routing/main/01`; la mesa falsa las guarda.
- tauri: `get_routes`, `set_route`.
- frontend: `routes.ts`, store `routing`, `RoutingOutputs`.

## Riesgos

- Las tablas de senales son de la comunidad (`XAirSetScene`), sin comprobar.
  Solo cuadra lo leido: `aux/01/src` = 26 con la aux 1 en el bus 1.
- La salida principal se lee en `/routing/main/01`, que contesto en la mesa;
  la herramienta de la comunidad escribe en `/routing/main/01/src`.

## Estrategia de pruebas

- Pruebas de dominio y direcciones; frontend en navegador sin ventana con Tauri
  simulado (1440 y 390 px).

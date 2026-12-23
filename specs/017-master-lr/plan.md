# Plan 017: Fader y mute del master LR

Spec: [spec.md](spec.md)

## Enfoque

El LR es una tira mas (`ChannelKind::Main`). El caso de uso `GetStrips` lee toda la mesa y tolera que las tiras sin comprobar no contesten.

## Cambios por capa

- domain: `ChannelKind::Main`, `ChannelId::strips`, `has_pan`.
- application: `GetStrips`; nombre, color y paneo opcionales fuera de las entradas.
- infra-osc: prefijo `/lr`.
- frontend: tira fija en `AppShell` (ancho) o junto a las tiras (estrecho).

## Estrategia de pruebas

- Casos de uso contra `infra-fake`; adaptador en loopback; frontend en
  navegador sin ventana con Tauri simulado (1440 y 390 px).

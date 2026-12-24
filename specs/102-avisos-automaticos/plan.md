# Plan 102: Avisos automaticos de problemas

Spec: [spec.md](spec.md)

## Enfoque

Casi todo frontend. Un store reune lo que ya saben el detector de acoples, el
servidor de musicos y el Vigilante. Que la mesa no responde se deduce de que
dejan de llegar los medidores.

## Cambios por capa

### app Tauri

- `tauri-plugin-notification` y sus permisos, para las notificaciones.

### frontend

- `stores/alerts.svelte.ts`: la lista de avisos, lo descartado y la perdida de
  la mesa.
- `stores/watch.svelte.ts`: lo comparten el Vigilante y los avisos.
- `components/AlertBell.svelte` (campana, lista y aviso que salta) y los grupos
  nuevos de `SettingsView.svelte`.
- `mixer-client.ts`: `notifySystem`.

## Conocimiento (docs/knowledge)

- `meters.md`: queda por confirmar que `/meters/1` no se corta con la mesa viva.

## Estrategia de pruebas

- Navegador sin ventana con medidas, acoples y avisos simulados.
- Con la mesa: apagarla y encenderla, y un acople de verdad.

## Riesgos y alternativas

- Con medidores pedidos todo el rato hay algo mas de trafico y de trabajo.
- Una red mala puede dar avisos de mesa sin respuesta.
- Alternativa descartada: un latido propio en el backend, que duplica lo que ya
  dicen los medidores.

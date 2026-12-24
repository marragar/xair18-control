# Plan 103: Simbolo de canal

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend. Los dibujos son trazos SVG propios en 24 x 24, como los iconos de
las secciones.

## Cambios por capa

- `symbols.ts`: dibujos y palabras que los identifican.
- `stores/settings.svelte.ts`: `symbols`, por `mesa/tira`.
- `stores/symbols.ts`: que simbolo le toca a una tira.
- `ChannelStrip.svelte`, `ChannelView.svelte`, `SymbolPicker.svelte`.

## Estrategia de pruebas

- Navegador simulado a 1440 y 390 px, con una lista de nombres habituales.

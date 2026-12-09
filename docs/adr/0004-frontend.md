# ADR 0004: Frontend con Svelte 5 + TypeScript + Vite

- Estado: aceptado
- Fecha: 2026-12-08

## Contexto

La UI de un mezclador es muy "caliente": decenas de faders y medidores que se
actualizan muchas veces por segundo, tanto por el usuario como por eventos del
mezclador (otros clientes, superficie fisica). Opciones evaluadas: Svelte y
React.

## Decision

Svelte 5 (runes) + TypeScript + Vite.

Motivos:

- Reactividad de grano fino: actualizar un fader o un medidor toca solo ese
  nodo del DOM, sin reconciliar un arbol virtual.
- Salida compilada pequena, coherente con el objetivo de binario ligero de
  Tauri.
- Plantilla oficial de Tauri para Svelte + TypeScript.

Pautas:

- Los medidores (meters) se dibujan en `<canvas>`, no con elementos DOM.
- Sin arquitectura hexagonal en el frontend: un modulo cliente del mezclador
  (unico lugar que llama a `invoke` y escucha eventos Tauri) y un store
  reactivo con el estado de la mesa. Los componentes solo leen el store y
  llaman al cliente.
- El frontend nunca habla OSC.

## Alternativa descartada

- React: ecosistema mayor, pero el modelo de re-render y el runtime mas pesado
  encajan peor con actualizaciones de alta frecuencia sin optimizacion manual
  (memo, refs).

## Consecuencias

- Los ficheros del frontend (`package.json`, `tauri.conf.json`, crate de la
  app Tauri) se anaden en un cambio posterior.
- Hay que fijar convenciones de Svelte 5 (runes) en CLAUDE.md cuando exista el
  frontend.

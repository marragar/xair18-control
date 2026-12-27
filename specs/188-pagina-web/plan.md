# Plan 188: Pagina web de la aplicacion

Spec: [spec.md](spec.md)

## Enfoque

HTML, CSS y JavaScript sin framework, en `web/`, compilados con el Vite que ya usa
la app. Es una sola pagina: React o Astro solo anadirian dependencias. La demo
compila `src/` tal cual, asi que no hay una copia de la interfaz que mantener.

## Cambios

- **web/**: `index.html`, `style.css`, `main.js`; `demo/` arranca `src/main.ts`
  sobre `tools/manual/desk.js` dentro de un `iframe`; `images.mjs` rehace las
  capturas.
- **tools/manual**: opcion `mix` en `desk.js` (medidores que siguen a la mezcla) y,
  en `studio.mjs`, carpeta de salida y capturas sin numeros por variable de entorno.
- **.github/workflows/web.yml**: compila y publica al llegar a `main`, para que la
  demo sea la version publicada.
- **src/ y src-tauri/**: sin cambios.

## Publicacion

Una sola vez, en los ajustes del repo: Pages con origen «GitHub Actions», y `main`
permitida en el entorno `github-pages` (por defecto solo deja la rama principal,
que aqui es `develop`).

## Estrategia de pruebas

Navegador sin ventana sobre `web/dist` servido en `/xair18-control/`: demo, mutes y
faders, pasos, desplegables, 390 px, movimiento reducido y sin JavaScript.

# Capturas y videos del manual

Arranca la app en un navegador sin ventana, sobre una mesa simulada
(`desk.js`), y genera las imagenes de `docs/manual/img/` y los videos de
`docs/manual/videos/` (que no se suben al repo).

Necesita las dependencias de la raiz (`npm install`), Google Chrome y `ffmpeg`.

```sh
cd tools/manual
npm install
node build.mjs            # todo
node build.mjs --images   # solo las capturas
node build.mjs 01         # solo el tema 1
```

Con otro navegador de la familia de Chrome: `MANUAL_BROWSER=msedge node build.mjs`.

- Un tema es un archivo de `topics/` con `screenshots` y `film`.
- Si la app usa una orden que la mesa simulada no tiene, `build.mjs` termina con
  error y la nombra: anadirla en `desk.js`.
- Despues de cambiar la interfaz, relanzar y revisar las imagenes a ojo.

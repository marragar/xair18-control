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
node build.mjs 02 03      # varios
```

Con otro navegador de la familia de Chrome: `MANUAL_BROWSER=msedge node build.mjs`.

## Voz

La voz la sintetiza [Piper](https://github.com/OHF-Voice/piper1-gpl) en este
equipo: el texto no sale de el. Es opcional; sin ella los videos salen con
rotulos y sin sonido.

```sh
cd tools/manual
python3 -m venv .venv
.venv/bin/pip install -r requirements.txt
.venv/bin/python -m piper.download_voices --data-dir .voices es_ES-davefx-medium
```

`davefx` es de dominio publico (CC0). Para probar otra: `MANUAL_VOICE` (y
`MANUAL_SPEAKER` si la voz tiene varios); mirar antes su licencia. `MANUAL_VOICE=none`
la quita.

## Publicar los videos

Van como adjuntos de la release
[«Vídeos del manual»](https://github.com/marragar/xair18-control/releases/tag/manual-videos),
enlazados desde cada tema:

```sh
gh release upload manual-videos docs/manual/videos/01-primeros-pasos.mp4 --clobber
```

Esa release tiene que seguir sin ser la «latest»: de ella cuelgan la descarga del
manual y las actualizaciones de la app.

## Temas

- Un tema es un archivo de `topics/` con `screenshots` y `film`; si necesita dos
  videos, son dos archivos (el 7 y el 8).
- El movil de un musico se saca con `studio.phone()` y `recorder({ phone: true })`:
  sin Tauri, `desk.js` contesta por un WebSocket de mentira. El codigo QR es un
  dibujo, no lleva a ningun sitio.
- Si la app usa una orden que la mesa simulada no tiene, `build.mjs` termina con
  error y la nombra: anadirla en `desk.js`.
- Despues de cambiar la interfaz, relanzar y revisar las imagenes a ojo.

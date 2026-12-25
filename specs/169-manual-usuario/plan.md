# Plan 169: Manual de usuario

Spec: [spec.md](spec.md)

## Enfoque

Markdown en `docs/manual/`. `tools/manual/` arranca el frontend con Vite en
Chrome sin ventana y sustituye el backend de Tauri por una mesa simulada en
JavaScript. No se toca el codigo de la app.

- Capturas: con circulos numerados dibujados en la pagina.
- Videos: fotograma a fotograma, con cursor y rotulos dibujados en la pagina, y
  montados con `ffmpeg`.
- `tools/manual` tiene su `package.json`: la app y la CI no instalan nada nuevo.

## Estrategia de pruebas

`node build.mjs` falla si la app pide algo que la mesa simulada no tiene o si da
errores. Las imagenes y los videos se revisan a ojo.

## Riesgos y alternativas

- La mesa simulada puede quedarse atras respecto al backend. La alternativa (la
  app real con una mesa falsa por UDP) es mas fiel, pero mas lenta y fragil de
  manejar con un script.

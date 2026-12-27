# Web

La pagina de <https://marragar.github.io/xair18-control/> (spec
[188](../specs/188-pagina-web/spec.md)). HTML, CSS y JavaScript sin framework.

```sh
npm install          # en la raiz, una vez
npm run web:dev      # con recarga
npm run web:build    # deja la web en web/dist
npm run web:preview  # sirve lo compilado
```

- `index.html` tiene todos los textos; `style.css` y `main.js`, el aspecto y el
  movimiento.
- `demo/` es la app de `src/` sobre la mesa simulada de `tools/manual/desk.js`. Si la
  app usa una orden nueva, hay que anadirla ahi, igual que para el manual.
- `node web/images.mjs` rehace las capturas cuando cambia la interfaz.

Se publica sola al llegar a `main` (`.github/workflows/web.yml`).

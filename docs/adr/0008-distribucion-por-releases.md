# ADR 0008: Distribucion por releases de GitHub, sin certificados de pago

- Estado: aceptado
- Fecha: 2026-12-24

## Contexto

La app tiene que poder instalarse sin compilarla. El repo es publico, asi que
GitHub Actions y las releases no cuestan nada. Los certificados de firma de
codigo de Windows y Apple son de pago.

## Decision

- Se distribuye con releases de GitHub generadas desde un tag `vX.Y.Z` sobre
  `main`, con `tauri-action`.
- Sin certificados de pago. En macOS se firma "ad-hoc".
- Se publica a mano: el workflow solo deja borradores.
- La app se actualiza con el plugin `updater` de Tauri contra el `latest.json`
  de la ultima release, firmado con una clave propia (spec 132). Pregunta
  antes de instalar.

## Consecuencias

- Windows avisa de "editor desconocido" y macOS obliga a permitir la app a mano.
- macOS se compila pero nadie puede probarlo (ADR 0005).
- La clave privada de firma vive en los secretos del repo y en una copia fuera
  de el. Si se pierde, las apps instaladas no se pueden actualizar solas.
- La app hace una peticion a GitHub al abrirse.
- Como publicar: [publicar-version.md](../publicar-version.md).

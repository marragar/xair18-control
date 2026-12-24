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

## Consecuencias

- Windows avisa de "editor desconocido" y macOS obliga a permitir la app a mano.
- macOS se compila pero nadie puede probarlo (ADR 0005).
- Como publicar: [publicar-version.md](../publicar-version.md).

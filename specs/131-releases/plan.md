# Plan 131: Releases con instaladores por plataforma

Spec: [spec.md](spec.md)

## Enfoque

`tauri-action` compila en tres runners y sube los instaladores a una release en
borrador creada antes por el propio workflow. Los tests son los de `ci.yml`,
reutilizado con `workflow_call`.

## Cambios

- `.github/workflows/release.yml`: nuevo.
- `.github/workflows/ci.yml`: `workflow_call`.
- `src-tauri/tauri.conf.json`: version tomada de `package.json`, icono de macOS
  y firma "ad-hoc" (sin ella macOS en ARM no abre una app descargada).
- `src-tauri/Info.plist`: permiso de red local de macOS.
- `src-tauri/tests/version.rs`: `Cargo.toml` y `package.json` coinciden.
- `docs/publicar-version.md`, ADR 0008, `README.md` y `CLAUDE.md`.

Las capas hexagonales no cambian.

## Estrategia de pruebas

- `cargo test` (version).
- Compilar los paquetes de Linux en local.
- El PR del propio workflow compila las tres plataformas (CA-1).
- CA-2 y CA-3 solo se pueden comprobar con el primer tag real.

## Riesgos y alternativas

- Los tres trabajos escriben `latest.json` (spec 132) a la vez; `tauri-action`
  reintenta, y la spec 132 comprueba que no falte ninguna plataforma.

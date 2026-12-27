# xair-control

App de escritorio open source para controlar un mezclador digital Behringer
X Air 18 por OSC/UDP (puerto 10024). Tauri 2: backend Rust + frontend web
(Svelte 5 + TypeScript + Vite, ver `docs/adr/0004-frontend.md`).

El repo es la UNICA fuente de verdad. Dos desarrolladores trabajan con Claude
Code en paralelo: todo lo que un agente necesite saber debe estar escrito aqui,
en `specs/`, en `docs/knowledge/` o en `docs/adr/`, nunca solo en el chat.

## Mapa del repo

- `src-tauri/` workspace Rust (`cargo` se ejecuta aqui)
  - `crates/domain` tipos puros: ChannelId, Fader (curva dB), Mute, MixerInfo...
  - `crates/application` puertos (traits) + casos de uso
  - `crates/infra-osc` adaptador real: tokio UDP + rosc
  - `crates/infra-fake` adaptador en memoria para tests y desarrollo sin mesa
  - `src/` + `tauri.conf.json` app Tauri: raiz de composicion (`state.rs`),
    comandos finos (`commands.rs`) y DTOs serde (`dto.rs`)
  - `src/server/` servidor de musicos (HTTP + WebSocket), otro adaptador de
    entrada; `src/hub.rs` reparte los cambios a la ventana y a los moviles
- `src/` frontend Svelte 5: `lib/mixer-client.ts` (unico sitio con `invoke`/`listen`),
  `lib/stores/*.svelte.ts` (estado con runes), `lib/components/`
- `web/` pagina del proyecto (GitHub Pages) con la app sobre la mesa simulada; ver
  `web/README.md`
- `specs/` especificaciones SDD; `specs/_template/` para nuevas
- `docs/knowledge/` conocimiento del dominio/protocolo (bundle OKF v0.3)
- `docs/adr/` decisiones de arquitectura

## Reglas de capas (hexagonal, impuestas por limites de crate)

1. `domain` no depende de NADA (ni serde). Sin E/S, sin async.
2. `application` depende solo de `domain`. Define puertos como traits y casos
   de uso como structs pequenos con `execute`.
3. Nada de OSC, rosc, tokio ni sockets en `domain` ni `application`
   (tokio solo como dev-dependency para tests). La app Tauri, como raiz de
   composicion, puede usar tokio para la sesion (Mutex, JoinHandle).
4. `infra-*` implementan los puertos. Nunca al reves.
5. Los comandos Tauri seran finos: convierten DTO <-> dominio y llaman a un
   caso de uso. Sin logica de negocio ni OSC en ellos.
6. El frontend no habla OSC: solo invoca comandos Tauri (modulo cliente + store).
   Los tipos de `src/lib/types.ts` son espejo de `src-tauri/src/dto.rs`: cambiar
   ambos a la vez. Sin arquitectura hexagonal en el frontend.
7. Puertos con `fn ... -> impl Future<Output = ...> + Send` (no `dyn`, no
   async-trait). Los tests de `application` van en `tests/` (ciclo dev-dep).

## Flujo de trabajo: epicas, issues y specs

Repo: <https://github.com/marragar/xair18-control>. Usar `gh` para issues y PRs.

- **GitHub = que y seguimiento. Repo = como.** Dos niveles en GitHub:
  - Epica: issue con etiqueta `epic`; sus funcionalidades son **sub-issues**.
  - Funcionalidad: issue con etiqueta `feature` = **una spec** = un PR.
  - Los requisitos, el plan y las tareas viven SOLO en `specs/`; nunca se
    duplican en la issue ni como sub-issues.
- **Numero de spec = numero de issue** con tres cifras: issue #7 ->
  `specs/007-nombre/`. Evita que dos personas usen el mismo numero.
- **Ningun cambio sin spec.** Antes de codificar: issue -> `specs/NNN-nombre/`
  (`spec.md`, `plan.md`, `tasks.md`) desde `_template`, con el enlace a la issue.
- Antes de empezar: `git switch develop && git pull --rebase`, asignarse la issue
  (`gh issue edit N --add-assignee @me`) y crear la rama `NNN-nombre`.
- Marcar tareas en `tasks.md` al completarlas, en el mismo commit que el codigo.
- PR con `Closes #N` (plantilla en `.github/`). Al fusionarlo la issue se cierra
  y la epica avanza. No hacer push directo a `develop` salvo cambios triviales
  de documentacion.
- **Ramas**: `develop` es la rama de trabajo; de ella salen las ramas `NNN-nombre`
  y a ella van sus PR. Antes de fusionar en `develop`, pasar todos los tests **en
  local** (lista en la plantilla de PR): GitHub no los pasa ahi.
- `main` es la version estable: solo se actualiza con un PR de `develop` a `main`,
  donde la CI (`.github/workflows/ci.yml`) pasa todos los tests y tiene que estar
  en verde.
- **Versiones publicadas**: tag `vX.Y.Z` sobre `main`; pasos en
  `docs/publicar-version.md`.
- Tablero: <https://github.com/users/marragar/projects/1>. Columnas *Por especificar*
  (issue sin spec) -> *Lista* (spec escrita) -> *En curso* -> *En revision* (PR)
  -> *Hecho*. Mover la tarjeta al cambiar de fase
  (`gh project item-edit`); toda issue nueva se anade al tablero.
- Las funcionalidades ya estan creadas como sub-issues; la seccion "Depende de"
  de cada issue indica que debe estar hecho antes.
- Errores: issue `bug`; si el arreglo no es trivial, tambien lleva spec.
- Decisiones de arquitectura nuevas o revertidas -> nuevo ADR en `docs/adr/`.
- Etiquetas: `epic`, `feature`, `bug`, `backend`, `frontend`, `hardware`
  (requiere verificar con mesa real), `docs`.

## Skills y MCP del proyecto

- `.claude/skills/` (se cargan solas en Claude Code):
  - `nueva-funcionalidad`: receta issue -> spec -> rama -> PR y tablero
    (`move-card.sh`).
  - `verificar-con-mesa`: trabajo con o sin el mezclador real. Solo una
    persona tiene la mesa: quien no la tiene implementa contra `infra-fake` y
    deja la verificacion pendiente en `tasks.md` y en el PR.
  - `svelte-core-bestpractices`, `svelte-code-writer` (oficiales de Svelte) y
    `tauri-v2` (comunidad): copias sin cambios; origen y commit en su
    `SOURCE.md`. No editarlas: si hace falta, volver a copiarlas.
- `.mcp.json`: `context7` (documentacion actualizada de librerias: Tauri,
  Svelte, tokio, rosc...), `grep` (buscar codigo en GitHub con grep.app) y
  `playwright` (probar el frontend en el navegador con `npm run dev`; fuera de
  Tauri los `invoke` fallan).
- Plugins por persona (no van en el repo): `rust-analyzer-lsp` (requiere
  `rustup component add rust-analyzer`).

## Conocimiento del mezclador (OKF)

- `docs/knowledge/` es un bundle OKF v0.3. Empieza por `docs/knowledge/index.md`.
- Cuando se aprenda algo del mezclador (direcciones, tipos, rarezas de
  firmware), actualizar el concepto correspondiente, su `index.md` y anadir una
  entrada en `docs/knowledge/log.md` (fecha mas reciente arriba).
- Frontmatter YAML con `type` obligatorio; `status: draft` hasta verificar con
  hardware real; al verificar, pasar a `stable` y anadir
  `verified: [{by: "human:<id>", at: <fecha>}]`.
- Enlaces markdown normales con rutas absolutas del bundle (`/protocol/...`).
  Nada de `[[wikilinks]]`. Claves propias con prefijo `x-xair-`.
- index.md y log.md no raiz NO llevan frontmatter.

## Comandos

```sh
npm install              # una vez
npm run tauri dev        # arrancar la app
npm run check            # tipos del frontend (svelte-check)

cd src-tauri
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all

# con la mesa (solo lectura; ver skill verificar-con-mesa)
cargo run -p xair-infra-osc --example probe     # descubre y lee faders/mutes
cargo run -p xair-infra-osc --example sniff     # imprime todo lo que manda la mesa
```

Antes de dar una tarea por terminada: tests, clippy y `npm run check` en verde.

## Convenciones

- Documentacion en espanol; identificadores de codigo en ingles.
- Rust edition 2021, toolchain stable (`src-tauri/rust-toolchain.toml`).
- Sin `unwrap`/`expect` fuera de tests (lints del workspace).

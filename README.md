# xair-control

Aplicacion de escritorio open source para controlar mezcladores digitales
Behringer X Air (objetivo inicial: XR18) desde el ordenador, via OSC sobre UDP
(puerto 10024).

Construida con [Tauri 2](https://tauri.app): backend en Rust y frontend en
Svelte 5 + TypeScript.

## Estado

Primera version escrita sin compilar todavia:

- Descubrir mezcladores en la red ([spec 001](specs/001-discovery/spec.md)).
- Conectar y controlar fader y mute de las 16 entradas, viendo los cambios de
  otros dispositivos ([spec 002](specs/002-channel-control/spec.md)).

Nada esta verificado todavia contra hardware real.

## Descargar

Los instaladores de cada version estan en
[Releases](https://github.com/marragar/xair18-control/releases). Como publicar
una: [docs/publicar-version.md](docs/publicar-version.md).

Como usarla: [manual de usuario](docs/manual/README.md).

## Musicos desde el movil

En «Músicos» se sirven las escuchas: cada uno escanea un QR y ajusta la suya en
el navegador. El movil habla con el ordenador, y el ordenador con la mesa, asi
que los dos tienen que verse por la red.

La app recuerda entre sesiones a los musicos, sus permisos y los codigos QR: al
abrirla basta con volver a servir las escuchas. Para que los moviles la
encuentren, el ordenador tiene que seguir teniendo la misma IP (reservala en el
router). Con «Olvidar a todos» se empieza de cero.

Esa conexion **no va cifrada** ([ADR 0010](docs/adr/0010-moviles-sin-cifrar.md)):
usa una wifi propia, con clave que solo tenga el grupo (WPA3 si el router lo
permite), nunca abierta ni compartida con el publico.

## Estructura

- `src/` frontend Svelte 5 (cliente Tauri, stores y componentes)
- `src-tauri/` app Tauri + workspace Rust con arquitectura hexagonal por crates
- `specs/` especificaciones (desarrollo guiado por specs)
- `docs/knowledge/` conocimiento del protocolo del mezclador (formato OKF)
- `docs/adr/` decisiones de arquitectura

## Desarrollo

Requisitos en Windows: Rust stable (`rustup`), Node.js LTS y las
"Desktop development with C++" Build Tools de Visual Studio (WebView2 ya
viene con Windows 11). Ver <https://tauri.app/start/prerequisites/>.

```sh
npm install
npm run tauri dev        # arranca la app
npm run check            # tipos del frontend

cd src-tauri
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Los iconos de `src-tauri/icons/` son provisionales; para regenerarlos todos a
partir de una imagen: `npm run tauri icon ruta/al/icono.png`.

La primera vez Windows pedira permiso de firewall para la app: hay que
permitirlo en redes privadas o el descubrimiento no recibira respuestas.

### Claude Code

El repo trae skills (`.claude/skills/`) y servidores MCP (`.mcp.json`:
context7, grep y playwright). Al abrir el proyecto, Claude Code pide aprobar
los MCP del proyecto. Cada uno instala aparte el plugin `rust-analyzer-lsp`
y ejecuta `rustup component add rust-analyzer`.

Las normas de colaboracion (tambien para agentes de IA) estan en
[CLAUDE.md](CLAUDE.md).

## Licencia

[GPL-3.0-or-later](LICENSE). Puedes usar, modificar y redistribuir el
programa; las versiones modificadas que se distribuyan deben publicarse con
la misma licencia.

## Aviso

Proyecto no oficial, sin relacion con Behringer / Music Tribe.

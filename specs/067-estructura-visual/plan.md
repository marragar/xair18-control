# Plan 067: Estructura visual y navegacion segun la maqueta

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend. Variables y clases globales en `app.css`, un store con la
seccion actual y un armazon (`AppShell`) que rodea a las pantallas. Sin
librerias de rutas ni de componentes.

## Cambios por capa

`domain`, `application`, `infra-*` y la app Tauri no cambian.

### frontend

- `package.json`: `@fontsource/barlow-semi-condensed` y
  `@fontsource/jetbrains-mono` (licencia OFL-1.1), importadas en `main.ts`.
- `app.css`: variables de la maqueta (`--bg --p --p2 --p3 --ln --tx --mu --ac
  --ink --pz --cap --ok --am --ro`) y clases comunes. Sustituyen a `--surface`,
  `--text`, `--muted`, `--accent` y `--danger`.
- `lib/sections.ts`: lista de secciones (id, titulo, icono, frase para Mas).
- `lib/stores/nav.svelte.ts`: seccion actual y si se ve la conexion.
- `lib/components/`: `AppShell`, `TopBar`, `SectionNav` (lateral o inferior
  segun el ancho, con media query), `MoreView`, `PendingView`.
- `MixerView` pierde su cabecera (pasa a `TopBar`). `DiscoveryView` gana
  "Volver" y "Desconectar" cuando ya hay sesion.

El estado de la mesa vive en `mixer.svelte.ts`, fuera de los componentes, asi
que cambiar de seccion no afecta a la sesion ni a los eventos (RF-9).

## Conocimiento (docs/knowledge)

Nada: no se toca el protocolo.

## Estrategia de pruebas

- `npm run check` y `npm run build`.
- El repo no tiene tests de frontend y esta spec no los introduce.
- En el navegador con Playwright a 1440 x 900, 1180 x 820 y 390 x 844,
  simulando en la prueba las respuestas de Tauri (no queda nada en el repo).
- Con la app Tauri y la mesa: CA-3 y CA-5, por quien la tenga.

## Riesgos y alternativas

- La ventana de escritorio tiene un ancho minimo de 800 px, asi que la barra
  inferior solo se ve en el navegador (#76) o en Android (#9).

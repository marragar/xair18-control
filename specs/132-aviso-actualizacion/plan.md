# Plan 132: Aviso de actualizacion dentro de la app

Spec: [spec.md](spec.md)

## Enfoque

El plugin `updater` de Tauri, llamado desde dos comandos propios, contra el
`latest.json` que sube el workflow de releases.

## Cambios por capa

`domain`, `application` e `infra-*` no cambian: no tiene que ver con la mesa.

### app Tauri

- `src/update.rs`: `check_update` e `install_update`. En movil no hacen nada.
- `dto.rs`: `UpdateDto`.
- `tauri.conf.json`: clave publica (vacia por ahora) y direccion de
  `latest.json`. `tauri.release.conf.json`: artefactos firmados.

### frontend

- `mixer-client.ts`, `stores/update.svelte.ts`, `UpdateBanner.svelte` y
  `VersionCard.svelte` (en Ajustes).

### workflow

- Firma cuando hay clave publica; falla si falta el secreto; comprueba que
  `latest.json` tiene todas las plataformas.

## Estrategia de pruebas

- Unitaria: sin clave publica no se busca nada.
- Navegador con Tauri simulado: aviso, "Ahora no", concierto, errores, sin red.
- Extremo a extremo en Linux: dos AppImage firmadas con una clave desechable y
  un servidor local.
- Windows y macOS: con la primera actualizacion real.

## Riesgos y alternativas

- Si se pierde la clave privada, las apps instaladas no pueden actualizarse y
  hay que instalar a mano la version con la clave nueva.
- En `.deb` y `.rpm` la actualizacion pide la contrasena de administrador.
- Alternativa descartada: avisar y enlazar a la descarga, sin firma; obliga a
  reinstalar a mano cada vez.

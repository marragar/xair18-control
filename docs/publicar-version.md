# Publicar una version

Lo hace `.github/workflows/release.yml` (spec 131, ADR 0008). Las versiones son
siempre `X.Y.Z`: el instalador `.msi` no admite sufijos como `-beta`.

## Clave de firma (una sola vez, antes de la primera version)

Las actualizaciones se firman con una clave propia del proyecto (spec 132). No
es un certificado de Windows ni de Apple y no cuesta nada. Sin ella la app se
publica igual, pero no busca actualizaciones.

1. Generarla (pide una contrasena):

   ```sh
   npm run tauri signer generate -- -w ~/.tauri/xair-control.key
   ```

2. **Publica**: copiar el contenido de `~/.tauri/xair-control.key.pub` en
   `plugins.updater.pubkey` de `src-tauri/tauri.conf.json` y subirlo.
3. **Privada**: quien administra el repo crea dos secretos en *Settings* ->
   *Secrets and variables* -> *Actions*:
   - `TAURI_SIGNING_PRIVATE_KEY`: el contenido de `~/.tauri/xair-control.key`.
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: la contrasena.
4. Guardar una copia de la clave y la contrasena fuera del repo, por ejemplo en
   un gestor de contrasenas. **Si se pierden, las apps ya instaladas no podran
   actualizarse solas.** Nunca van en el repo, en una issue ni en un chat.

## Publicar

1. En una rama desde `develop`, subir la version en los dos sitios:

   ```sh
   npm version 0.2.0 --no-git-tag-version      # package.json y package-lock.json
   # src-tauri/Cargo.toml -> [workspace.package] version = "0.2.0"
   cd src-tauri && cargo test --workspace      # actualiza Cargo.lock y lo comprueba
   ```

2. PR a `develop` y despues PR de `develop` a `main` (la CI tiene que pasar).
3. Poner el tag sobre `main` y subirlo:

   ```sh
   git switch main && git pull
   git tag v0.2.0
   git push origin v0.2.0
   ```

4. Esperar al workflow *Release*. Deja una release **en borrador**.
5. Revisar las notas y los archivos en GitHub y pulsar *Publish release*.
   Hasta entonces las apps instaladas no ven la version nueva.

Para probar que todo compila sin publicar nada: pestana *Actions* -> *Release*
-> *Run workflow*. Los instaladores quedan como artefactos de la ejecucion.

## Que instalador usar

| Sistema | Archivo | Aviso al instalar |
|---|---|---|
| Windows | `..._x64-setup.exe` (o `.msi`) | "Editor desconocido": *Mas informacion* -> *Ejecutar de todas formas* |
| Linux | `.AppImage`, `.deb` o `.rpm` | La AppImage necesita permiso de ejecucion (`chmod +x`) |
| macOS | `..._universal.dmg` | Permitirla en *Ajustes* -> *Privacidad y seguridad* |

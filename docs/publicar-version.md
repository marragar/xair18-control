# Publicar una version

Lo hace `.github/workflows/release.yml` (spec 131, ADR 0008). Las versiones son
siempre `X.Y.Z`: el instalador `.msi` no admite sufijos como `-beta`.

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

Para probar que todo compila sin publicar nada: pestana *Actions* -> *Release*
-> *Run workflow*. Los instaladores quedan como artefactos de la ejecucion.

## Que instalador usar

| Sistema | Archivo | Aviso al instalar |
|---|---|---|
| Windows | `..._x64-setup.exe` (o `.msi`) | "Editor desconocido": *Mas informacion* -> *Ejecutar de todas formas* |
| Linux | `.AppImage`, `.deb` o `.rpm` | La AppImage necesita permiso de ejecucion (`chmod +x`) |
| macOS | `..._universal.dmg` | Permitirla en *Ajustes* -> *Privacidad y seguridad* |

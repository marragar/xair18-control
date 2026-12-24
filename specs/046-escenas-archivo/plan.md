# Plan 046: Escenas en archivo

Spec: [spec.md](spec.md)

## Cambios por capa

- domain: `desk.rs` con `Control`, `ControlValue`, `Desk` y `Change`: lo que se guarda
  de cada tira, en que se diferencian dos estados y en que orden escribirlo.
- application: `desk.rs` con `ReadDesk` y `ApplyDesk`. Sirven tambien para la #85.
- infra: nada, los puertos ya existen.
- tauri: `desk_file.rs`, el formato JSON y la carpeta. `list_copies`, `save_copy`,
  `open_copy`, `check_copy` y `apply_copy`.
- frontend: `stores/copies.svelte.ts` y `CopiesCard.svelte`.

## Decisiones

- Sin los plugins de dialogos y archivos de Tauri: la app escribe en una carpeta fija y
  para abrir otro archivo basta `<input type="file">`. Asi el frontend no tiene permiso
  para tocar el disco.
- El archivo guarda valores en su unidad (dB, Hz), para que se pueda leer y para que no
  dependa de las escalas de la mesa.

## Estrategia de pruebas

- Dominio y casos de uso con el fake; formato y carpeta con un directorio temporal;
  navegador simulado a 1440 y 390 px.

# Plan 157: Avisar cuando entra un movil nuevo

Spec: [spec.md](spec.md)

## Enfoque

El registro de accesos apunta cuando entra cada movil nuevo (solo en memoria) y
la campana saca un aviso de cada uno. Descartarlo es cosa de la pantalla, como
los demas avisos.

## Cambios por capa

- **app**: `server/book.rs`, `DeviceDto.joined`.
- **frontend**: `alerts.svelte.ts` y el ajuste.

## Estrategia de pruebas

- Unitaria de `Book`; navegador sin ventana con Tauri simulado (1440 y 390 px).

## Riesgos y alternativas

- Un movil sin almacenamiento (ventana privada) cuenta como nuevo cada vez.
- Al desconectar de la mesa y volver, un aviso descartado reaparece.

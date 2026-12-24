# Plan 087: Hoja de escenario

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend. Los datos ya estan: tiras (nombre, color, 48 V), simbolos y
routing de salidas. El PDF lo hace el dialogo de imprimir del sistema
(`window.print()`), sin librerias.

## Cambios por capa

### frontend

- `stores/stage-sheet.svelte.ts`: titulo y textos en `localStorage`, por mesa.
- `components/StageSheetCard.svelte`: la hoja en pantalla y una copia sin campos
  colgada de `body`, que es lo unico visible al imprimir.

### app Tauri

- Permiso `core:webview:allow-print`: en macOS `window.print()` pasa por la API
  de Tauri; en Linux y Windows funciona sin ella.

## Estrategia de pruebas

- Navegador sin ventana: contenido, que se recuerde y el PDF generado.

## Riesgos y alternativas

- El dialogo de imprimir de la ventana real no se puede probar sin ella.
- Alternativa descartada: generar el PDF en la app, con una dependencia mas.

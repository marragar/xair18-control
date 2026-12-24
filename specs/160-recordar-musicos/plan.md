# Plan 160: Recordar a los musicos y sus permisos

Spec: [spec.md](spec.md)

## Enfoque

Todo queda en el adaptador del servidor. `server/memory.rs` lee y escribe
`musicos.json` en la carpeta de datos de la app; `Book` lo apunta tras cada
cambio.

Las invitaciones se guardan tal cual porque hacen falta para pintar el QR. Que no
cambien importa: el movil guarda su codigo asociado a la invitacion, y con otra
se daria de alta como nuevo.

## Cambios por capa

- **app**: `server/memory.rs`, `server/book.rs`, comando `musician_forget_all`.
- **frontend**: boton y confirmacion en `MusiciansView`.

## Estrategia de pruebas

- Unitarias de `Book` con un archivo temporal.
- App real sin ventana con mesa falsa y un movil en Chrome sin ventana.

## Riesgos y alternativas

- Un codigo capturado vale tambien otros dias (anotado en el ADR 0010). Se corta
  quitando ese movil o con "Olvidar a todos".
- Quien tenga foto de un QR puede volver a entrar si esta en la red.
- Alternativa descartada: invitaciones nuevas en cada arranque. No guarda ningun
  codigo util, pero duplica el movil que vuelve a escanear y pierde sus permisos.

# Plan 069: Redisenar la pantalla de mezcla

Spec: [spec.md](spec.md)

## Enfoque

Solo cambia la presentacion. El fader sigue siendo un `input type="range"`
vertical (teclado y accesibilidad gratis), pero invisible: el mando que se ve es
un elemento propio colocado segun el valor. La escala son etiquetas fijas: el
recorrido del mando es lineal en el valor OSC, asi que no hace falta calcular dB
en el frontend.

## Cambios por capa

`domain`, `application`, `infra-*` y la app Tauri no cambian.

### frontend

- `ChannelStrip.svelte` (`MixerView.svelte` no necesita cambios).

## Conocimiento (docs/knowledge)

Nada: se usa la curva ya verificada.

## Estrategia de pruebas

- `npm run check` y `npm run build`.
- Navegador sin ventana a 1440, 1180 y 390 px, simulando Tauri: posicion del
  mando frente a la escala, arrastre, teclado y mute.
- WebKitGTK sin ventana: pintado de los mandos y clic sobre la escala.
- En la ventana de la app (`npm run tauri dev`) y con la mesa: CA-1 y CA-2.

## Riesgos y alternativas

- WebKitGTK (motor de la app en Linux) pintaba descolocado el mando propio del
  input (`::-webkit-slider-thumb`) dentro de las tiras; en Chrome no. Por eso el
  mando es un elemento aparte. El alto del mando invisible y el visible tiene
  que coincidir (32 px) para que un clic caiga donde se ve.

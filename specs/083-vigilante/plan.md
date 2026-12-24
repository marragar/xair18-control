# Plan 083: Vigilante

Spec: [spec.md](spec.md)

## Enfoque

Solo frontend: los medidores, la ganancia y el mute ya estan.

## Cambios por capa

- **frontend**: `lib/watch.ts` (que se avisa), `stores/watch.svelte.ts` (pico
  de cada entrada en los ultimos 10 s) y `WatchCard.svelte`.

## Conocimiento

`meters.md`: el aviso de mute depende de donde se mida la entrada.

## Estrategia de pruebas

Navegador con medidas simuladas.

## Riesgos y alternativas

- Si `/meters/1` se toma despues del mute, «suena en mute» no sale nunca: habria
  que usar las entradas fisicas de `/meters/2`.
- Un canal libre con el fader abierto avisa de que no da senal. Es lo que dice
  la maqueta.

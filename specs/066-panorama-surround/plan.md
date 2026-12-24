# Plan 066: Panorama surround

Spec: [spec.md](spec.md)

## Enfoque

El reparto delante/detras es una regla del dominio (`Depth`); el caso de uso
`Surround` lee la posicion de los envios y la escribe en envios y paneo.

## Cambios por capa

- domain: `Depth` (de dos envios a posicion y al reves).
- application: `Surround { read, place }`; puerto `set_send_pan` / `get_send_pan`.
- infra-osc: `/ch/NN/mix/0B/pan`, en el bus impar de la pareja.
- infra-fake: guarda el paneo de cada envio.
- app: comandos `get_surround` y `place_surround`.
- frontend: `surround.svelte.ts` y `SurroundCard.svelte`.

## Conocimiento (docs/knowledge)

- Paneo de envio: sigue sin verificar en que bus de la pareja va.

## Estrategia de pruebas

Dominio, caso de uso con el fake y navegador sin ventana. Con la mesa, ver tareas.

## Riesgos

- Que el paneo de la pareja vaya en el bus par: el mando izquierda / derecha no
  haria nada. Se corrige en un sitio.

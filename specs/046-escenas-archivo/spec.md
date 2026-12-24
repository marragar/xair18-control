# Spec 046: Escenas en archivo

- Issue: [#46](https://github.com/marragar/xair18-control/issues/46)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/snapshots.md](../../docs/knowledge/protocol/snapshots.md)
- Depende de: [043-snapshots](../043-snapshots/spec.md)

## Problema

Las escenas solo viven dentro de la mesa.

## Donde va

En «Escenas», en una tarjeta «Copias en este dispositivo». La seccion «Copias y
registro» de la maqueta no existe en la app, y quien busca guardar la mesa ya mira en
«Escenas». Si algun dia existe, la tarjeta se mueve entera.

## Alcance

### Incluido

- Guardar en un archivo lo que la app sabe leer de cada tira: fader, mute, nombre,
  color, paneo, ganancia, 48 V, envios a los buses, low-cut, gate, compresor y EQ.
- Volver a ponerlo en la mesa, desde la carpeta de copias o desde otro archivo.

### Excluido

- Efectos, routing, enlaces, DCA y el procesado de buses y master: la app aun no los
  lee. La pantalla lo dice.
- Los solos: son de escucha, no del concierto.
- Leer las escenas guardadas dentro de la mesa sin cargarlas.
- Borrar copias desde la app: son archivos normales en una carpeta que se ve.

## Requisitos funcionales

- **RF-1**: Se escribe un nombre y se guarda en `Documentos/xair-control/<nombre>.json`.
  Si ya existe, se pregunta antes de sustituirlo.
- **RF-2**: Si la mesa no contesta a algun valor, la copia se guarda y se dice cuantos
  faltan. Si no contesta a lo basico de una entrada, no se guarda nada.
- **RF-3**: Se ven las copias de la carpeta, la mas nueva arriba, y se puede elegir un
  archivo de otro sitio.
- **RF-4**: Antes de tocar la mesa se comprueba el archivo entero. Si algo no vale
  (otro formato, otra version, un valor fuera de rango) se dice y no se cambia nada.
- **RF-5**: Siempre se pregunta antes de poner una copia, y se avisa de que canales
  llevan 48 V.
- **RF-6**: Solo se escribe lo que es distinto. Primero se silencia y se baja, y al
  final se sube y se abre, para no dar un golpe de volumen por el camino.
- **RF-7**: Despues se relee lo escrito y se repite lo que no haya llegado. Al acabar se
  dice cuantos valores han cambiado y cuantos no se han podido poner.
- **RF-8**: La ganancia y los 48 V solo se tocan si la tira usa su propio previo, igual
  que en el resto de la app.

## Criterios de aceptacion

- **CA-1**: Guardo «Ensayo», cambio faders, EQ y envios, pongo la copia y todo vuelve.
- **CA-2**: Un archivo cortado o con un fader a 3 no cambia nada en la mesa.
- **CA-3**: Guardar otra vez «Ensayo» pregunta antes.

## Preguntas abiertas

- Cuanto tarda leer la mesa entera (unos 1300 valores, de uno en uno).

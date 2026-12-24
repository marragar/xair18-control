# Spec 037: Parametros de efecto descritos como datos

- Issue: [#37](https://github.com/marragar/xair18-control/issues/37)
- Epica: [#6](https://github.com/marragar/xair18-control/issues/6)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [036-elegir-efecto](../036-elegir-efecto/spec.md)

## Problema

Hacer una pantalla por cada uno de los 61 algoritmos no es viable.

## Historias de usuario

- Como tecnico, quiero ajustar el efecto cargado desde la app.
- Como desarrollador, quiero describir un algoritmo nuevo sin programar su pantalla.

## Alcance

### Incluido

- Formato de datos: nombre, tipo (lineal, logaritmico o lista), rango, unidad y opciones.
- Vista generica en «Efectos» que dibuja los mandos a partir de esos datos.
- Lectura y escritura de `/fx/N/par/NN`.
- Dos algoritmos descritos como ejemplo, que cubren los tres tipos: Hall reverb y Stereo delay.

### Excluido

- Describir los demas algoritmos (#38 a #42).
- Tempo para el delay (#82).

## Requisitos funcionales

- **RF-1**: Se ensenan tantos parametros como tiene el algoritmo cargado.
- **RF-2**: Un algoritmo sin describir ensena sus parametros en crudo: de 0 a 1,
  o un numero entero si la mesa lo guarda asi.
- **RF-3**: Los cambios hechos desde otro cliente se reflejan.
- **RF-4**: Al cambiar de algoritmo se vuelven a leer.
- **RF-5**: En modo concierto los parametros se ven pero no se pueden mover (spec 073).

## Criterios de aceptacion

- **CA-1**: Mover «Decay» en FX 1 escribe solo `/fx/1/par/02`.
- **CA-2**: Anadir un archivo en `src/lib/effect-params/` basta para describir un algoritmo.
- **CA-3**: A 390 px no hay desplazamiento horizontal de la pagina.

## Preguntas abiertas

- La maqueta deja libres los parametros en modo concierto (contra RF-5): ver
  [ADR 0009](../../docs/adr/0009-parametros-de-efecto-en-modo-concierto.md).

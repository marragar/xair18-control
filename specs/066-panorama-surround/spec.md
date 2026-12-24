# Spec 066: Panorama surround

- Issue: [#66](https://github.com/marragar/xair18-control/issues/66)
- Epica: [#11](https://github.com/marragar/xair18-control/issues/11)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [016-buses](../016-buses/spec.md), [027-envios](../027-envios/spec.md),
  [058-enlaces-estereo](../058-enlaces-estereo/spec.md)

## Problema

Colocar un canal entre cuatro cajas (dos delante y dos detras) pide mover a la
vez cuatro envios y dos paneos.

## Historias de usuario

- Como tecnico, quiero colocar un canal en la sala con dos mandos, izquierda /
  derecha y detras / delante.

## Alcance

### Incluido

- «Herramientas», apartado «Panorama surround»: canal, pareja de buses de delante,
  pareja de detras y los dos mandos.
- Enlazar desde ahi una pareja que no lo este.
- Deshacer.

### Excluido

- Sacar cada pareja por sus salidas: es cosa de «Routing».
- Mandar el canal a los efectos o al principal segun la posicion.
- Recordar la posicion en la app: se lee de la mesa.

## Reglas

- Cada pareja son dos buses enlazados (1-2, 3-4 o 5-6), distintas entre si.
- Delante / detras se reparte a potencia constante: en los extremos una pareja
  queda cerrada y en medio las dos 3 dB por debajo. El volumen total es el que
  tenia el canal al abrir la pantalla.
- Izquierda / derecha es el paneo del envio, el mismo en las dos parejas.
- Si el canal no manda nada a ninguna de las dos, no se toca nada: se pide subir
  antes su envio (subirlo solo podria sonar de golpe en cuatro cajas).
- Los envios van por el mismo sitio que los demas: respetan las copias exactas y
  mueven a los grupos.
- En modo concierto funciona, porque son envios. Enlazar buses, no.

## Criterios de aceptacion

- Al mover un mando se oye donde dice la pantalla (pendiente de la mesa).
- Deshacer devuelve el canal a donde estaba.

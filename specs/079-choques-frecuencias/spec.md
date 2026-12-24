# Spec 079: Choques de frecuencias

- Issue: [#79](https://github.com/marragar/xair18-control/issues/79)
- Epica: [#11](https://github.com/marragar/xair18-control/issues/11)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [075-espectro](../075-espectro/spec.md)

## Problema

Dos instrumentos en la misma zona de frecuencias se tapan y es dificil verlo.

## Historias de usuario

- Como tecnico, quiero elegir dos canales y ver sus espectros superpuestos con la
  zona donde chocan.

## Alcance

### Incluido

- «Herramientas», apartado «Choques de frecuencias»: dos canales, medir, dibujo
  superpuesto y la frecuencia donde mas se pisan.

### Excluido

- Proponer o aplicar la correccion en el EQ.
- Medir los dos a la vez: la mesa solo analiza una senal.
- Aux in y retornos.

## Reglas

- Se mide cada canal 5 segundos, uno detras de otro, y se saca la media.
- Cada espectro se compara con su propio maximo (la medida es antes del fader). Hay
  choque donde los dos estan a menos de 12 dB del suyo; si en ninguna zona pasa,
  se dice que apenas se pisan.
- Sin senal en uno de los dos (nada por encima de -60 dB) no hay resultado.
- No se mide con el detector de acoples en marcha (usan el mismo analizador).
- Salir de la pantalla cancela la medicion.

## Criterios de aceptacion

- Dos canales con un pico comun en la misma banda: se marca esa frecuencia.

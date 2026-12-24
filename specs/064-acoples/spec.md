# Spec 064: Detector de acoples

- Issue: [#64](https://github.com/marragar/xair18-control/issues/64)
- Epica: [#11](https://github.com/marragar/xair18-control/issues/11)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [030-medidores](../030-medidores/spec.md), [026-eq-dinamica-buses](../026-eq-dinamica-buses/spec.md)

## Problema

Ecualizar monitores a oido es lento.

## Historias de usuario

- Como tecnico, quiero saber que frecuencia esta acoplando y bajarla con un toque.
- Como tecnico, quiero que se corte sola durante el concierto, sin pasarse.

## Alcance

### Incluido

- «Herramientas», apartado «Detector de acoples»: vigilar el principal, un bus, un
  canal, o el principal y los buses por turnos.
- Modos «Avisar», «Proponer» y «Automatico», tope de corte de 3, 6 o 9 dB,
  espectro en vivo y lista de cortes.
- Aviso y acceso desde la barra superior mientras se vigila.

### Excluido

- Vigilar varias senales a la vez: la mesa analiza una sola.
- El aviso en los moviles de los musicos.
- Seguir vigilando con la app cerrada.

## Reglas

- Un acople es un pico estrecho (12 dB sobre su alrededor, por encima de -45 dB)
  que dura 1,5 s. «Sube sin parar» si ha ganado 6 dB.
- En automatico solo se corta lo que sube sin parar o pasa de -15 dB: una nota
  larga tambien destaca. Como mucho un corte cada 2 s por frecuencia.
- Cada corte quita 3 dB. Ninguna banda baja del tope.
- Se corta en el ecualizador que este actuando: en un bus o el LR con el grafico
  puesto, en el grafico (lo que pide la issue); si no, en el parametrico (lo que
  dibuja la maqueta), en una banda ya puesta ahi o en una libre y con el Q mas
  estrecho. No se cambia el tipo de ecualizador.
- Si el ecualizador esta quitado solo se pone cuando no cambia nada mas.
- «Deshacer» devuelve la banda a como estaba, sin arrastrar a los grupos.
- Mientras se vigila, los demas espectros no le quitan el analizador a la mesa.

## Criterios de aceptacion

- Con un pico que dura, en «Proponer» aparece la frecuencia y un boton que la baja.
- En «Automatico» se corta solo y queda apuntado.
- No se pasa del tope.

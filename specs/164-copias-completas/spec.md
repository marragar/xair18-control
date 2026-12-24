# 164 - Copias completas

- Issue: [#164](https://github.com/marragar/xair18-control/issues/164)
- Epica: [#8](https://github.com/marragar/xair18-control/issues/8)
- Estado: implementada, pendiente de la mesa
- Autor: Claude Code
- Fecha: 2026-12-24
- Conocimiento relacionado: [protocolo](../../docs/knowledge/protocol/)

## Problema

Las copias en archivo (046), las automaticas y «Que ha cambiado» (085) no
incluian los efectos, sus envios, los inserts, los enlaces estereo ni el
routing. Poner una copia dejaba la mesa a medias sin decirlo mas que en la
letra pequena.

## Requisitos

- RF-1: la mesa entera incluye, ademas de lo de 046: envios a los efectos (nivel
  y punto), paneo de los envios a buses impares, insert de cada tira y si esta
  activo, enlaces estereo de canales y buses, algoritmo y parametros de los
  cuatro efectos, y la senal de cada salida (aux, principal, Ultranet y USB).
- RF-2: guardar, poner una copia y «Que ha cambiado» usan lo de RF-1. Las
  copias anteriores (version 1) se siguen poniendo y no tocan lo que no llevan.
- RF-3: con otro algoritmo cargado se escriben todos sus parametros, y en «Que
  ha cambiado» solo se dice que el efecto es otro.
- RF-4: las salidas se ensenan y se devuelven como un apartado aparte, no como
  parte del Principal.
- RF-5: al escribir, primero se baja y se silencia, despues se cambian enlaces,
  efectos e inserts, y al final se sube. Si hay enlaces que cambiar, se vuelve a
  leer despues de cambiarlos, porque la mesa copia ajustes entre las dos tiras.
- RF-6: devolver una tira que vuelve a enlazarse repone tambien su pareja, sin
  encender 48 V que no se hayan pedido.
- RF-7: antes de cambiar efectos, enlaces o salidas se pide confirmacion y se
  avisa de bajar altavoces y auriculares.
- RF-8: si la mesa no contesta o no entiende alguno de los valores nuevos, se
  cuenta como «sin leer» y lo demas se guarda igual.

## Fuera de alcance

- Preferencias de enlace, grupos DCA y de mute, auriculares y grabacion USB: la
  app no los maneja.
- El EQ grafico ya iba en los parametros de los buses (046).

## Criterios de aceptacion

- [x] Con la mesa falsa: guardar, tocar efectos, envios, inserts, enlaces y
      salidas, poner la copia, y la lectura coincide con la guardada.
- [x] Una copia de la version 1 se abre y avisa de que no lleva efectos ni
      routing.
- [ ] Lo mismo con la mesa real (ver `docs/pruebas-con-mesa.md`).

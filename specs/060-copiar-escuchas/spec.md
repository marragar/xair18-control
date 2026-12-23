# Spec 060: Copiar, reiniciar y enlazar escuchas

- Issue: [#60](https://github.com/marragar/xair18-control/issues/60)
- Epica: [#11](https://github.com/marragar/xair18-control/issues/11)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [027-envios-a-buses](../027-envios-a-buses/spec.md)

## Problema

Montar varias escuchas parecidas obliga a repetir los mismos envios bus por bus, y mantenerlas iguales, a mover cada cambio varias veces.

## Historias de usuario

- Como tecnico quiero copiar una mezcla en otros buses, o dejarlos a cero.
- Como tecnico quiero que una escucha siga a otra mientras la ajusto.

## Alcance

### Incluido

- "Copiar y enlazar escuchas" en "Herramientas": copiar una vez, poner a cero y enlazar.
- Enlace de copia exacta o manteniendo diferencias, desde un bus o desde la principal.

### Excluido

- Deshacer (#71).
- Copiar el punto de envio, el paneo o el volumen del bus.
- Que los enlaces funcionen con la app cerrada: la mesa no sabe de ellos.
- Propagar lo que mueva un musico desde su movil u otra app.

## Requisitos funcionales

- **RF-1**: El origen es la principal (los faders) o un bus; el destino, uno o varios buses distintos del origen.
- **RF-2**: Copiar una vez deja el destino en mute antes de escribir.
- **RF-3**: Copiar, poner a cero y enlazar una copia exacta piden confirmacion: no se puede deshacer.
- **RF-4**: En copia exacta el destino repite cada cambio del tecnico y no se puede tocar, ni el tecnico ni su musico.
- **RF-5**: Manteniendo diferencias, el destino se mueve los mismos dB; lo que estaba apagado sigue apagado.
- **RF-6**: Pasar el origen por -inf no pierde la diferencia.
- **RF-7**: Un bus no puede mandar y seguir a la vez, ni seguir a dos.
- **RF-8**: Cada escucha enlazada lo dice donde se toca, y se puede soltar.
- **RF-9**: Los enlaces se recuerdan en este equipo.
- **RF-10**: En modo concierto (spec 073) no se copia, ni se pone a cero, ni se enlaza.

## Criterios de aceptacion

- **CA-1**: Con Bus 2 copiando a Bus 1, mover un envio de Bus 1 mueve el de Bus 2.
- **CA-2**: Con diferencias de -6 dB, subir el origen 3 dB sube el destino 3 dB.
- **CA-3**: El movil del musico de una copia exacta dice que la lleva el tecnico y no deja mover los envios.

## Preguntas abiertas

- Los envios de una escucha enlazada no se igualan solos al reconectar: se propaga lo que se mueva desde entonces.

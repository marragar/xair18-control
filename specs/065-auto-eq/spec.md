# Spec 065: Auto EQ de sala

- Issue: [#65](https://github.com/marragar/xair18-control/issues/65)
- Epica: [#11](https://github.com/marragar/xair18-control/issues/11)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [030-medidores](../030-medidores/spec.md), [026-eq-dinamica-buses](../026-eq-dinamica-buses/spec.md)

## Problema

Ajustar la EQ a la sala exige medir.

## Historias de usuario

- Como tecnico, quiero poner un micro en la sala y que me proponga el ecualizador
  del principal, viendolo antes de aplicarlo.

## Alcance

### Incluido

- «Herramientas», apartado «Auto EQ de sala»: canal del micro, curva (plana o con
  mas graves y agudos suaves), medir, ver la propuesta, aplicarla y deshacer.
- Ruido rosa generado por la app en la salida de audio del equipo, o puesto por
  fuera.

### Excluido

- Medir varios puntos de la sala.
- Ecualizar los monitores.
- Editar la propuesta antes de aplicarla (se puede retocar despues en el grafico).

## Reglas

- No se mide con el micro abierto en el principal (se acoplaria) ni con el
  detector de acoples en marcha (usan el mismo analizador).
- Se mide con el ecualizador del principal quitado, y al terminar o cancelar se
  vuelve a poner.
- Primero se escucha el fondo: donde el ruido no lo pasa en 6 dB no se corrige. Si
  en la mitad de los medios no se oye, no hay propuesta.
- La correccion va de -9 a +3 dB (un hueco de la sala no se llena) y no toca por
  debajo de 40 Hz ni por encima de 16 kHz.
- Se aplica en el ecualizador grafico del principal, que se pone como el activo.
  Las 31 bandas se sustituyen.
- Salir de la pantalla cancela la medicion y para el ruido.

## Criterios de aceptacion

- La propuesta se ve antes de cambiar nada.
- «Aplicar» la pone en el grafico y «Deshacer» deja el ecualizador como estaba.

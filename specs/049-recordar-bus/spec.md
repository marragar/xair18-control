# Spec 049: Recordar el bus por dispositivo

- Issue: [#49](https://github.com/marragar/xair18-control/issues/49)
- Epica: [#8](https://github.com/marragar/xair18-control/issues/8)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [048-bloqueo](../048-bloqueo/spec.md)

## Problema

Cada vez hay que volver a elegir la mesa y el bus.

## Historias de usuario

- Como musico, quiero abrir la app y estar en mi escucha.
- Como tecnico, quiero que la app vuelva sola a mi mesa.

## Alcance

### Incluido

- En Ajustes, «Este dispositivo»: quien lo usa (Tecnico o Musico), la escucha del musico y «Recordar la mesa y el bus».
- Entrar sola en la ultima mesa al abrir la app.
- Con «Musico», entrar directo en la escucha bloqueada.

### Excluido

- Reconectar si se corta la conexion y mantener la pantalla encendida.
- Recordar varias mesas, cada una con su bus.

## Requisitos funcionales

- **RF-1**: Al abrir, si se recuerda la mesa y responde, se entra sin tocar nada; si no, queda la pantalla de conexion.
- **RF-2**: Desconectar a mano no vuelve a conectar hasta la siguiente vez que se abra la app.
- **RF-3**: La escucha recordada es la ultima que miro el tecnico, o la elegida en Ajustes para un musico.
- **RF-4**: Con «Musico», al conectar queda bloqueado en su escucha (spec 048).
- **RF-5**: Al quitar «Recordar» se olvida la mesa.

## Criterios de aceptacion

- **CA-1**: Al reabrir la app se entra en la misma mesa y Escuchas ensena el mismo bus.
- **CA-2**: Con «Musico» y B5, al reabrir se esta en la escucha bloqueada del bus 5.

## Preguntas abiertas

- Ninguna.

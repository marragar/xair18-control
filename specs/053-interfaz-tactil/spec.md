# Spec 053: Interfaz tactil y adaptable

- Issue: [#53](https://github.com/marragar/xair18-control/issues/53)
- Epica: [#9](https://github.com/marragar/xair18-control/issues/9)
- Estado: implementada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83) (Tablet en horizontal, fila Movil)
- Conocimiento relacionado: [App en movil y tablet](../../docs/knowledge/platform/mobile.md)

## Problema

Los musicos usan la app con el dedo en el navegador de su movil, y el tecnico
puede tener un ordenador con pantalla tactil. Fuera de las pantallas estrechas
los controles son de raton.

## Historias de usuario

- Como musico, quiero acertar con el dedo y no cambiar nada sin querer.
- Como tecnico con pantalla tactil, quiero manejar la consola con el dedo.

## Alcance

### Incluido

- Tamano de los controles con el dedo, en cualquier ancho.
- Sin seleccion de texto, menu de pulsacion larga ni zoom por doble toque.

### Excluido

- La app nativa de Android (#50, #51): los musicos entran por el navegador. La
  disposicion por tamano de pantalla ya la puso la spec 067.
- La consola completa en un movil apaisado: el movil solo ensena la escucha,
  salvo que exista la app nativa.

## Requisitos funcionales

- **RF-1**: Con un puntero tactil, o por debajo de 700 px de ancho, lo que se
  pulsa mide al menos 44 px.
- **RF-2**: Con raton en pantalla ancha no cambia nada.
- **RF-3**: Con el dedo, mantener pulsado no selecciona texto ni abre menus, y
  tocar dos veces seguidas un boton no amplia la pagina. Los campos de texto se
  pueden seguir editando.
- **RF-4**: Desplazar una lista con el dedo no cambia ningun nivel (ya lo cumple
  «Evitar saltos», spec 070).

## Criterios de aceptacion

- **CA-1**: En una tablet en horizontal y en la escucha de un movil, ningun
  boton, campo ni mando visible mide menos de 44 px.
- **CA-2**: En el movil vertical, desplazar la escucha empezando sobre un mando
  no manda ninguna orden.

## Preguntas abiertas

- Ninguna.

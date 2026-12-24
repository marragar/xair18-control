# Spec 084: Prueba sin musicos

- Issue: [#84](https://github.com/marragar/xair18-control/issues/84)
- Epica: [#11](https://github.com/marragar/xair18-control/issues/11)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [routing](../../docs/knowledge/protocol/routing.md)
- Depende de: [054-fuente-entrada](../054-fuente-entrada/spec.md)

## Problema

Para preparar la mezcla hace falta que esten todos tocando.

## Historias de usuario

- Como tecnico, quiero que la mesa escuche la grabacion del ensayo y volver
  despues a los micros de un toque.

## Alcance

### Incluido

- «Herramientas», apartado «Prueba sin musicos»: un interruptor para las 16
  entradas.

### Excluido

- Grabar y reproducir: se hace con otro programa.
- Elegir que canal USB escucha cada tira y el retorno aux.

## Requisitos funcionales

- **RF-1**: Encender pone las 16 entradas en USB; esta encendido cuando lo
  estan todas, lo haya hecho quien lo haya hecho.
- **RF-2**: Apagar devuelve cada entrada a la fuente que tenia. Se recuerda en
  este dispositivo, por mesa, aunque se cierre la app.
- **RF-3**: Sin nada anotado, apagar las deja en la entrada analogica, y se
  avisa antes.
- **RF-4**: Lo que la mesa pierda se vuelve a enviar.
- **RF-5**: Se deshace de una vez, y en modo concierto no se cambia.

## Criterios de aceptacion

- **CA-1**: Con el canal 4 ya en USB, encender y apagar lo deja en USB y los
  demas en analogica.
- **CA-2**: A 390 px no hay desplazamiento horizontal.

## Preguntas abiertas

- Ninguna.

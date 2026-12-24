# Spec 043: Listar, cargar y guardar escenas de la mesa

- Issue: [#43](https://github.com/marragar/xair18-control/issues/43)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/snapshots.md](../../docs/knowledge/protocol/snapshots.md)
- Depende de: [067-estructura-visual](../067-estructura-visual/spec.md)

## Problema

No se puede cambiar de escena desde la app.

## Historias de usuario

- Como tecnico, quiero cargar la escena del siguiente grupo.
- Como tecnico, quiero guardar lo que suena en un hueco, sin pisar otro por error.

## Alcance

### Incluido

- Los 64 huecos con su nombre, cual es el ultimo cargado o guardado, cargar y
  guardar.
- La escena en la barra superior (en ancho).

### Excluido

- Renombrar y borrar (#44). Elegir que partes se recuperan (scope). Archivos (#46).

## Requisitos funcionales

- **RF-1**: La lista se lee al entrar en Escenas. Un hueco sin nombre se da por vacio:
  se puede guardar en el, pero no cargarlo.
- **RF-2**: Cargar pide confirmacion en la propia pantalla; se puede quitar en
  Ajustes, en Seguridad.
- **RF-3**: Guardar pide **siempre** confirmacion y dice que escena se va a perder.
  Hace falta un nombre, de hasta 31 caracteres.
- **RF-4**: Al cargar, tambien desde otro dispositivo, la app vuelve a leer la mesa
  entera y se olvida lo que se podia deshacer: era de la escena anterior.
- **RF-5**: Tras guardar se lee el nombre del hueco; si no es el que se mando, se
  avisa.
- **RF-6**: Vale tambien para un dispositivo bloqueado en su escucha (RF-4).

## Criterios de aceptacion

- **CA-1**: Cargo la escena 3 y los faders pasan a estar como en ella.
- **CA-2**: Guardo en la 5, ocupada: me dice el nombre que se pierde y no guarda hasta
  confirmar.
- **CA-3**: Otro dispositivo carga una escena: mi pantalla se actualiza.

## Preguntas abiertas

- Ninguna.

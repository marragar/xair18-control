# Spec 132: Aviso de actualizacion dentro de la app

- Issue: [#132](https://github.com/marragar/xair18-control/issues/132)
- Epica: [#130](https://github.com/marragar/xair18-control/issues/130)
- Estado: borrador
- Autor: agente (Claude Code)
- Fecha: 2026-12-24
- Conocimiento relacionado: ninguno (no toca el mezclador)
- ADR relacionados: [0008](../../docs/adr/0008-distribucion-por-releases.md)

## Problema

Quien tiene la app instalada no se entera de que ha salido una version nueva ni
tiene una forma sencilla de instalarla.

## Historias de usuario

- Como tecnico, quiero enterarme al abrir la app de que hay una version nueva e
  instalarla con un boton.
- Como tecnico, no quiero que nada me interrumpa en mitad de un concierto.

## Alcance

### Incluido

- Comprobacion al abrir y a mano desde Ajustes.
- Aviso con "Actualizar" y "Ahora no".
- Firma de las actualizaciones en el workflow de releases (spec 131).

### Excluido

- Instalar sin preguntar.
- Comprobar cada cierto tiempo con la app abierta.
- Ver las notas de la version dentro de la app.
- Android (no hay empaquetado todavia).

## Requisitos funcionales

- **RF-1**: al abrir, la app del ordenador pregunta a las releases de GitHub si
  hay una version mas reciente. En los moviles de los musicos no.
- **RF-2**: si la hay, lo dice y solo la instala al pulsar "Actualizar".
  Despues la app se vuelve a abrir.
- **RF-3**: avisa de que los moviles conectados se desconectaran.
- **RF-4**: en modo concierto no sale el aviso, y en un dispositivo bloqueado a
  una escucha tampoco.
- **RF-5**: Ajustes muestra la version instalada y permite buscar a mano.
- **RF-6**: solo se instala algo firmado con la clave del proyecto.

## Requisitos no funcionales

- **RNF-1**: sin internet (lo normal conectado a la mesa) la comprobacion al
  abrir no dice nada ni bloquea la app; deja de esperar a los 10 s.
- **RNF-2**: sin clave publica, o compilando en depuracion, no se busca nada.

## Criterios de aceptacion

- **CA-1**: Dada una app 0.1.0 y una release 0.2.0 firmada, cuando se abre,
  entonces sale el aviso; al pulsar "Actualizar" queda instalada la 0.2.0.
- **CA-2**: Dado un equipo sin internet, cuando se abre la app, entonces no sale
  ningun aviso ni error.
- **CA-3**: Dado el modo concierto, cuando hay una version nueva, entonces no
  sale el aviso.

## Preguntas abiertas

- Faltan los secretos de firma en el repo: hasta que esten, el workflow de un
  tag falla a proposito en vez de publicar versiones sin firmar.

# Spec 101: Avisos del musico al tecnico

- Issue: [#101](https://github.com/marragar/xair18-control/issues/101)
- Epica: [#8](https://github.com/marragar/xair18-control/issues/8)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [077-musicos](../077-musicos/spec.md)

## Problema

En pleno concierto, el musico no tiene forma de decirle al tecnico que algo va mal en su escucha.

## Historias de usuario

- Como musico quiero avisar de un toque, sin escribir, de que algo va mal.
- Como tecnico quiero verlo al momento este en la pantalla que este.

## Alcance

### Incluido

- "Avisar al tecnico" en el movil del musico, con cuatro avisos ya escritos.
- Boton de avisos en la barra superior y lista en "Musicos".

### Excluido

- "Buscar el acople" desde el aviso: no existe aun el detector (#64).
- Avisar desde el modo bloqueado de un dispositivo que habla directo con la mesa: no hay a quien mandarlo.
- Sonido o notificacion del sistema.

## Requisitos funcionales

- **RF-1**: Avisos: "No me oigo", "Hay un pitido", "Esta muy alto" y "Necesito ayuda".
- **RF-2**: Hay como mucho uno por escucha; el nuevo sustituye al anterior.
- **RF-3**: El musico ve que esta mandado y puede retirarlo ("Ya esta"); cuando el tecnico pulsa "Visto", desaparece.
- **RF-4**: El tecnico ve el aviso en la barra superior de cualquier pantalla; con varios, el numero.
- **RF-5**: En "Musicos", cada aviso con su hora, "Ir a su escucha" y "Visto".
- **RF-6**: Quitar el acceso a un movil retira su aviso; apagar el servidor, todos.
- **RF-7**: Un movil en pausa no puede avisar.

## Criterios de aceptacion

- **CA-1**: Al mandar "No me oigo" desde el movil, aparece en la app sin abrir "Musicos".
- **CA-2**: Al pulsar "Visto", el movil vuelve a ofrecer "Avisar al tecnico".

## Preguntas abiertas

- Ninguna.

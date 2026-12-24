# Spec 061: Grupos de canales y «Elegir varios»

- Issue: [#61](https://github.com/marragar/xair18-control/issues/61)
- Epica: [#11](https://github.com/marragar/xair18-control/issues/11)
- Estado: aprobada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Depende de: [060-copiar-escuchas](../060-copiar-escuchas/spec.md)

## Problema

A veces se quiere mover varios canales a la vez.

## Historias de usuario

- Como tecnico, quiero un fader para toda la bateria.
- Como tecnico, quiero mover un momento tres canales juntos sin crear nada.

## Alcance

### Incluido

- Capa «Grupos» en «Mezcla»: una tira por grupo (fader, solo, mute, editar y
  abrir). Cada grupo tiene nombre, color, simbolo, canales y lo que comparten.
- El fader del grupo mueve a sus canales los mismos dB.
- Se puede compartir: fader, envios, mute, solo, panorama, gate, compresor y
  EQ (con low-cut). Fader, envios y panorama conservan la diferencia; lo demas
  se copia.
- «Elegir varios» (o Ctrl+Mayus sobre la cabecera): las tiras elegidas se
  mueven juntas, solo en volumen, y se sueltan al acabar de arrastrar.
- Los grupos los guarda este equipo y los mantiene la app mientras esta abierta.

### Excluido

- Cambios hechos en la mesa, en otra app o desde un movil: no arrastran.
- Los grupos DCA y de mute de la mesa.
- Elegir la tecla de «Elegir varios».
- Medidor en la tira de grupo.

## Reglas

- Un canal cerrado del todo no se abre al mover otros.
- Mover desde abajo un fader que estaba cerrado no arrastra a los demas, para
  que no suban de golpe.
- Lo que llega a un tope vuelve a su sitio al deshacer el movimiento.
- Un canal en dos grupos se mueve una sola vez.

## Criterios de aceptacion

- Con dos canales a 0 y -10 dB, bajar uno 5 dB baja el otro a -15.
- Deshacer devuelve todos a como estaban.
- Cambiar el umbral del compresor solo se copia si el grupo comparte compresor.

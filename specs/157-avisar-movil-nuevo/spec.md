# Spec 157: Avisar cuando entra un movil nuevo

- Issue: [#157](https://github.com/marragar/xair18-control/issues/157)
- Epica: [#8](https://github.com/marragar/xair18-control/issues/8)
- Estado: implementada
- Autor: claude-code/sonnet-5.6
- Fecha: 2026-12-24
- ADR relacionados: [ADR 0010](../../docs/adr/0010-moviles-sin-cifrar.md)
- Depende de: [102-avisos-automaticos](../102-avisos-automaticos/spec.md), [160-recordar-musicos](../160-recordar-musicos/spec.md)

## Problema

El tecnico solo ve que ha entrado alguien si abre "Musicos". Quien use una
invitacion que no le tocaba puede pasar desapercibido.

## Historias de usuario

- Como tecnico quiero enterarme de que entra un movil nuevo, y en que escucha.

## Alcance

### Incluido

- Aviso en la campana, con "Echar un vistazo" (a "Musicos") y "Descartar".
- Ajuste "Entra un movil nuevo", puesto de entrada.

### Excluido

- Pedir permiso antes de dejar entrar.
- Pausar o quitar desde el propio aviso.

## Requisitos funcionales

- **RF-1**: Sale un aviso por cada movil que entra por primera vez, con su
  escucha y la hora. No sale por uno que ya estaba, ni tras reiniciar la app.
- **RF-2**: No urge: no pone la campana en ambar ni salta encima.
- **RF-3**: Al dejar de servir las escuchas, los avisos se retiran.

## Criterios de aceptacion

- **CA-1**: Al escanear un QR con un movil nuevo sale "Movil nuevo en ..."
  estando en cualquier pantalla.
- **CA-2**: Si ese movil recarga la pagina, no sale otro.

## Preguntas abiertas

- La maqueta no dibuja este aviso: sigue el estilo de los demas.

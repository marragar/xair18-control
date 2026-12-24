# Spec 022: Low-cut, trim y polaridad

- Issue: [#22](https://github.com/marragar/xair18-control/issues/22)
- Epica: [#4](https://github.com/marragar/xair18-control/issues/4)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/channel-processing.md](../../docs/knowledge/protocol/channel-processing.md)
- ADR relacionados: [0007](../../docs/adr/0007-parametros-genericos.md)
- Depende de: [015-previo](../015-previo/spec.md), [021-canal](../021-canal/spec.md)

## Problema

No se puede quitar graves con el filtro ni ajustar trim y polaridad.

## Historias de usuario

- Como tecnico, quiero quitar los graves de una voz sin gastar una banda del EQ.
- Como tecnico, quiero invertir la polaridad de uno de los dos micros de la caja.

## Alcance

### Incluido

- En el bloque Previo de las 16 entradas: low-cut y su frecuencia, trim de USB y
  polaridad.
- La base comun para leer, cambiar y pintar parametros de procesado, que usan las
  specs 023, 024 y 025.

### Excluido

- Elegir entre entrada analogica y USB (#54). Dibujar el filtro sobre el
  espectro (#75).

## Requisitos funcionales

- **RF-1**: Low-cut puesto o quitado y frecuencia de 20 a 400 Hz.
- **RF-2**: Trim de USB de -18 a +18 dB en pasos de 0,25. Se explica que solo
  afecta a la senal que llega por USB.
- **RF-3**: Polaridad normal o invertida.
- **RF-4**: Los controles continuos se arrastran y tambien admiten el valor
  escrito; fuera de rango se queda en el extremo.
- **RF-5**: Los valores se leen al abrir el bloque y siguen los cambios de otros
  dispositivos, salvo el control que se esta arrastrando.
- **RF-6**: Si la mesa no acepta un cambio, la pantalla vuelve al valor anterior.
- **RF-7**: Funcionan tambien en canales con la entrada cambiada: son de la tira,
  no del previo fisico.

## Criterios de aceptacion

- **CA-1**: Dado un canal, pongo el low-cut y escribo 100: la mesa recibe 100 Hz.
- **CA-2**: Dado el Previo abierto, un cambio hecho en otro dispositivo se ve.
- **CA-3**: Si la mesa no contesta por un parametro, los demas se ven.

## Preguntas abiertas

- Ninguna.

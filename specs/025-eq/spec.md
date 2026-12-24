# Spec 025: EQ parametrica de canal con curva

- Issue: [#25](https://github.com/marragar/xair18-control/issues/25)
- Epica: [#4](https://github.com/marragar/xair18-control/issues/4)
- Estado: aprobada
- Autor: claude-code/opus-5.6
- Fecha: 2026-12-23
- Maqueta: [xair-control](https://claude.ai/artifact/1URnZ2hoZLaDJJiHNnwx7D#page-dcb81aee8d83)
- Conocimiento relacionado: [/protocol/channel-processing.md](../../docs/knowledge/protocol/channel-processing.md)
- ADR relacionados: [0007](../../docs/adr/0007-parametros-genericos.md)
- Depende de: [022-preamp](../022-preamp/spec.md)

## Problema

No se puede ecualizar desde la app.

## Historias de usuario

- Como tecnico, quiero arrastrar una banda sobre la curva para quitar un
  retumbe, y afinarla despues con el valor exacto.

## Alcance

### Incluido

- EQ de 4 bandas de entradas, aux in y retornos de efectos: puesto o quitado y,
  por banda, tipo, frecuencia, ganancia y Q.
- Curva resultante, con una bola por banda que se arrastra.
- «Dejar plano».

### Excluido

- EQ de 6 bandas y grafico de buses y LR (#26). Espectro (#75).

## Requisitos funcionales

- **RF-1**: Tipo de banda: corte de graves, shelf de graves, campana, campana
  vintage, shelf de agudos o corte de agudos. Frecuencia de 20 Hz a 20 kHz,
  ganancia de -15 a +15 dB y Q de 0,3 a 10.
- **RF-2**: Arrastrar una bola cambia frecuencia (horizontal) y ganancia
  (vertical). En los cortes, solo la frecuencia. Con el teclado, las flechas
  hacen lo mismo; con Mayusculas, a pasos mas grandes.
- **RF-3**: «Dejar plano» pone las cuatro ganancias a 0 dB. No toca los tipos: si
  hay una banda de corte, se avisa de que sigue cortando.
- **RF-4**: Con el EQ quitado la curva se ve atenuada.
- **RF-5**: Con sitio se ven las cuatro bandas a la vez; si no, la elegida.

## Requisitos no funcionales

- **RNF-1**: La curva sigue al dedo sin esperar a la mesa.
- **RNF-2**: La curva es orientativa: la forma exacta de cada tipo no esta
  publicada, sobre todo la vintage.

## Criterios de aceptacion

- **CA-1**: Con una campana de +6 dB en 1 kHz y el resto a 0, la curva vale +6 en
  1 kHz y casi 0 en los extremos.
- **CA-2**: Arrastro una bola y la mesa recibe la frecuencia y la ganancia.
- **CA-3**: «Dejar plano» deja las cuatro bandas a 0 dB.
- **CA-4**: Un retorno de efectos tiene EQ; un bus dice que todavia no.

## Preguntas abiertas

- Ninguna.

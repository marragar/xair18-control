# Plan 080: Automezcla de voces

Spec: [spec.md](spec.md)

## Enfoque

Es un bloque mas de los parametros genericos (ADR 0007), asi que leer, escribir,
avisos, deshacer, copias y modo concierto ya existen. El interruptor general no
es de ninguna tira: se cuelga del LR y solo cambia su direccion.

## Cambios por capa

- **domain**: `ParamBlock::Automix`; `AutomixGroup` y `AutomixWeight` en las
  entradas, `AutomixOn` en el LR.
- **application**: los grupos (spec 061) no arrastran la automezcla.
- **infra-osc**: `automix/group`, `automix/weight` y, para `AutomixOn`,
  `/config/amixenable/X`.
- **infra-fake**: nada: ya guarda cualquier parametro.
- **app Tauri**: nombres nuevos en los DTOs; sin comandos nuevos.
- **frontend**: `AutomixCard.svelte` en `ToolsView`.

## Conocimiento

Automix en `channel-processing.md`, sin verificar.

## Estrategia de pruebas

Unitarias (bloque y direcciones), la mesa falsa en loopback y navegador.

## Riesgos y alternativas

- El rango del peso tiene dos versiones: si la buena es la otra, los dB que
  ensena la app estaran mal.

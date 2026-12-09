# Plan NNN: <titulo>

Spec: [spec.md](spec.md)

## Enfoque

Resumen de la solucion en pocas frases.

## Cambios por capa

Respetar las reglas de capas de `CLAUDE.md`.

### domain

- Tipos o reglas nuevas. Sin dependencias, sin E/S.

### application

- Puertos (traits) nuevos o modificados.
- Casos de uso nuevos o modificados.

### infra-osc

- Direcciones OSC, codificacion, sockets. Enlazar el concepto OKF usado.

### infra-fake

- Comportamiento simulado necesario para los tests.

### app Tauri (comandos)

- Comando(s) y DTOs. Solo llaman a casos de uso.

### frontend

- Cambios en el modulo cliente, store y componentes.

## Conocimiento (docs/knowledge)

- Conceptos a crear o actualizar y si quedan `draft` o `stable`.

## Estrategia de pruebas

- Unitarias (domain), integracion con fake (application), loopback (infra-osc),
  verificacion manual con hardware si aplica.

## Riesgos y alternativas

- ...

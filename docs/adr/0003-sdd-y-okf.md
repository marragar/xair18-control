# ADR 0003: Desarrollo guiado por specs (SDD) y conocimiento en OKF

- Estado: aceptado
- Fecha: 2026-12-08

## Contexto

Dos desarrolladores trabajan cada uno con Claude Code y quieren escribir poco
codigo a mano. Los agentes no comparten memoria: lo que no este en el repo no
existe para el otro agente. El protocolo del X Air esta poco documentado
oficialmente y lo iremos descubriendo.

## Decision

1. **SDD**: ningun cambio de comportamiento sin una spec en
   `specs/NNN-nombre/` con `spec.md` (que y por que), `plan.md` (como, por
   capas) y `tasks.md` (checklist). Se parte de `specs/_template/`.
2. **OKF v0.3** para el conocimiento del dominio en `docs/knowledge/`: un
   concepto por fichero markdown con frontmatter YAML (`type` obligatorio,
   `status` draft/stable/deprecated, `generated`, `verified`), indices
   navegables y un `log.md` de cambios. Lo no verificado con hardware real es
   `draft`.
3. Los ADR (`docs/adr/`) quedan fuera del bundle OKF, en markdown simple.
4. `CLAUDE.md` (y `AGENTS.md`, que redirige) resume las reglas para agentes.

## Consecuencias

- El repo, via git, es la fuente de verdad que sincroniza a ambos agentes.
- Mas documentacion que mantener; se compensa con menos re-explicaciones.
- Separar `draft` de `stable` evita que los agentes traten suposiciones sobre
  el protocolo como hechos.

---
name: nueva-funcionalidad
description: Flujo completo para trabajar una funcionalidad de xair-control, de la issue de GitHub al PR. Usar cuando se pida coger, empezar, especificar o implementar una issue o funcionalidad ("coge la siguiente issue", "empieza la #14", "haz la spec de...", "abre el PR"), o mover tarjetas del tablero.
---

# Nueva funcionalidad: issue -> spec -> codigo -> PR

Las reglas completas estan en `CLAUDE.md` ("Flujo de trabajo"). Esta skill es
la receta paso a paso. Repo `marragar/xair18-control`, tablero
<https://github.com/users/marragar/projects/1>.

Para mover tarjetas: `bash .claude/skills/nueva-funcionalidad/move-card.sh <N> "<columna>"`
con columna `Por especificar`, `Lista`, `En curso`, `En revisión` o `Hecho`.

## 1. Elegir la issue

```sh
git switch develop && git pull --rebase
gh issue list --label feature --state open --search "no:assignee" --json number,title,labels
```

- Leer la issue (`gh issue view N`). Si tiene "Depende de", comprobar que esas
  issues estan cerradas; si no, elegir otra o avisar.
- Si tiene la etiqueta `hardware` y quien trabaja **no tiene la mesa**, se
  puede hacer igual: ver la skill `verificar-con-mesa`, apartado "Sin mesa".
- Asignarsela: `gh issue edit N --add-assignee @me`.

## 2. Spec (columna "Por especificar" -> "Lista")

- Rama: `git switch -c NNN-nombre-corto` (NNN = N con tres cifras).
- Copiar `specs/_template/` a `specs/NNN-nombre-corto/` y rellenar `spec.md`,
  `plan.md` y `tasks.md`. Rellenar Issue y Epica (`gh issue view N --json parent`
  o el panel de la issue).
- Antes de escribir requisitos, leer los conceptos de `docs/knowledge/`
  relacionados (empezar por `docs/knowledge/index.md`). Lo que este en `draft`
  no esta comprobado: si la spec depende de ello, anadir una tarea de
  verificacion con la mesa.
- Ensenar la spec al usuario y esperar su visto bueno antes de codificar.
- Mover la tarjeta a `Lista`.

## 3. Implementar (columna "En curso")

- Mover la tarjeta a `En curso`.
- Respetar las reglas de capas de `CLAUDE.md`: dominio -> aplicacion (puertos y
  casos de uso con tests en `tests/`) -> infra-osc / infra-fake -> comandos
  Tauri finos -> `mixer-client.ts` + store -> componentes.
- Implementar tambien el adaptador `infra-fake` para que se pueda probar sin mesa.
- Marcar cada tarea de `tasks.md` en el mismo commit que su codigo.
- Lo nuevo que se aprenda del mezclador va a `docs/knowledge` + `log.md`.

## 4. Comprobar

```sh
cd src-tauri && cargo fmt --all && cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings
cd .. && npm run check
```

Todo en verde antes de seguir.

## 5. PR (columna "En revisión")

```sh
git push -u origin NNN-nombre-corto
gh pr create --base develop --title "<titulo>" --body-file <cuerpo.md>   # cuerpo a partir de .github/pull_request_template.md
```

- Cuerpo con `Closes #N`, la ruta de la spec y las comprobaciones marcadas.
- Si la issue es `hardware` y no se ha probado con la mesa, dejarlo dicho en
  el PR (ver `verificar-con-mesa`).
- Mover la tarjeta a `En revisión`. Pedir al usuario confirmacion antes de
  hacer push o abrir el PR.
- Al fusionar, GitHub cierra la issue; mover la tarjeta a `Hecho` y poner la
  spec en `Estado: implementada`.

#!/usr/bin/env bash
# Mueve la tarjeta de una issue en el tablero del proyecto.
# Uso: move-card.sh <numero-issue> "<columna>"
# Columnas: "Por especificar" | "Lista" | "En curso" | "En revisión" | "Hecho"
# Requiere gh con el scope "project" (gh auth refresh -s project).
set -euo pipefail
N="$1"; COL="$2"; OWNER=marragar; P=1; REPO=marragar/xair18-control
PID=$(gh project view "$P" --owner "$OWNER" --format json --jq .id)
FID=$(gh project field-list "$P" --owner "$OWNER" --format json --jq '.fields[]|select(.name=="Status").id')
OPT=$(gh project field-list "$P" --owner "$OWNER" --format json --jq ".fields[]|select(.name==\"Status\").options[]|select(.name==\"$COL\").id")
[ -n "$OPT" ] || { echo "Columna desconocida: $COL" >&2; exit 1; }
ITEM=$(gh project item-list "$P" --owner "$OWNER" --limit 500 --format json --jq ".items[]|select(.content.number==$N).id")
if [ -z "$ITEM" ]; then
  ITEM=$(gh project item-add "$P" --owner "$OWNER" --url "https://github.com/$REPO/issues/$N" --format json --jq .id)
fi
gh project item-edit --id "$ITEM" --project-id "$PID" --field-id "$FID" --single-select-option-id "$OPT" >/dev/null
echo "#$N -> $COL"

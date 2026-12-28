#!/bin/sh
# The ids a text names that begin as the graph's needs do and that no need has, one a line; one ending in a star stands for
# several and is left out: sh profile/needs-lacking.sh TEXT

. "$(dirname "$0")/graph.sh"
ask 'MATCH (n) RETURN n.id AS id' '.[].id' > "$scratch/ids"
[ -s "$scratch/ids" ] || stop "the graph holds no need"
sed 's/_.*/_/' "$scratch/ids" | sort -u > "$scratch/begun"
printf '%s\n' "${1:-}" | grep -oE '[A-Za-z0-9_]+[*]?' | grep -E '^[A-Z][A-Z0-9]*(_[A-Z0-9]+)+$' | sort -u |
  grep -vxF -f "$scratch/ids" | while IFS= read -r id; do
    ! grep -qxF "${id%%_*}_" "$scratch/begun" || printf '%s\n' "$id"
  done

#!/bin/sh
# The files of the project, but its graph's documents and the run's plan, that hold any of the names given a line each,
# as "path: names `a`, `b`"; a name in more than `common` files is left out (DEC_COMMON_NAME_LEFT_OUT).
# Usage: sh workflow/names-in.sh NAMES; setting graph_files.

. "$(dirname "$0")/project.sh"
common=12 # DEC_COMMON_NAME_LEFT_OUT

cd "$clone" || stop "there is no project" 2
set -- "${1:-}" ${graph_files:+-g "!/$graph_files/**"}
names=$1
shift
git_w diff --name-only refs/agconflo/plan~1 refs/agconflo/plan 2> /dev/null | sed 's|^|./|' > "$scratch/plan"
printf '%s\n' "$names" | sort -u | while IFS= read -r name; do
  [ -n "$name" ] || continue
  rg -l -w -F "$@" -e "$name" -- . | grep -vxF -f "$scratch/plan" > "$scratch/files"
  [ "$(wc -l < "$scratch/files")" -le "$common" ] || continue
  sed "s/^\.\///; s/\$/	$name/" "$scratch/files"
done | sort | awk -F '\t' '
  $1 != path { if (path != "") print path ": names " held; path = $1; held = "`" $2 "`"; next }
  { held = held ", `" $2 "`" }
  END { if (path != "") print path ": names " held }'

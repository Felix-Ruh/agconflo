#!/bin/sh
# The needs named by the markers beside what a plan changes, an id a line: sh profile/markers-in.sh CHANGES, a line
# each, "path: what is changed", the names of the code in it between backquotes.

here=$(cd "$(dirname "$0")" && pwd)
. "$here/graph.sh"
printf '%s\n' "${1:-}" | while IFS= read -r change; do
  path=$(printf '%s\n' "$change" | sed -n 's/^`\{0,1\}\([^`: ]*\)`\{0,1\}:.*/\1/p')
  [ -f "$path" ] || continue
  names=$(printf '%s\n' "$change" | grep -oE '`[^`]+`' | sed 's/`//g; s/(.*//; s/.*[^A-Za-z0-9_]//' | sort -u | tr '\n' ' ')
  awk -v names="$names" -f "$here/markers.awk" "$path"
done | sed 's/^[^[]*\[\([^]]*\)\].*/\1/' | tr ',' '\n' | sed 's/^ *//; s/ *$//; /^$/d' | sort -u

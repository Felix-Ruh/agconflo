#!/bin/sh
# The needs named by the markers beside what a plan changes, an id a line: sh profile/markers-in.sh CHANGES, a line
# each, "path: what is changed", the names of the code and each further file, by path or name, between backquotes.

here=$(cd "$(dirname "$0")" && pwd)
. "$here/graph.sh"
printf '%s\n' "${1:-}" | while IFS= read -r change; do
  quoted=$(printf '%s\n' "$change" | grep -oE '`[^`]+`' | sed 's/`//g')
  names=$(printf '%s\n' "$quoted" | sed 's/(.*//; s/.*[^A-Za-z0-9_]//' | sort -u | tr '\n' ' ')
  { printf '%s\n' "$change" | sed -n 's/^`\{0,1\}\([^`: ]*\)`\{0,1\}:.*/\1/p' && printf '%s\n' "$quoted"; } |
    grep -E '^[A-Za-z0-9_./-]+\.[A-Za-z0-9]+$' | sort -u | while IFS= read -r file; do
      git ls-files --cached --others --exclude-standard -- "$file" "*/$file"
    done | sort -u | while IFS= read -r path; do
      [ ! -f "$path" ] || awk -v names="$names" -f "$here/markers.awk" "$path"
    done
done | sed 's/^[^[]*\[\([^]]*\)\].*/\1/' | tr ',' '\n' | sed 's/^ *//; s/ *$//; /^$/d' | sort -u

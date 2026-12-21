#!/bin/sh
# The needs describing the project as it is whose text holds a name of the code, "ID: title, which names `a`" a line;
# records of what was measured, decided or tested then stay as they are: sh profile/needs-naming.sh NAMES, one a line.

. "$(dirname "$0")/graph.sh"
common=12 # DEC_COMMON_NAME_LEFT_OUT

printf '%s\n' "${1:-}" | sort -u | while IFS= read -r name; do
  case $name in '' | *[!A-Za-z0-9_]*) continue ;; esac
  ask "MATCH (n) WHERE n.type IN [\"usage\", \"workflow\", \"tool\", \"rule\", \"comp\", \"feat_arch\", \"feat_req\", \"comp_req\", \"code_note\"] AND (n.content CONTAINS \"$name\" OR n.statement CONTAINS \"$name\") RETURN n.id AS id, n.title AS title" \
    '.[] | "\(.id): \(.title), which names `'"$name"'`"' > "$scratch/found"
  [ "$(wc -l < "$scratch/found")" -gt "$common" ] || cat "$scratch/found"
done

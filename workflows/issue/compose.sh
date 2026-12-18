#!/bin/sh
# Copy the stages and lib into OUT, given GRAPH offering every looking step a graph node running it,
# and given FILES the looking nodes refusing that folder (DEC_ISSUE_WORKFLOW_GRAPH_FILES_REFUSED).
# Usage: sh compose.sh OUT [GRAPH [FILES]]; DEC_ISSUE_WORKFLOW_GRAPH_NODE says the rest.

set -u

here=$(cd "$(dirname "$0")" && pwd)
[ $# -ge 1 ] || { echo "usage: sh compose.sh OUT [GRAPH [FILES]]" >&2; exit 2; }
into=$1 graph=${2:-} files=${3:-}
[ -e "$into" ] && { echo "compose.sh: $into exists already" >&2; exit 2; }
if [ -n "$files" ]; then
  [ -n "$graph" ] || { echo "compose.sh: the graph's folder $files is named without a command asking the graph" >&2; exit 2; }
  case $files in
    . | .. | *[!A-Za-z0-9._-]*) echo "compose.sh: the graph's folder is one folder at the project's top, not $files" >&2; exit 2 ;;
  esac
fi
mkdir -p "$into" && cp -R "$here/stages" "$here/lib" "$into/" || exit 2
[ -n "$graph" ] || exit 0

case $graph in
  *"
"*) echo "compose.sh: the graph command holds a line end" >&2; exit 2 ;;
esac
escaped=$(printf '%s' "$graph" | sed 's/\\/\\\\/g; s/"/\\"/g')
cat "$here/lib/graph.toml" >> "$into/lib/look.toml" || exit 2
echo 'return { "read", "search", "list", "graph" }' > "$into/lib/offered.lua" || exit 2
[ -z "$files" ] || printf 'return "%s"\n' "$files" > "$into/lib/hidden.lua" || exit 2
for stage in understand plan check edit; do
  flow=$into/stages/$stage/flow.toml
  found=$(grep -c '^calls = \["read", "search", "list"[],]' "$flow")
  [ "$found" -gt 0 ] || { echo "compose.sh: the $stage stage has no looking step to offer the graph" >&2; exit 2; }
  sed -i 's/^calls = \["read", "search", "list"\([],]\)/calls = ["read", "search", "list", "graph"\1/' "$flow" || exit 2
  printf 'graph = { action = "run", command = "%s", arguments = ["query"], container = "graph", folders = { project = "read-only" } }\n' \
    "$escaped" >> "$into/stages/$stage/manifest.toml" || exit 2
  [ -n "$files" ] || continue
  manifest=$into/stages/$stage/manifest.toml
  found=$(grep -c '^\(read\|search\|list\) = .*hidden=""' "$manifest")
  [ "$found" = 3 ] || { echo "compose.sh: the $stage stage's looking nodes cannot be given the graph's folder" >&2; exit 2; }
  sed -i 's/^\(\(read\|search\|list\) = .*\)hidden=""/\1hidden="'"$files"'"/' "$manifest" || exit 2
done

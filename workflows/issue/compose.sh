#!/bin/sh
# Copy the stages and lib into OUT, given GRAPH offering every looking step a graph node running it, and
# given FILES and CHECK the looking nodes refusing that folder and the edit step changing it through nodes.
# Usage: sh compose.sh OUT [GRAPH [FILES CHECK KEPT STATUS [IMPACT]]]; DEC_ISSUE_WORKFLOW_GRAPH_NODE says the rest.

set -u

here=$(cd "$(dirname "$0")" && pwd)
[ $# -ge 1 ] || { echo "usage: sh compose.sh OUT [GRAPH [FILES CHECK KEPT STATUS [IMPACT]]]" >&2; exit 2; }
into=$1 graph=${2:-} files=${3:-} check=${4:-} kept=${5:-} status=${6:-} impact=${7:-}
[ -e "$into" ] && { echo "compose.sh: $into exists already" >&2; exit 2; }
if [ -n "$impact" ]; then
  [ -n "$files" ] || { echo "compose.sh: an impact command is named without the graph's folder" >&2; exit 2; }
  case $impact in
    *"
"*) echo "compose.sh: the impact command holds a line end" >&2; exit 2 ;;
  esac
fi
if [ -n "$files" ]; then
  [ -n "$graph" ] || { echo "compose.sh: the graph's folder $files is named without a command asking the graph" >&2; exit 2; }
  case $files in
    . | .. | *[!A-Za-z0-9._-]*) echo "compose.sh: the graph's folder is one folder at the project's top, not $files" >&2; exit 2 ;;
  esac
  [ -n "$check" ] || { echo "compose.sh: the graph's folder $files is named without a command checking the graph" >&2; exit 2; }
  case $check in
    *"
"* | *"'''"*) echo "compose.sh: the graph's check holds a line end or three single quotes" >&2; exit 2 ;;
  esac
  case "$kept $status" in
    *[!a-z_\ ]*) echo "compose.sh: the kept types and status fields are words of a-z and _, not $kept / $status" >&2; exit 2 ;;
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
  printf 'graph = { action = "run", command = "%s", arguments = ["query"], container = "graph", folders = { project = "read-only" }, network = true }\n' \
    "$escaped" >> "$into/stages/$stage/manifest.toml" || exit 2
  [ -n "$files" ] || continue
  manifest=$into/stages/$stage/manifest.toml
  found=$(grep -c '^\(read\|search\|list\) = .*hidden=""' "$manifest")
  [ "$found" = 3 ] || { echo "compose.sh: the $stage stage's looking nodes cannot be given the graph's folder" >&2; exit 2; }
  sed -i 's/^\(\(read\|search\|list\) = .*\)hidden=""/\1hidden="'"$files"'"/' "$manifest" || exit 2
done
[ -n "$files" ] || exit 0

# The edit step's need nodes (DEC_ISSUE_WORKFLOW_NEED_NODES), their commands filled in from the profile.
edit=$into/stages/edit
nodes='"need_set", "need_insert", "need_link", "need_delete"'
found=$(grep -c '^calls = \["read", "search", "list", "graph"\]$' "$edit/flow.toml")
[ "$found" = 1 ] || { echo "compose.sh: the edit stage has no one edit step to offer the need nodes" >&2; exit 2; }
sed -i 's/^calls = \["read", "search", "list", "graph"\]$/calls = ["read", "search", "list", "graph", '"$nodes"']/' "$edit/flow.toml" || exit 2
cat "$here/lib/need-types.toml" >> "$edit/types.toml" || exit 2
FILES=$files CHECK=$check KEPT=$kept STATUS=$status awk '{
  gsub(/@FILES@/, ENVIRON["FILES"]); gsub(/@KEPT@/, ENVIRON["KEPT"]); gsub(/@STATUS@/, ENVIRON["STATUS"])
  line = $0; out = ""
  while ((at = index(line, "@CHECK@")) > 0) { out = out substr(line, 1, at - 1) ENVIRON["CHECK"]; line = substr(line, at + 7) }
  print out line
}' "$here/lib/need-tools.toml" >> "$edit/manifest.toml" || exit 2
echo "return { $nodes }" > "$into/lib/changing.lua" || exit 2
[ -n "$impact" ] || exit 0

# The impact node of the plan's and the edit's looking steps (DEC_ISSUE_WORKFLOW_CHANGE_PROCEDURE).
plan=$into/stages/plan
found=$(grep -c '^calls = \["read", "search", "list", "graph"\]$' "$plan/flow.toml")
[ "$found" = 3 ] || { echo "compose.sh: the plan stage has not the three looking steps to offer impact" >&2; exit 2; }
sed -i 's/^calls = \["read", "search", "list", "graph"\]$/calls = ["read", "search", "list", "graph", "impact"]/' "$plan/flow.toml" || exit 2
sed -i 's/^\(calls = \["read", "search", "list", "graph", '"$nodes"'\)\]$/\1, "impact"]/' "$edit/flow.toml" || exit 2
grep -q '"need_delete", "impact"\]$' "$edit/flow.toml" || { echo "compose.sh: the edit step cannot be offered impact" >&2; exit 2; }
escaped=$(printf '%s' "$impact" | sed 's/\\/\\\\/g; s/"/\\"/g')
for stage in plan edit; do
  cat "$here/lib/impact.toml" >> "$into/stages/$stage/types.toml" || exit 2
  printf 'impact = { action = "run", command = "%s", arguments = ["id"], container = "graph", folders = { project = "read-only" }, network = true }\n' \
    "$escaped" >> "$into/stages/$stage/manifest.toml" || exit 2
done
echo 'return { "impact" }' > "$into/lib/impacting.lua" || exit 2

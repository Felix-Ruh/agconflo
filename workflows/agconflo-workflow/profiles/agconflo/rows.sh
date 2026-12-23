#!/bin/sh
# The rows a Cypher query returns from Agconflo's requirements graph, nothing padded: sh profile/rows.sh QUERY, run in /work. Rows
# of one line each under a line naming their fields; where a value has several lines, each field of a row with its name.
# Exit status: that of the query, what refused it printed.

. "$(dirname "$0")/graph.sh"

tools/ubc query cypher --project docs --strict --no-cache --format json "${1:-}" > "$scratch/rows" 2> "$scratch/said" || {
  status=$?
  grep -v '^Building\|^Processing' "$scratch/said" >&2
  exit "$status"
}
jq -r '
  def shown:
    if type == "string" then .
    elif type == "object" and has("properties") then (.properties |= with_entries(select(.value != null))) | tojson
    else tojson end;
  map(map_values(shown))
  | (if any(.[][]; contains("\n")) then
      .[] | (to_entries | map(.key + ":" + (if .value | contains("\n") then "\n" else " " end) + .value) | join("\n")) + "\n"
    elif length > 0 then
      (.[0] | keys_unsorted | join(" | ")), (.[] | [.[]] | join(" | "))
    else empty end),
    "\(length) \(if length == 1 then "row" else "rows" end) returned."
' "$scratch/rows"

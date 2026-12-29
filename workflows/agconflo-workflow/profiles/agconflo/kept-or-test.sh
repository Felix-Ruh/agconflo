#!/bin/sh
# Of the needs a text names, "ID kept" for each whose words a run leaves as they are, being of a type of the setting
# graph_kept, and "ID test" for each that says what a test shows: sh profile/kept-or-test.sh TEXT

. "$(dirname "$0")/graph.sh"
ids=$(printf '%s\n' "${1:-}" | listed)
[ "$ids" != '[]' ] || exit 0
kept=$(jq -nc --arg types "${graph_kept:-}" '$types | split(" ")')
ask "MATCH (n) WHERE n.id IN $ids AND (n.type = \"test_case\" OR n.type IN $kept) RETURN n.id AS id, n.type AS type" \
  '.[] | "\(.id) \(if .type == "test_case" then "test" else "kept" end)"'

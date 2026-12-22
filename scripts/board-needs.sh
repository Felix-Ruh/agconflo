#!/bin/sh
# Prints the needs of the one workflow's board, its questions and its limits as board-check reads them
# (NOTE_BUILT_CHECK_EXPECTED): sh scripts/board-needs.sh

set -eu

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
UBC="$root/tools/ubc"
[ -x "$UBC" ] || UBC="$UBC.exe"

"$UBC" query cypher --project "$root/docs" --strict --format json \
    'MATCH (n) WHERE n.type IN ["step", "part", "flow", "mark", "question"] OR (n.type = "dec" AND n.value IS NOT NULL AND n.dec_status IN ["proposed", "accepted"]) OPTIONAL MATCH (n)-[:within]->(w) OPTIONAL MATCH (n)-[:leaves]->(l) OPTIONAL MATCH (n)-[:enters]->(e) OPTIONAL MATCH (n)-[:asked_at]->(s) OPTIONAL MATCH (n)-[:during]->(d) OPTIONAL MATCH (n)-[:bounds]->(b) RETURN n.id AS id, n.type AS type, n.content AS content, n.statement AS statement, n.value AS value, n.step_kind AS step_kind, n.part_kind AS part_kind, n.flow_kind AS flow_kind, collect(w.id) AS within, collect(l.id) AS leaves, collect(e.id) AS enters, collect(s.id) AS asked_at, collect(d.id) AS during, collect(b.id) AS bounds'

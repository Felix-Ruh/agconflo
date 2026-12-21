#!/bin/sh
# Holds the one development workflow as check --structure prints it, or STRUCTURE, its scripts
# included, to its board's needs, questions and limits (DEC_BUILT_CHECKED_BY_THE_BOARD_TOOL,
# NOTE_BUILT_CHECK_EXPECTED): sh scripts/built-check.sh [STRUCTURE]

set -eu

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
workflow="$root/workflows/agconflo-workflow"
manifest="$workflow/manifest.toml"
UBC="$root/tools/ubc"
[ -x "$UBC" ] || UBC="$UBC.exe"

needs=$(mktemp)
structure=$(mktemp)
trap 'rm -f "$needs" "$structure"' EXIT INT TERM
"$UBC" query cypher --project "$root/docs" --strict --format json \
    'MATCH (n) WHERE n.type IN ["step", "part", "flow", "mark", "question"] OR (n.type = "dec" AND n.value IS NOT NULL AND n.dec_status IN ["proposed", "accepted"]) OPTIONAL MATCH (n)-[:within]->(w) OPTIONAL MATCH (n)-[:leaves]->(l) OPTIONAL MATCH (n)-[:enters]->(e) OPTIONAL MATCH (n)-[:asked_at]->(s) OPTIONAL MATCH (n)-[:during]->(d) OPTIONAL MATCH (n)-[:bounds]->(b) RETURN n.id AS id, n.type AS type, n.content AS content, n.statement AS statement, n.value AS value, n.step_kind AS step_kind, n.part_kind AS part_kind, n.flow_kind AS flow_kind, collect(w.id) AS within, collect(l.id) AS leaves, collect(e.id) AS enters, collect(s.id) AS asked_at, collect(d.id) AS during, collect(b.id) AS bounds' \
    > "$needs"
if [ $# -gt 0 ]; then
    cp "$1" "$structure"
elif [ -f "$manifest" ]; then
    echo "built-check: $manifest exists; how check prints its structure is not wired yet" >&2
    exit 2
else
    printf '{}' > "$structure"
fi
cargo run --quiet --manifest-path "$root/Cargo.toml" --package board-check -- built "$needs" "$structure" --root "$workflow"
echo "built-check: ok - nothing is built otherwise than the board's needs say"

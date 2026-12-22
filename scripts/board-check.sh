#!/bin/sh
# Proves the planning board's snapshot docs/board.json, or the export given, and its needs map one
# to one (DEC_BOARD_SNAPSHOT_KEPT, NOTE_BOARD_CHECK_EXPECTED): sh scripts/board-check.sh [EXPORT]

set -eu

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
board=${1:-"$root/docs/board.json"}
UBC="$root/tools/ubc"
[ -x "$UBC" ] || UBC="$UBC.exe"

needs=$(mktemp)
trap 'rm -f "$needs"' EXIT INT TERM
"$UBC" query cypher --project "$root/docs" --strict --format json \
    'MATCH (n) WHERE n.type IN ["step", "part", "flow", "mark"] OPTIONAL MATCH (n)-[:within]->(w) OPTIONAL MATCH (n)-[:leaves]->(l) OPTIONAL MATCH (n)-[:enters]->(e) RETURN n.id AS id, n.type AS type, n.board AS board, n.title AS title, n.content AS content, n.step_kind AS step_kind, n.part_kind AS part_kind, n.flow_kind AS flow_kind, n.carries AS carries, collect(w.board) AS within, collect(l.board) AS leaves, collect(e.board) AS enters' \
    > "$needs"
cargo run --quiet --manifest-path "$root/Cargo.toml" --package board-check -- compare "$board" "$needs"
echo "board-check: ok - the board and its needs map one to one"

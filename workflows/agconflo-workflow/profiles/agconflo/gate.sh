#!/bin/sh
# Agconflo's whole commit hook on the project folder at hand, failing where it skips a gate: sh profile/gate.sh

cd project && git add -A || exit 2
log=$(mktemp)
trap 'rm -f "$log"' EXIT
sh .githooks/pre-commit > "$log" 2>&1
status=$?
cat "$log"
[ "$status" = 0 ] || exit "$status"
! grep -qE 'skipping the docs gate|skipping ubc format|skipping the Cypher gates|skipping fmt, clippy and tests|using cargo test instead' "$log"

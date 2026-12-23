#!/bin/sh
# Lay the graph's documents out and hold them to every rule a change of a need has to meet: sh profile/graph-check.sh

here=$(cd "$(dirname "$0")" && pwd)
. "$here/graph.sh"
tools/ubc format --preview docs > /dev/null 2>&1
(cd docs && ../tools/ubc check --deny warning) > "$scratch/check" 2>&1
status=$?
grep -v '^Building index\|^Processing' "$scratch/check" | tail -n 40
sh scripts/cypher-gates.sh > "$scratch/gates" 2>&1 || status=1
grep -v '^cypher-gates: ok ' "$scratch/gates" | tail -n 10
{ git add -A && sh scripts/change-records.sh --staged-since refs/agconflo/base; } > "$scratch/records" 2>&1 || status=1
tail -n 5 "$scratch/records"
(cd .. && sh "$here/lines-named.sh") || status=1
exit "$status"

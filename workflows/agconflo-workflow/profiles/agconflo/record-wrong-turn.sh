#!/bin/sh
# Write why a run's change was found wrong into Agconflo's graph and print the need's id (DEC_WRONG_TURN_IS_A_NEED_TYPE):
# sh profile/record-wrong-turn.sh OBSERVATION BODY; settings issue, tracker.

here=$(cd "$(dirname "$0")" && pwd)
. "$here/graph.sh"
document=docs/evidence/wrong-turns.rst
[ -f "$document" ] || stop "there is no $document to write it in"
id=WRONG_ISSUE_${issue:?}_$(date -u +%Y%m%d_%H%M)
observation=$(line 240 "$1")
[ "${#observation}" -ge 20 ] || observation="What was wrong with it: $observation"
{
  printf '\n.. wrong_turn:: %s\n   :id: %s\n   :issues: %s#%s\n   :observed_on: %s\n   :observation: %s\n\n' \
    "$(line 120 "$1")" "$id" "${tracker:?}" "$issue" "$(date -u +%F)" "$observation"
  printf '   What the run on issue %s wrote down of it::\n\n' "$issue"
  printf '%s\n' "$2" | tr -d '\r' | expand | sed 's/ *$//; /./s/^/     /'
} >> "$document"
(cd .. && sh "$here/graph-check.sh") > "$scratch/held" 2>&1 ||
  stop "the graph does not take it: $(grep -iE 'error|warning|offender|does not match' "$scratch/held" | head -n 3 | tr -s ' ' | tr '\n' ' ')"
echo "$id"

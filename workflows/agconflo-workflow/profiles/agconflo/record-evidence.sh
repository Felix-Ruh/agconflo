#!/bin/sh
# Record what a run found out as evidence in the clone's graph and print its id, or why it was not recorded, which
# ends nothing: sh profile/record-evidence.sh TITLE OBSERVATION BODY; setting issue.

here=$(cd "$(dirname "$0")" && pwd)
. "$here/graph.sh"
document=docs/evidence/workflows.rst
# line MOST TEXT: the text as one line of plain characters, cut after a word where it is longer.
line() {
  printf '%s' "$2" | iconv -f UTF-8 -t ASCII//TRANSLIT -c | tr '\n\t' '  ' | tr -s ' ' | sed 's/^ //; s/ $//' |
    awk -v most="$1" '{ if (length($0) > most) { $0 = substr($0, 1, most - 3); sub(/ [^ ]*$/, ""); $0 = $0 "..." } print }'
}

last=$(sed -n 's/^   :id: \(EVD_[A-Z0-9_]*\)$/\1/p' "$document" | tail -n 1)
[ -n "$last" ] || { echo "(not recorded: $document holds no evidence to put it after)"; exit 0; }
number=$(($(grep -rhoE "^   :id: EVD_ISSUE_${issue:?}_[0-9]+\$" docs/evidence | sed 's/.*_//' | sort -n | tail -n 1) + 1))
id=EVD_ISSUE_${issue}_$number
title=$(line 160 "$1")
observation=$(line 240 "$2")
[ "${#observation}" -ge 20 ] || observation="What was seen: $observation"
body=$(printf '%s\n' "$3" | tr -d '\r' | expand | sed 's/ *$//; /./s/^/  /')

if {
  workflow-edit insert docs "$last" evd "$id" "$title" &&
    workflow-edit set docs "$id" evd_kind measurement &&
    workflow-edit set docs "$id" observed_on "$(date +%F)" &&
    workflow-edit set docs "$id" observation "$observation" &&
    workflow-edit set docs "$id" content "What the run on issue $issue wrote down of it::

  $(line 2000 "$2")

$body"
} > "$scratch/edits" 2>&1 && (cd .. && sh "$here/graph-check.sh") > "$scratch/held" 2>&1; then
  echo "$id"
else
  why=$(cat "$scratch/edits" "$scratch/held" 2> /dev/null | grep -iE 'refused|error|warning|offender' | head -n 3 | tr -s ' ' | tr '\n' ' ')
  workflow-edit delete --base refs/agconflo/base --keep "" --status "" docs "$id" > /dev/null 2>&1
  echo "(not recorded: $why)"
fi

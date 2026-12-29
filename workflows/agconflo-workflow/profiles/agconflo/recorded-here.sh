#!/bin/sh
# The decisions and the evidence this work's commits recorded, "ID: title. what it says" a line, but for the records of why a
# requirement changes: sh profile/recorded-here.sh

. "$(dirname "$0")/graph.sh"
git diff -U0 --no-color refs/agconflo/base HEAD -- docs > "$scratch/diff" || stop "the work's commits cannot be read"
ids=$(sed -nE 's/^\+   :id: ((DEC|EVD)_[A-Z0-9_]+)$/\1/p' "$scratch/diff" | grep -v '^DEC_CHANGE_\|^EVD_IMPACT_' | listed)
[ "$ids" != '[]' ] || exit 0
ask "MATCH (n) WHERE n.id IN $ids RETURN n.id AS id, n.title AS title, n.statement AS statement, n.observation AS observation" \
  'sort_by(.id)[] | "\(.id): \(.title). \(.statement // .observation // "")"'

#!/bin/sh
# The decisions and requirements this work wrote that no marker of the code names, "ID: statement" a line, but for the records of
# why a requirement changes (DEC_DECIDED_IS_SHOWN_UNTIL_MARKED): sh profile/unmarked.sh

. "$(dirname "$0")/graph.sh"
git diff -U0 --no-color refs/agconflo/plan -- docs | sed -nE 's/^\+   :id: ((DEC|CREQ)_[A-Z0-9_]+)$/\1/p' |
  grep -v '^DEC_CHANGE_' | sort -u > "$scratch/written"
git grep --untracked -hE '@[^,]*,(IMPL|TRACE)_[A-Z0-9_]+,' -- ':!docs' | grep -oE '(DEC|CREQ)_[A-Z0-9_]+' | sort -u > "$scratch/marked"
comm -23 "$scratch/written" "$scratch/marked" | while IFS= read -r id; do
  said=$(git grep --untracked -h -A 15 "^   :id: $id\$" -- docs | sed -n 's/^   :statement: //p' | head -n 1)
  echo "$id: ${said:-(no statement yet)}"
done

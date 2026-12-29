#!/bin/sh
# The fixture's graph, docs/needs.rst, asked without a query language: sh profile/graph.sh rows|impact|markers|
# places|text|sorts|requirements|naming|lacking|decisions|unmarked|recorded|supersede|evidence|wrong|rules|check [VALUE...]

cd project || exit 2
needs=docs/needs.rst
# titled FILTER: "ID: title" of each need whose lines, joined, match FILTER.
titled() {
  awk -v filter="$1" '
    function told() { if (id != "" && whole ~ filter) print id ": " title }
    /^\.\. / { told(); id = whole = ""; title = $0; sub(/^\.\. [a-z]*:: /, "", title) }
    /^   :id: / { id = $2 }
    { whole = whole " " $0 }
    END { told() }' "$needs"
}
case $1 in
  rows) cat "$needs" ;;
  impact)
    id=$(printf '%s' "$2" | grep -oE '[A-Z]+(_[A-Z]+)+' | head -n 1)
    grep -q ":id: $id\$" "$needs" || { echo "no need has the id $id"; exit 1; }
    echo "UP"; grep -A 2 ":id: $id\$" "$needs" | sed -n 's/^   :derived_from: /  /p'
    echo "TEXT"; grep -rn "$id" rotate.sh tests README.md | sed 's/^/  /'
    ;;
  places) printf '%s\n' "$2" | sed 's/^IMPL_ROTATE$/rotate.sh/; s/^tests\/none.sh$/-/' ;;
  markers) grep -rhoE '# @.*,impl,\[[^]]*\]' rotate.sh | sed 's/.*\[//; s/\]//' | tr ',' '\n' | tr -d ' ' ;;
  text) awk -v id="$2" '/^\.\. / { held = $0; on = 0; next } $1 == ":id:" && $2 == id { on = 1; print held } on' "$needs" ;;
  sorts) printf '%s\n' "$2" | grep -oE '[A-Z]+(_[A-Z]+)+' | sort -u | while IFS= read -r id; do awk -v id="$id" '/^\.\. / { sort = /^\.\. goal::/ ? "kept" : /^\.\. dec::/ ? "decision" : /^\.\. test::/ ? "test" : "" } sort != "" && $1 == ":id:" && $2 == id { print id, sort }' "$needs"; done ;;
  requirements) printf '%s\n' "$2" | while IFS= read -r id; do awk -v id="$id" '/^\.\. req::/ { on = 1 } /^\.\. [^r]/ { on = 0 } on && $1 == ":id:" && $2 == id { print id }' "$needs"; done ;;
  naming) printf '%s\n' "$2" | while IFS= read -r name; do [ -z "$name" ] || titled "$name"; done | sort -u ;;
  lacking) printf '%s\n' "$2" | grep -oE '(REQ|DEC|EVD)(_[A-Z]+)+' | sort -u | while IFS= read -r id; do grep -q ":id: $id\$" "$needs" || echo "$id"; done ;;
  decisions) titled ':id: DEC_SHELL_ALONE' ;;
  unmarked) titled ':id: DEC_' | grep -v '^DEC_CHANGE_' | while IFS=: read -r id title; do grep -q "# @.*$id" rotate.sh || echo "$id:$title"; done ;;
  rules)
    echo "RULE_ONE_THING: An agent shall change one thing at a time."
    [ "$2" = reviewed ] || echo "RULE_READ_FIRST: An agent shall read what it changes before it changes it."
    ;;
  recorded) titled ':id: (DEC|EVD)_' ;;
  supersede)
    git checkout -q HEAD -- .
    if [ -z "$4" ]; then
      grep -q ":id: $3\$" "$needs" || { echo "a decision named alone is one that stands here"; exit 1; }
      sed -i "s/^   :id: $3\$/&\n   :supersedes: $2/" "$needs"
      echo "$3 stands in the place of $2, proposed"
      exit
    fi
    ! grep -q ":id: $3\$" "$needs" || { echo "a need with the id $3 stands already"; exit 1; }
    printf '\n.. dec:: %s\n   :id: %s\n   :supersedes: %s\n   :supported_by: %s\n   :statement: %s\n\n   %s\n' "$4" "$3" "$2" "$6" "$5" "$7" >> "$needs"
    sed -i "s/$2/$3/" rotate.sh
    echo "$3 stands in the place of $2, proposed"
    ;;
  evidence)
    id=EVD_RUN_$(($(grep -c ':id: EVD_RUN_' "$needs") + 1))
    printf '\n.. evd:: %s\n   :id: %s\n   :observation: %s\n' "$(printf '%s' "$2" | tr '\n' ' ')" "$id" "$(printf '%s' "$3" | tr '\n' ' ')" >> "$needs"
    echo "$id"
    ;;
  wrong)
    printf '\n.. wrong_turn:: The change was wrong\n   :id: WRONG_RUN\n   :observation: %s\n' "$(printf '%s' "$2" | tr '\n' ' ')" >> "$needs"
    echo WRONG_RUN
    ;;
  check)
    twice=$(sed -n 's/^   :id: //p' "$needs" | sort | uniq -d)
    [ -z "$twice" ] || { echo "two needs have the id $twice"; exit 1; }
    echo "the graph is as it has to be"
    ;;
  *) exit 2 ;;
esac

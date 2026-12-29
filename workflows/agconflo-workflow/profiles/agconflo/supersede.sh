#!/bin/sh
# Put a decision in the place of one that stands, linked and followed as that one was, or say why the graph refuses it and leave
# the project as its last commit has it: sh profile/supersede.sh OLD ID TITLE STATEMENT EVIDENCE BODY, EVIDENCE the ids that speak
# for it beside the old one's; the ID alone, the others empty, names one this work recorded, whose words stay.

here=$(cd "$(dirname "$0")" && pwd)
. "$here/graph.sh"
back() { git reset -q --hard HEAD; stop "$1"; }
old=$1 id=$2
case $old$id in *[!A-Z0-9_]*) stop "an id holds capital letters, digits and underscores alone" ;; esac
case $id in DEC_?*) ;; *) stop "the id of a decision begins with DEC_, not $id" ;; esac
git reset -q --hard HEAD || stop "the project could not be put back"
document=$(git grep -l "^   :id: $old\$" -- docs | head -n 1)
[ -n "$document" ] || stop "no need has the id $old"
# The old one's options, a name and its value a line.
awk -v id="$old" '/^\.\. / { if (on) exit; held = $0 "\n"; next } /^   :[a-z_]+: / { held = held $0 "\n" } $0 == "   :id: " id { on = 1 } END { if (on) printf "%s", held }' \
  "$document" > "$scratch/old"
grep -q '^\.\. dec:: ' "$scratch/old" && grep -q '^   :dec_status: accepted$' "$scratch/old" || stop "$old is no decision that stands"
made=$(git diff refs/agconflo/base HEAD -- docs/pull-requests.rst | sed -n 's/^+   :id: \(PR_[0-9]*\)$/\1/p' | tail -n 1)
[ -n "$made" ] || stop "this work has no need of its own pull request yet"

put() { workflow-edit "$@" > "$scratch/said" 2>&1 || back "$(head -n 1 "$scratch/said")"; }
if [ -z "$3$4$6" ]; then
  git diff -U0 --no-color refs/agconflo/base HEAD -- docs | grep -qxF "+   :id: $id" || stop "this work recorded no decision $id, so it takes more than its id"
  put link docs "$id" supersedes "$old"
else
  ! git diff -U0 --no-color refs/agconflo/base HEAD -- docs | grep -qxF "+   :id: $id" ||
    stop "this work recorded $id already: its id alone names it, and another decision takes another id"
  put insert docs "$old" dec "$id" "$(line 160 "$3" | sed 's/[. ]*$//')"
  put set docs "$id" dec_status proposed
  put set docs "$id" decided_on "$(date +%F)"
  put set docs "$id" decided_in "$made"
  put set docs "$id" supersedes "$old"
  sed -nE 's/^   :([a-z_]+): ([A-Z][A-Z0-9_]*(, [A-Z][A-Z0-9_]*)*)$/\1 \2/p' "$scratch/old" | tr -d ',' > "$scratch/links"
  while read -r link targets; do
    case $link in id | supersedes | decided_in) continue ;; esac
    for target in $targets; do put link docs "$id" "$link" "$target"; done
  done < "$scratch/links"
  value=$(sed -n 's/^   :value: //p' "$scratch/old")
  [ -z "$value" ] || put set docs "$id" value "$value"
  for target in $(printf '%s' "$5" | grep -oE 'EVD_[A-Z0-9_]+'); do put link docs "$id" supported_by "$target"; done
  put set docs "$id" statement "$(line 2000 "$4")"
  put set docs "$id" content "$6"
fi
put set docs "$old" dec_status superseded

# What followed the old one, the new one once where it was named as well: markers of the code, and links of the graph but its own.
git grep -lE "@[^,]*,(IMPL|TRACE)_[A-Z0-9_]+,.*\b$old\b" -- ':!docs' > "$scratch/code"
while IFS= read -r file; do
  sed -i -E "/@[^,]*,(IMPL|TRACE)_[A-Z0-9_]+,/{s/\b$old\b/$id/g; s/\b$id\b(.*), $id\b/$id\1/}" "$file" || back "$file could not be changed"
done < "$scratch/code"
git grep -lE "^   :[a-z_]+: ([A-Z0-9_]+, )*$old(, [A-Z0-9_]+)*\$" -- docs > "$scratch/linked"
while IFS= read -r file; do
  awk -v old="$old" -v id="$id" '
    /^\.\. / { own = 0 }
    $0 == "   :id: " id { own = 1 }
    /^   :[a-z_]+: [A-Z0-9_]+(, [A-Z0-9_]+)*$/ && !/^   :(id|supersedes): / && index($0 ",", " " old ",") {
      name = $1; targets = ""; many = split(substr($0, length(name) + 5), named, ", ")
      for (at = 1; at <= many; at++) {
        target = named[at] == old ? (own ? "" : id) : named[at]
        if (target != "" && index(targets ",", " " target ",") == 0) targets = targets (targets == "" ? " " : ", ") target
      }
      if (targets != "") print "   " name targets
      next
    }
    { print }' "$file" > "$scratch/changed" && cat "$scratch/changed" > "$file" || back "$file could not be changed"
done < "$scratch/linked"
(cd .. && sh "$here/graph-check.sh") > "$scratch/held" 2>&1 || back "the graph does not hold it: $(tail -c 3000 "$scratch/held")"
echo "$id stands in the place of $old, linked as that one is, and what followed $old follows it: $(tr '\n' ' ' < "$scratch/code")"
echo "$old is superseded; $id is proposed, as a run proposes a decision and the maintainer accepts it."

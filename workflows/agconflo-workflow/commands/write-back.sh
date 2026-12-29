#!/bin/sh
# What the program did before the work, for the revert proofs (DEC_OLD_BEHAVIOUR_WRITTEN_BACK): write-back.sh settled,
# status 0 where it is kept or was tried in vain for the changes as they stand; or keep EDITS, tried on a copy and kept
# where they hold. Settings graph_files, test_builds, all_tests.

. "$(dirname "$0")/project.sh"
. "$here/without.sh"
last=$(changes_of_the_work | head -n 1)
case ${1:-} in
  settled) back_kept || [ -z "$last" ] || [ "$(git_w rev-parse -q --verify refs/agconflo/back-none)" = "$last" ]; exit ;;
  keep) ;;
  *) stop "usage: sh workflow/write-back.sh settled|keep EDITS" 2 ;;
esac

# held WHAT: ends saying WHAT and what was printed, where the last command run failed.
held() {
  [ "$status" = 0 ] || { printf '%s\n' "$1"; clip 6000 < "$scratch/out"; exit 1; }
}

[ -n "$last" ] || stop "there is no change of the code to write back"
git_w update-ref refs/agconflo/back-none "$last" || stop "the try could not be noted"
copied
(cd "$copy" && workflow-edit edit ${graph_files:+--refuse "$graph_files"} "${2:-}") > "$scratch/out" 2>&1
status=$?
held "the edits could not be applied:"
git_w -C "$copy" add -A && git_w -C "$copy" diff --cached --binary HEAD > "$scratch/back" || stop "what they change could not be read"
[ -s "$scratch/back" ] || { echo "the edits change nothing"; exit 1; }
# Each line taken out or changed has to be one that the work's changes wrote; one of marks alone tells nothing.
wrote=" $(echo $(changes_of_the_work)) "
git_w -C "$copy" diff --cached -U0 HEAD | lines_changed > "$scratch/lines"
while read -r lines file; do
  git_w blame -l -s -L "$lines" HEAD -- "$file" | awk -v wrote="$wrote" -v file="$file" '
    { at = match($0, /[0-9]+\)/) }
    substr($0, at + RLENGTH) ~ /[A-Za-z0-9_]/ && !index(wrote, " " $1 " ") { print file ":" substr($0, at) }'
done < "$scratch/lines" > "$scratch/out"
[ ! -s "$scratch/out" ]
status=$?
held "they change lines that the changes of this work did not write, which stay as they are:"
if [ -n "${test_builds:-}" ]; then
  run_in "$copy/.." "$test_builds" ""
  held "with them the project and every test in it have to build still, and do not:"
fi
if [ -n "${all_tests:-}" ]; then
  for commit in $(git_w rev-list refs/agconflo/plan..HEAD); do
    case " $(echo $(tests_of_the_work)) " in *" $commit "*) undo "$copy" "$commit" ;; esac
  done
  run_in "$copy/.." "$all_tests"
  held "with them the tests from before this work have to pass, as the program did then what they said then, and do not:"
fi
kept=$(git_w hash-object -w "$scratch/back") && git_w update-ref refs/agconflo/back "$kept" &&
  git_w update-ref refs/agconflo/back-of "$last" && git_w update-ref -d refs/agconflo/back-none || stop "it could not be kept"
echo "what the program did before is written back and kept"

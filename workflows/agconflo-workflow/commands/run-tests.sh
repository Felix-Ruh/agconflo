#!/bin/sh
# Run every new test and, where each passed, the project's gate (DEC_BOARD_GATE_AMONG_THE_RESULTS) on one copy, and print a list
# (DEC_LIST_SPLIT_BY_RECORD_SEPARATOR): PASSED or FAILED, the test's COMMAND, COMMIT, KIND, FILE, CASE and FIXES a line each,
# then OUTPUT: and what it printed. Usage: sh workflow/run-tests.sh TESTS...; settings renew and gate.

. "$(dirname "$0")/project.sh"

# What the project writes anew after its tests change, such as a record of their runs, committed with the work.
if [ -n "${renew:-}" ]; then
  anew "$clone"
  run_in "$clone/.." "$renew"
  [ "$status" = 0 ] || stop "what is written anew after a test changes could not be: $(tail -n 5 "$scratch/out")"
  sh "$here/commit-edit.sh" renewed "what the project writes anew after its tests change" > /dev/null || exit 1
fi

copied
printf '%s\n' "$@" | awk '
  function told() { if (command != "") print command "\t" commit "\t" kind "\t" file "\t" case_ }
  /^(COMMAND|COMMIT|KIND|FILE|CASE):$/ {
    name = $0
    if (name == "COMMAND:") { told(); command = commit = kind = file = case_ = "" }
    if ((getline line) <= 0) line = ""
    gsub(/\t/, " ", line)
    if (name == "COMMAND:") command = line
    if (name == "COMMIT:") commit = line
    if (name == "KIND:") kind = line
    if (name == "FILE:") file = line
    if (name == "CASE:") case_ = line
  }
  END { told() }' > "$scratch/tests"

# told COMMAND COMMIT KIND FILE CASE: one result, from $status and $scratch/out.
told() {
  if [ "$status" = 0 ]; then echo PASSED; else echo FAILED; all=no; fi
  fixes=$(git_w log --format=%s refs/agconflo/base..HEAD | grep -cxF "wip fix: $5")
  printf 'COMMAND: %s\nCOMMIT: %s\nKIND: %s\nFILE: %s\nCASE: %s\nFIXES: %s\nOUTPUT:\n' "$1" "$2" "$3" "$4" "$5" "$fixes"
  [ "$status" = 0 ] || clip 12000 < "$scratch/out" | tr '\036' ' '
  printf '\036'
}
tab=$(printf '\t')
# A test fixed since it was written stands once, by its case, as it was given last.
awk -F "$tab" '{ at[$5] = $0; if (!($5 in seen)) { seen[$5] = 1; order[++n] = $5 } } END { for (i = 1; i <= n; i++) print at[order[i]] }' \
  "$scratch/tests" > "$scratch/once"
all=yes
while IFS="$tab" read -r test commit kind file case_; do
  # One that showed an older defect was taken out, the defect noted by its case.
  ! git_w log --format=%s refs/agconflo/base..HEAD | grep -qxF "wip older defect: $case_" || continue
  run_in "$copy" "$test" < /dev/null
  told "$test" "$commit" "$kind" "$file" "$case_"
done < "$scratch/once"
if [ "$all" = yes ] && [ -n "${gate:-}" ]; then
  run_in "$copy/.." "$gate"
  told "the project's own checks, all of them" "" "gate" "" "every check of the project passes"
fi

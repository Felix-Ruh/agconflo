#!/bin/sh
# Run a test on copies of the project, as it is and doing what it did before the work, and say what each gave; exit
# status 0 where it passed on the first and, built, failed on the other, which is tried in two ways:
# sh workflow/run-twice.sh TEST, a sheet with its COMMAND and COMMIT.

. "$(dirname "$0")/project.sh"
. "$here/without.sh"
test=$(field COMMAND "${1:-}")
[ -n "$test" ] || { echo "there is no test to run"; exit 1; }

copied
run_in "$copy" "$test"
with=$status
[ "$with" = 0 ] && said=passed || said="failed (exit status $with)"
printf 'WITH THE CHANGE it %s:\n' "$said"
clip 6000 < "$scratch/out"

changes=$(changes_of_the_work)
[ -n "$changes" ] || { printf '\nThere is no change of the code to take out.\n'; exit 1; }
for way in back out; do
  [ "$way" = back ] && how="WITH WHAT IT CHANGED WRITTEN BACK" || how="WITH THE CHANGE TAKEN OUT"
  as_before "$way" "$1"
  if [ -n "$kept" ]; then
    [ "$way" = back ] || printf '\n%s nothing is shown. %s\n' "$how" "$kept"
    continue
  fi
  run_in "$copy" "$test"
  [ "$status" = 0 ] && said=passed || said="failed (exit status $status)"
  printf '\n%s it %s:\n' "$how" "$said"
  clip 6000 < "$scratch/out"
  [ "$status" = 0 ] || { [ "$with" = 0 ]; exit; }
done
exit 1

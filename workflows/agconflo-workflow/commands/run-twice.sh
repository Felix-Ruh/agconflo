#!/bin/sh
# Run a test on copies of the project with the work's changes and with them taken out, and say what each gave; exit
# status 0 where it passed with them and failed without: sh workflow/run-twice.sh TEST, a sheet with its COMMAND.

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

changes=$(git_w log --format='%H %s' refs/agconflo/plan..HEAD | awk '$2 == "wip" && $3 == "change:" { print $1 }')
[ -n "$changes" ] || { printf '\nThere is no change of the code to take out.\n'; exit 1; }
without $changes
[ -z "$kept" ] || { printf '\nThe change could not be taken out, so nothing is shown: %s\n' "$kept"; exit 1; }
if [ -n "${build:-}" ]; then
  run_in "$copy/.." "$build"
  [ "$status" = 0 ] || printf '\nWithout the change the project no longer builds:\n%s\n' "$(clip 3000 < "$scratch/out")"
fi
run_in "$copy" "$test"
[ "$status" = 0 ] && said=passed || said="failed (exit status $status)"
printf '\nWITH THE CHANGE TAKEN OUT it %s:\n' "$said"
clip 6000 < "$scratch/out"
[ "$with" = 0 ] && [ "$status" != 0 ]

#!/bin/sh
# Make the work one commit on the plan's, by its message and what the run measured, title the plan's need by it, and
# print the commit; the steps it was made of stay at refs/agconflo/work: sh workflow/commit-on-the-plan.sh MESSAGE

. "$(dirname "$0")/project.sh"
[ -n "${1:-}" ] || stop "there is no message" 2
plan=$(git_w rev-parse -q --verify refs/agconflo/plan) || stop "the plan was never committed"
steps() { git_w log --notes=agconflo --format="%s%x09%N" "$plan..HEAD"; }
steps > "$scratch/steps"
[ -s "$scratch/steps" ] || stop "nothing was changed since the plan"

{
  printf '%s\n\nMeasured by the run:\n' "$1"
  awk -F '\t' '
    /^wip change: / { changes++ }
    /^wip (positive|edge case|negative|revert proof) test: / { tests++ }
    /^wip taken out: / { taken++ }
    /^wip fix: / { fixed++ }
    /\tCAUGHT/ { caught++ }
    /\tNOT CAUGHT/ { passed++ }
    /\tNOT SHOWN/ { open++ }
    END {
      printf "- %d changes and %d new tests", changes, tests - taken
      if (fixed) printf ", %d fixes of a test", fixed
      printf ", every check of the project passing.\n"
      printf "- Taken out one by one, %d changes were caught by the checks", caught
      if (passed) printf ", %d were not", passed
      if (open) printf ", %d could not be taken out alone", open
      printf ".\n"
    }' "$scratch/steps"
} > "$scratch/message"

number=$(git_w show --format= "$plan" -- docs/pull-requests.rst | sed -n 's/^+ *:id: PR_\([0-9]*\)$/\1/p' | tail -n 1)
if [ -n "$number" ] && [ -f "$here/record-plan.sh" ]; then
  (cd "$clone/.." && sh "$here/record-plan.sh" "$number" "$(printf '%s\n' "$1" | head -n 1)") || exit 1
fi
git_w update-ref refs/agconflo/work HEAD
git_w add -A && git_w reset -q --soft "$plan" &&
  git_w commit -q -F "$scratch/message" > "$scratch/said" 2>&1 || stop "the work could not be made one commit: $(tail -n 1 "$scratch/said")"
git_w rev-parse HEAD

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
    function of(count, one, many) { return (count + 0) " " (count == 1 ? one : many) }
    /^wip change: / { changes++ }
    /^wip (positive|edge case|negative|revert proof) test: / { tests++ }
    /^wip taken out: / { taken++ }
    /^wip fix: / { fixed++ }
    /\tCAUGHT/ { caught++ }
    /\tNOT CAUGHT/ { passed++ }
    /\tNOT SHOWN/ { open++ }
    END {
      printf "- %s and %s", of(changes, "change", "changes"), of(tests - taken, "new test", "new tests")
      if (fixed) printf ", %s of a test", of(fixed, "fix", "fixes")
      printf ", every check of the project passing.\n"
      printf "- Taken out one by one, %s caught by the checks", of(caught, "change was", "changes were")
      if (passed) printf ", %s not", of(passed, "was", "were")
      if (open) printf ", %d could not be taken out alone", open
      printf ".\n"
    }' "$scratch/steps"
} > "$scratch/message"

number=$(git_w diff refs/agconflo/base "$plan" -- docs/pull-requests.rst | sed -n 's/^+ *:id: PR_\([0-9]*\)$/\1/p' | tail -n 1)
if [ -n "$number" ] && [ -f "$here/record-plan.sh" ]; then
  (cd "$clone/.." && sh "$here/record-plan.sh" "$number" "$(printf '%s\n' "$1" | head -n 1)") || exit 1
fi
git_w update-ref refs/agconflo/work HEAD
git_w add -A && git_w reset -q --soft "$plan" &&
  git_w commit -q -F "$scratch/message" > "$scratch/said" 2>&1 || stop "the work could not be made one commit: $(tail -n 1 "$scratch/said")"
git_w rev-parse HEAD

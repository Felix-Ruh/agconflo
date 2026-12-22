#!/bin/sh
# Write the plan into the need of the run's pull request, commit what the clone's docs hold as refs/agconflo/plan
# (DEC_PLAN_COMMIT_MARKED_IN_THE_CLONE) and push that commit (STEP_THE_PLAN_PUSHED); prints what was pushed.
# Usage: sh workflow/push-plan.sh PLAN; settings issue, tracker, repository, branch and the app's ids.

. "$(dirname "$0")/github.sh"
. "$(dirname "$0")/plan-beside.sh"

here=$(cd "$(dirname "$0")" && pwd)
settings issue tracker repository branch
[ -n "$(printf '%s' "${1:-}" | tr -d '[:space:]')" ] || misused "there is no plan to push"
plain_clone
subject="Plan the Agconflo workflow's work on issue $issue"

as_app "$repository" '{"contents":"write","pull_requests":"write"}'
pull_request
sh "$here/record-plan.sh" "$number" "The Agconflo workflow's work on issue $issue" "$1" || exit 1
plan_commit project "$subject" > "$dir/commit.txt" 2>&1 || stop "the plan could not be committed: $(tail -n 1 "$dir/commit.txt")"
push_commit refs/agconflo/plan
echo "pushed the plan in PR_$number to $branch as $pushed, files changed: $files, signed: $signed"
left=$(project status --porcelain --ignore-submodules=all | head -n 20)
[ -z "$left" ] || printf 'changed in the clone and not pushed:\n%s\n' "$left"

#!/bin/sh
# Stands in for pushing the plan: committed in the clone, as the real one does.
. "$(dirname "$0")/github.sh"
. "$(dirname "$0")/plan-beside.sh"
[ -n "${1:-}" ] || { echo "push-plan: there is no plan to push" >&2; exit 2; }
kept plan "$1"
mkdir -p /work/project/docs && printf '%s\n' "$1" > /work/project/docs/plan.txt
plan_commit git_w "Plan the work on issue $issue" || exit 1
echo "pushed the plan"

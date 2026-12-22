#!/bin/sh
# Stands in for pushing the plan: committed in the clone, as the real one does.
. "$(dirname "$0")/github.sh"
[ -n "${1:-}" ] || { echo "push-plan: there is no plan to push" >&2; exit 2; }
kept plan "$1"
mkdir -p /work/project/docs && printf '%s\n' "$1" > /work/project/docs/plan.txt
git_w add -A && git_w commit -q -m "Plan the work on issue $issue" && git_w update-ref refs/agconflo/plan HEAD || exit 1
echo "pushed the plan"

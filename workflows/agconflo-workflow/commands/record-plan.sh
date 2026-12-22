#!/bin/sh
# Write the need of a pull request of the run in the clone's requirements graph: its title, and its plan where one is
# given (STEP_THE_PLAN_PUSHED). It reaches nothing outside and commits nothing.
# Usage: sh workflow/record-plan.sh NUMBER TITLE [PLAN]; settings issue and tracker for a need that is new.

set -u

stop() { echo "record-plan: $1" >&2; exit 1; }
[ $# -ge 2 ] || { echo "record-plan: usage: sh workflow/record-plan.sh NUMBER TITLE [PLAN]" >&2; exit 2; }
number=$1
title=$(printf '%s' "$2" | tr '\n' ' ')
case $number in '' | *[!0-9]*) echo "record-plan: '$number' is no pull request's number" >&2; exit 2 ;; esac
cd project 2> /dev/null && [ -f docs/pull-requests.rst ] || stop "there is no clone with docs/pull-requests.rst at project"

edit() { said=$(workflow-edit "$@" 2>&1) || stop "the need PR_$number could not be written: $said"; }

if grep -q "^   :id: PR_$number\$" docs/pull-requests.rst; then
  edit set docs "PR_$number" title "$title"
else
  last=$(grep -o '^   :id: PR_[0-9]*$' docs/pull-requests.rst | tail -n 1 | sed 's/.*:id: //')
  [ -n "$last" ] || stop "docs/pull-requests.rst holds no need to put the new one after"
  edit insert docs "$last" pull_request "PR_$number" "$title"
  edit set docs "PR_$number" issues "${tracker:?}#${issue:?}"
fi
if [ $# -ge 3 ]; then
  plan=$(printf '%s\n' "$3" | tr -d '\r' | expand | sed 's/ *$//; /./s/^/  /')
  edit set docs "PR_$number" content "The plan its run made, as its steps wrote it::

$plan"
fi

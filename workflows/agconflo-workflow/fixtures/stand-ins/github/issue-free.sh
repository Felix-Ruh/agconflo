#!/bin/sh
# Stands in for asking whether the issue has a run: a scenario's file issue-taken, put beside this, says that it has.
[ ! -f "$(dirname "$0")/issue-taken" ] || { echo "issue-free: $(cat "$(dirname "$0")/issue-taken")" >&2; exit 1; }

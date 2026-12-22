#!/bin/sh
# Apply an edit writing a test and hold the project to its build; where either fails, everything changed since the
# last commit is taken back, needs of the graph included: sh workflow/apply-test.sh BLOCK.

. "$(dirname "$0")/project.sh"
sh "$here/apply.sh" "${1:-}" > "$scratch/said" 2>&1 && sh "$here/check.sh" >> "$scratch/said" 2>&1
status=$?
clip 12000 < "$scratch/said"
if [ "$status" != 0 ]; then
  git_w reset -q --hard HEAD && git_w clean -fdq || stop "what the edit changed could not be taken back"
fi
exit "$status"

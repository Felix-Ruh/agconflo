#!/bin/sh
# Take a test that proves nothing out of the work again: sh workflow/take-out.sh COMMIT

. "$(dirname "$0")/project.sh"
subject=$(git_w log -1 --format=%s "${1:-}" 2> /dev/null) || stop "there is no commit ${1:-}"
if git_w revert --no-commit "$1" > "$scratch/said" 2>&1; then
  git_w commit -q -m "wip taken out: $subject" || stop "$1 could not be taken out"
  echo "taken out: $subject"
else
  git_w revert --quit
  git_w reset -q --hard HEAD
  echo "left in, for it could not be taken out alone: $subject"
fi

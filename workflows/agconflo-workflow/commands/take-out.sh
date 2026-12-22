#!/bin/sh
# Take a test that proves nothing out of the work again: sh workflow/take-out.sh COMMIT

. "$(dirname "$0")/project.sh"
subject=$(git_w log -1 --format=%s "${1:-}" 2> /dev/null) || stop "there is no commit ${1:-}"
if undo "$clone" "$1"; then
  git_w commit -q -m "wip taken out: $subject" || stop "$1 could not be taken out"
  echo "taken out: $subject"
else
  echo "left in, for it could not be taken out alone: $subject"
fi

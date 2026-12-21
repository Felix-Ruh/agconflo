#!/bin/sh
# Take one change of the work out of a copy and run the project's checks, which must fail; says what came of it and
# notes it on the commit, for the message of the work: sh workflow/prove-change.sh CHANGE, a sheet with its COMMIT and
# KIND. Records, texts and requirements are passed over: no check reads them by what they say.

. "$(dirname "$0")/project.sh"
. "$here/without.sh"
commit=$(field COMMIT "${1:-}") kind=$(field KIND "${1:-}") what=$(field WHAT "${1:-}")
case $kind:$commit in change:*[!0-9a-f]* | change:) echo "PASSED OVER, for it changed nothing: $what"; exit 0 ;; change:*) ;;
  *) echo "PASSED OVER, for no check reads it: $what"; exit 0 ;; esac
[ -n "${gate:-}" ] || stop "the setting gate has no text" 2

copied
without "$commit"
if [ -n "$kept" ]; then
  came="NOT SHOWN: $kept"
else
  run_in "$copy/.." "$gate"
  case $status in
    0) came="NOT CAUGHT: every check passes without it" ;;
    12[67]) came="NOT SHOWN: the checks could not be run (exit status $status)" ;;
    *) came="CAUGHT: without it the checks fail" ;;
  esac
fi
git_w notes --ref=agconflo add -f -m "$came" "$commit" 2> /dev/null || stop "what came of it could not be noted"
printf '%s: %s\n' "$came" "$what"
[ -n "$kept" ] || clip 3000 < "$scratch/out"

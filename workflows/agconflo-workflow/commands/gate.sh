#!/bin/sh
# Every check of the project on a copy of it as it stands; exits as they do: sh workflow/gate.sh; setting gate.

. "$(dirname "$0")/project.sh"
[ -n "${gate:-}" ] || stop "the setting gate has no text" 2
copied
run_in "$copy/.." "$gate"
clip 20000 < "$scratch/out"
exit "$status"

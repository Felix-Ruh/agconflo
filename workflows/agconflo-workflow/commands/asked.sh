#!/bin/sh
# Run what the project's profile gives as a setting, with the values after it as $1 on, in /work, and clip what it
# prints: sh workflow/asked.sh SETTING [VALUE...]. Its exit status is the setting's.

. "$(dirname "$0")/project.sh"
name=${1:-}
[ -n "$name" ] || stop "usage: sh workflow/asked.sh SETTING [VALUE...]" 2
shift
eval "asked=\${$name:-}"
[ -n "$asked" ] || stop "the setting $name has no text" 2
(cd "$clone/.." && sh -c "$asked" "$name" "$@") > "$scratch/out" 2>&1
status=$?
clip 100000 < "$scratch/out"
exit "$status"

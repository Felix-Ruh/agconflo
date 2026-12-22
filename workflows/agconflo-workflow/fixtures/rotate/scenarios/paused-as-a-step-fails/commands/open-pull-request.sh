#!/bin/sh
# Stands in for opening the pull request, whose number is 12, and fails the first time, three seconds after it says it began.
. "$(dirname "$0")/github.sh"
[ -e "$said/opening" ] || { : > "$said/opening"; sleep 3; echo "open-pull-request: GitHub cannot be reached" >&2; exit 1; }
kept opened "issue $issue on $branch against $base_branch"
echo 12

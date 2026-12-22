#!/bin/sh
# Stands in for opening the pull request, whose number is 12.
. "$(dirname "$0")/github.sh"
kept opened "issue $issue on $branch against $base_branch"
echo 12

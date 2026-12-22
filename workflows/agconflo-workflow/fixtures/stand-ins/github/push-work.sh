#!/bin/sh
# Stands in for pushing the work.
. "$(dirname "$0")/github.sh"
git_w rev-parse -q --verify "$1^{commit}" > /dev/null || { echo "push-work: '$1' names no commit" >&2; exit 2; }
kept work "$(git_w log -1 --format=%B "$1")" "$(git_w show --stat --format= "$1")"
echo "pushed the work"

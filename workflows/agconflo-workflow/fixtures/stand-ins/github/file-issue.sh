#!/bin/sh
# Stands in for filing an issue.
. "$(dirname "$0")/github.sh"
[ -n "${1:-}" ] && [ -n "${2:-}" ] || { echo "file-issue: an issue needs a title and a text" >&2; exit 2; }
kept filed "$@"
echo $((20 + number))

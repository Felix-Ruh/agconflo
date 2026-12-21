#!/bin/sh
# Stands in for recording what went wrong in a pull request of its own.
. "$(dirname "$0")/github.sh"
[ -n "${1:-}" ] && [ -n "${2:-}" ] || { echo "record-in-its-own-pr: what went wrong is not said" >&2; exit 2; }
kept wrong "$@"
echo "recorded in pull request 13"

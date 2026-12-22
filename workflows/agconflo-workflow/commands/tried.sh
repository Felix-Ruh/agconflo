#!/bin/sh
# The command try.sh ran last in this container, word for word, and no longer kept then; nothing where none was run since:
# sh workflow/tried.sh

. "$(dirname "$0")/project.sh"
kept=$clone/.git/agconflo-tried
[ -f "$kept" ] || exit 0
cat "$kept" && rm -f "$kept"

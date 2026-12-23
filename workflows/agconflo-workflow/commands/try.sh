#!/bin/sh
# Run a command a model tries out as an experiment is run, in this container's own copy of the project, and keep it for tried.sh:
# sh workflow/try.sh COMMAND

. "$(dirname "$0")/project.sh"
[ -n "${1:-}" ] || stop "no command was given"
as_found
printf '%s' "$1" > "$clone/.git/agconflo-tried" || stop "the command could not be kept"
run_in "$clone" "$1"
clip 20000 < "$scratch/out"
exit "$status"

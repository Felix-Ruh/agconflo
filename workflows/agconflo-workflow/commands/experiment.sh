#!/bin/sh
# Run a command by itself in this container's copy of the project, put back first to how the run found it:
# sh workflow/experiment.sh COMMAND

. "$(dirname "$0")/project.sh"
[ -n "${1:-}" ] || stop "no command was found to run"
as_found
run_in "$clone" "$1"
clip 20000 < "$scratch/out"
exit "$status"

#!/bin/sh
# Run a command a model tries out, in this container's own copy of the project: sh workflow/try.sh COMMAND

. "$(dirname "$0")/project.sh"
anew "$clone"
run_in "$clone" "${1:-}"
clip 20000 < "$scratch/out"
exit "$status"

#!/bin/sh
# Run a command by itself in this container's copy of the project, put back first to how the run found it:
# sh workflow/experiment.sh COMMAND

. "$(dirname "$0")/project.sh"
[ -n "${1:-}" ] || stop "no command was found to run"
started=refs/agconflo/started
git_w rev-parse -q --verify "$started" > /dev/null || git_w update-ref "$started" HEAD || stop "the project's copy has no commit"
{ git_w reset -q --hard && git_w checkout -q --detach "$started" && git_w clean -fdq; } 2> "$scratch/said" ||
  stop "the project's copy could not be put back: $(tail -n 1 "$scratch/said")"
anew "$clone"
run_in "$clone" "$1"
clip 20000 < "$scratch/out"
exit "$status"

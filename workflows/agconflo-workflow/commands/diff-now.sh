#!/bin/sh
# What stands changed in the project since its last commit, new files included: sh workflow/diff-now.sh

. "$(dirname "$0")/project.sh"
git_w add -A && git_w diff --cached --no-color > "$scratch/diff" || stop "what changed could not be read"
[ -s "$scratch/diff" ] || echo "(nothing changed)"
clip 60000 < "$scratch/diff"

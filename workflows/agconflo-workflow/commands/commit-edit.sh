#!/bin/sh
# Commit what stands changed as one step of the work, its kind and what it is in the subject, "wip KIND: WHAT", and
# print the commit; nothing where nothing changed: sh workflow/commit-edit.sh KIND WHAT

. "$(dirname "$0")/project.sh"
[ $# -eq 2 ] || stop "usage: sh workflow/commit-edit.sh KIND WHAT" 2
git_w add -A || stop "what changed could not be added"
git_w diff --cached --quiet && exit 0
printf 'wip %s: %s\n' "$1" "$(printf '%s\n' "$2" | head -n 1)" > "$scratch/message"
git_w commit -q -F "$scratch/message" > "$scratch/said" 2>&1 || stop "it could not be committed: $(tail -n 1 "$scratch/said")"
git_w rev-parse HEAD

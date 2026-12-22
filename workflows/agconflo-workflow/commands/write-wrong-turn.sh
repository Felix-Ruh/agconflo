#!/bin/sh
# Have the project's own script write why the run's change was found wrong into a commit of its own on the code the run
# started from, refs/agconflo/wrong, and print what it printed (DEC_WRONG_TURN_WRITTEN_WITHOUT_THE_KEY). Called again it
# leaves that commit as it is: sh workflow/write-wrong-turn.sh OBSERVATION BODY; settings issue, tracker, record_wrong_turn.

. "$(dirname "$0")/project.sh"
[ -n "${1:-}" ] && [ -n "${2:-}" ] || stop "usage: sh workflow/write-wrong-turn.sh OBSERVATION BODY" 2
[ -n "${record_wrong_turn:-}" ] || stop "the setting record_wrong_turn has no text" 2
if git_w log -1 --format=%B refs/agconflo/wrong 2> /dev/null; then exit 0; fi

copied
{ git_w -C "$copy" checkout -q -f --detach refs/agconflo/base && git_w -C "$copy" clean -fdq; } > "$scratch/out" 2>&1 ||
  stop "the code the run started from could not be laid out: $(tail -n 1 "$scratch/out")"
run_in "$copy/.." "$record_wrong_turn" "$1" "$2"
[ "$status" = 0 ] || stop "why the change was wrong could not be written: $(tail -n 3 "$scratch/out" | tr '\n' ' ')"
git_w -C "$copy" add -A
! git_w -C "$copy" diff --cached --quiet || stop "the project's script wrote nothing"
printf 'Record why the change for issue %s was found wrong\n\n%s\n\n%s\n' "${issue:?}" "$1" "$(tail -n 1 "$scratch/out")" > "$scratch/message"
git_w -C "$copy" commit -q -F "$scratch/message" > "$scratch/said" 2>&1 || stop "it could not be committed: $(tail -n 1 "$scratch/said")"
git_w fetch -q "$copy" HEAD:refs/agconflo/wrong > "$scratch/said" 2>&1 || stop "the commit could not be kept: $(tail -n 1 "$scratch/said")"
cat "$scratch/message"

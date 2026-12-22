#!/bin/sh
# The work done since the plan was pushed: sh workflow/work.sh diff, whole or not at all, what the setting `generated`
# names left out; commits, a line each with its kind; or older, the defects noted by note-older.sh, a list.

. "$(dirname "$0")/project.sh"
since=refs/agconflo/plan
git_w rev-parse -q --verify "$since" > /dev/null || since=refs/agconflo/base
case ${1:-} in
  diff)
    set --
    for path in ${generated:-}; do set -- "$@" ":(exclude)$path"; done
    git_w diff --no-color "$since" HEAD -- . "$@" > "$scratch/diff" || stop "the work's changes could not be read"
    length=$(wc -c < "$scratch/diff")
    [ "$length" -le 400000 ] || stop "the work changes $length bytes of text, more than a step can be given"
    [ -s "$scratch/diff" ] || echo "(nothing changed)"
    cat "$scratch/diff"
    ;;
  commits) git_w log --reverse --format='%h %s' "$since..HEAD" ;;
  older) git_w log --reverse --format='%b%x1e' --grep='^wip older defect: ' "$since..HEAD" | tr -d '\n' ;;
  *) stop "usage: sh workflow/work.sh diff|commits|older" 2 ;;
esac

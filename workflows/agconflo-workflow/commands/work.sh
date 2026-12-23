#!/bin/sh
# The work done since the plan was pushed: sh workflow/work.sh diff, whole or not at all, what the setting `generated`
# names left out; commits, a line each with its kind; changes, those of the code so far, each with its subject and
# its diff, clipped; or older, the defects noted by note-older.sh, a list.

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
  changes)
    git_w log --reverse --format='%s' -p --no-color --grep='^wip change: ' "$since..HEAD" > "$scratch/changes" ||
      stop "the changes so far could not be read"
    clip 60000 < "$scratch/changes"
    ;;
  older) git_w log --reverse --format='%b%x1e' --grep='^wip older defect: ' "$since..HEAD" | tr -d '\n' ;;
  *) stop "usage: sh workflow/work.sh diff|commits|changes|older" 2 ;;
esac

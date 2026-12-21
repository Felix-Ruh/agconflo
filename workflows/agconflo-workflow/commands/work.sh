#!/bin/sh
# The work done since the plan was pushed: sh workflow/work.sh diff, whole or not at all, what the setting `generated`
# names left out; or sh workflow/work.sh commits, a line each with its kind.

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
  *) stop "usage: sh workflow/work.sh diff|commits" 2 ;;
esac

#!/bin/sh
# Comment on the draft pull request of a run that ended early, as its launcher does; prints nothing. One that is no
# draft any more is left alone.
# Usage: sh workflow/comment.sh TEXT; settings repository, branch and the app's ids.

. "$(dirname "$0")/github.sh"

settings repository branch
[ -n "$(printf '%s' "${1:-}" | tr -d '[:space:]')" ] || misused "there is no text to comment with"

as_app "$repository" '{"pull_requests":"write"}'
pull_request
[ "$(jq -r .draft "$dir/pull.json")" = true ] || stop "pull request $number of $repository is no draft, so nothing was said on it"
printf '%s' "$1" | within 65536 | jq -Rs '{body: .}' > "$dir/comment.json"
call_once POST "repos/$repository/issues/$number/comments" "$dir/comment.json"
[ "$status" = 201 ] || stop "pull request $number of $repository could not be commented on: $(why)"

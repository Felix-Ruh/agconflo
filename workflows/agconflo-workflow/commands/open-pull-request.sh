#!/bin/sh
# Open the run's draft pull request on a new branch holding one empty commit on the clone's HEAD, and print its
# number (STEP_OPEN_THE_PR). It writes nothing in the clone, and leaves alone an issue that has a branch or an open one.
# Usage: sh workflow/open-pull-request.sh; settings issue, tracker, repository, base_branch, branch and the app's ids.

. "$(dirname "$0")/github.sh"

settings issue tracker repository base_branch branch
closes="Closes $tracker#$issue"
plain_clone
head=$(project rev-parse --verify --quiet 'HEAD^{commit}') || misused "the clone at project holds no commit"
tree=$(project rev-parse 'HEAD^{tree}')

as_app "$repository" '{"contents":"write","pull_requests":"write"}'
call GET "repos/$repository/git/commits/$head"
case $status in 200 | 404 | 422) ;; *) stop "the base $head could not be looked for on $repository: $(why)" ;; esac
[ "$status" = 200 ] && [ "$(field .tree.sha)" = "$tree" ] ||
  stop "the clone's commit $head is not on $repository, so no branch can start from it"

call GET "repos/$repository/git/matching-refs/heads/$branch"
[ "$status" = 200 ] || stop "the branches of $repository could not be listed: $(why)"
[ "$(printf '%s' "$answer" | jq --arg ref "refs/heads/$branch" 'map(select(.ref == $ref)) | length')" = 0 ] ||
  stop "$repository has a branch $branch already: issue $issue has one run at a time"

page=1
while :; do
  call GET "repos/$repository/pulls?state=open&per_page=100&page=$page"
  [ "$status" = 200 ] || stop "the open pull requests of $repository could not be listed: $(why)"
  open=$(printf '%s' "$answer" | jq -r --arg closes "$closes" \
    'map(select((.body // "") | split("\n") | map(rtrimstr("\r")) | index($closes))) | .[0].number // empty')
  [ -z "$open" ] || stop "pull request $open of $repository is open for issue $issue already"
  [ "$(field length)" = 100 ] || break
  page=$((page + 1))
done

printf "Open the Agconflo workflow's work on issue %s" "$issue" > "$dir/message"
make_commit "$tree" "$head"
jq -n --arg ref "refs/heads/$branch" --arg sha "$pushed" '{ref: $ref, sha: $sha}' > "$dir/ref.json"
call_once POST "repos/$repository/git/refs" "$dir/ref.json"
[ "$status" = 201 ] || stop "the branch $branch could not be made: $(why)"

jq -n --arg title "The Agconflo workflow's work on issue $issue" --arg head "$branch" --arg base "$base_branch" \
  --arg body "$closes

A run of the Agconflo workflow opened this pull request. It pushes its plan and its work here, and merges nothing." \
  '{title: $title, head: $head, base: $base, body: $body, draft: true}' > "$dir/open.json"
call_once POST "repos/$repository/pulls" "$dir/open.json"
[ "$status" = 201 ] || stop "the pull request could not be opened: $(why). The branch $branch holds no work yet; delete it before the next run"
field .number

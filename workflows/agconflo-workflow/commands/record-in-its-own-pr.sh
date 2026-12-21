#!/bin/sh
# Push the commit write-wrong-turn.sh kept in the clone to a branch of its own, open the pull request holding it and
# print that one's number (STEP_RECORD_WHAT_WENT_WRONG, DEC_WRONG_TURN_WRITTEN_WITHOUT_THE_KEY). Called again it goes on
# from what it did. Usage: sh workflow/record-in-its-own-pr.sh; settings as open-pull-request.sh's.

. "$(dirname "$0")/github.sh"

settings issue tracker repository base_branch branch
plain_clone
wrong=$(project rev-parse --verify --quiet 'refs/agconflo/wrong^{commit}') || misused "the clone holds no refs/agconflo/wrong"
start=$(project rev-parse --verify --quiet "$wrong^") || misused "refs/agconflo/wrong starts from no commit"

as_app "$repository" '{"contents":"write","pull_requests":"write"}'
pull_request
run=$number
branch=$branch-wrong-turn-$(project log -1 --format=%cd --date=format:%Y%m%d-%H%M%S "$wrong")

call GET "repos/$repository/git/matching-refs/heads/$branch"
[ "$status" = 200 ] || stop "the branches of $repository could not be listed: $(why)"
if [ "$(printf '%s' "$answer" | jq --arg ref "refs/heads/$branch" 'map(select(.ref == $ref)) | length')" = 0 ]; then
  jq -n --arg ref "refs/heads/$branch" --arg sha "$start" '{ref: $ref, sha: $sha}' > "$dir/ref.json"
  call_once POST "repos/$repository/git/refs" "$dir/ref.json"
  [ "$status" = 201 ] || stop "the branch $branch could not be made on $start: $(why)"
fi
push_commit "$wrong"

call GET "repos/$repository/pulls?state=all&per_page=100&head=${repository%%/*}:$branch"
[ "$status" = 200 ] || stop "the pull requests of $repository could not be listed: $(why)"
opened=$(printf '%s' "$answer" | jq -r --arg branch "$branch" 'map(select(.head.ref == $branch)) | .[0].number // empty')
if [ -z "$opened" ]; then
  project log -1 --format=%b "$wrong" | within 60000 > "$dir/said"
  jq -n --arg title "$(project log -1 --format=%s "$wrong")" --arg head "$branch" --arg base "$base_branch" \
    --arg from "A run of the Agconflo workflow on $tracker#$issue made a change in #$run and found it wrong. This records why, so that the next change for that issue can avoid it; it holds nothing of the change." \
    --rawfile said "$dir/said" '{title: $title, head: $head, base: $base, body: ($from + "\n\n" + $said), draft: false}' > "$dir/open.json"
  call_once POST "repos/$repository/pulls" "$dir/open.json"
  [ "$status" = 201 ] || stop "the pull request could not be opened: $(why). The branch $branch holds the record"
  opened=$(field .number)
fi
echo "recorded in pull request $opened"

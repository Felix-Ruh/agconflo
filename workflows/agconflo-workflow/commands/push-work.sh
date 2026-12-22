#!/bin/sh
# Push the clone's commit of the work, give the run's pull request its message as title and description and mark it
# ready (STEP_PUSH_THE_WORK); prints what was pushed. Run again after a failure it goes on where it stopped.
# Usage: sh workflow/push-work.sh [COMMIT], by default HEAD; settings issue, tracker, repository, branch, the app's ids.

. "$(dirname "$0")/github.sh"

settings issue tracker repository branch
commit=$(printf '%s' "${1:-HEAD}" | tr -d '[:space:]')
case $commit in -* | *[!A-Za-z0-9._/-]*) misused "'$commit' names no commit" ;; esac
plain_clone

as_app "$repository" '{"contents":"write","pull_requests":"write"}'
pull_request
push_commit "$commit"

jq -Rs --arg closes "Closes $tracker#$issue" '(split("\n")[0]) as $subject
  | {title: $subject[:256], body: ($closes + "\n\n" + (.[($subject | length):] | sub("^\\s+"; "")))}' "$dir/message" > "$dir/edit.json"
jq -j .body "$dir/edit.json" | within 65536 > "$dir/body"
jq --rawfile body "$dir/body" '.body = $body' "$dir/edit.json" > "$dir/edited.json"
call PATCH "repos/$repository/pulls/$number" "$dir/edited.json"
[ "$status" = 200 ] || stop "$pushed is pushed, but pull request $number could not be given its title and description: $(why)"

if [ "$(field .draft)" != false ]; then
  jq '{query: "mutation($id: ID!) { markPullRequestReadyForReview(input: {pullRequestId: $id}) { pullRequest { isDraft } } }",
    variables: {id: .node_id}}' "$dir/pull.json" > "$dir/ready.json"
  call_once POST graphql "$dir/ready.json"
  [ "$status" = 200 ] && [ "$(field .data.markPullRequestReadyForReview.pullRequest.isDraft)" = false ] ||
    stop "$pushed is pushed, but pull request $number could not be marked ready: $(why)"
fi
echo "pushed the work to $branch as $pushed, files changed: $files, signed: $signed"
echo "pull request $number is ready for review: https://github.com/$repository/pull/$number"
left=$(project status --porcelain --ignore-submodules=all | head -n 20)
[ -z "$left" ] || printf 'changed in the clone and in no commit pushed:\n%s\n' "$left"

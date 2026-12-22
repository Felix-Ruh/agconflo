#!/bin/sh
# Print an issue of the tracker as text: its title, its body and every comment with its date (STEP_READ_THE_ISSUE).
# Usage: sh workflow/read-issue.sh [NUMBER], by default the setting issue; settings tracker, github_client and
# github_installation.

. "$(dirname "$0")/github.sh"

number=$(printf '%s' "${1:-${issue:-}}" | tr -d '[:space:]')
case $number in '' | *[!0-9]*) misused "an issue is named by its number, not '$number'" ;; esac
settings tracker

as_app "$tracker" '{"issues":"read"}'
call GET "repos/$tracker/issues/$number"
case $status in
  200) ;;
  301) stop "issue $number of $tracker was moved to another repository" ;;
  404) stop "$tracker has no issue $number that the app may read" ;;
  *) stop "issue $number of $tracker could not be read: $(why)" ;;
esac
[ "$(field 'has("pull_request")')" = false ] || stop "$number of $tracker is a pull request, not an issue"
field '"\(.title)\n\n\((.body // "") | gsub("\r"; "") | if test("[^\\s]") then . else "(The issue has no text but its title.)" end)"' \
  > "$dir/text" || stop "the text of issue $number of $tracker could not be kept"
comments=$(field .comments)

page=1 read=0
while [ "$read" -lt "$comments" ]; do
  call GET "repos/$tracker/issues/$number/comments?per_page=100&page=$page"
  [ "$status" = 200 ] || stop "the comments of issue $number of $tracker could not be read: $(why)"
  got=$(field length)
  [ "$got" -gt 0 ] || break
  field '.[] | "\nA comment of \(.created_at[0:10]):\n\n\((.body // "") | gsub("\r"; ""))"' >> "$dir/text" ||
    stop "the comments of issue $number of $tracker could not be kept"
  read=$((read + got)) page=$((page + 1))
done
[ "$read" -ge "$comments" ] ||
  printf '\n(GitHub counts %s comments and gave %s of them.)\n' "$comments" "$read" >> "$dir/text"
cat "$dir/text"

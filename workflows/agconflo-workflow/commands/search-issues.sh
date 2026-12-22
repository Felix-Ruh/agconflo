#!/bin/sh
# Search the tracker's issues, open and closed, for any of the first six words given, and print the first eight as a
# list (STEP_SEARCH, DEC_TRACKER_SEARCHED_FOR_ANY_WORD, DEC_LIST_SPLIT_BY_RECORD_SEPARATOR); nothing where none is found.
# Usage: sh workflow/search-issues.sh WORDS; settings tracker, github_client and github_installation.

. "$(dirname "$0")/github.sh"

settings tracker
words=$(printf '%s' "${1:-}" | jq -Rrs '[gsub("[^\\p{L}\\p{N}_.-]+"; " ") | split(" ")[] | sub("^[-.]+"; "") | sub("[-.]+$"; "")
    | select(. != "" and (ascii_downcase | IN("and", "or", "not") | not)) | .[:40]]
  | reduce .[] as $word ([]; if index($word) then . else . + [$word] end) | .[:6] | join(" OR ")')
[ -n "$words" ] || misused "there are no words to search for"

as_app "$tracker" '{"issues":"read"}'
asked=1
while :; do
  call GET "search/issues?per_page=8&q=$(jq -rn --arg q "repo:$tracker is:issue $words" '$q | @uri')"
  [ "$status" = 200 ] || stop "$tracker could not be searched: $(why)"
  [ "$(field .incomplete_results)" = true ] || break
  [ "$asked" -lt 3 ] || stop "GitHub gave up on searching $tracker before its end, three times"
  sleep $((asked * 2))
  asked=$((asked + 1))
done
printf '%s' "$answer" | jq -rj '[.items[] | "#\(.number) \(.title) (\(.state))\n\n\((.body // "") | gsub("\r"; "")
    | if length > 4000 then .[:4000] + "\n(cut here, \(length - 4000) more characters)" else . end)" | gsub("\u001e"; " ")]
  | join("\u001e")'

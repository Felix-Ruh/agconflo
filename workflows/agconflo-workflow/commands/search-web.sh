#!/bin/sh
# Search the web through the workflow's own search service and print the first ten results as a list, each its title,
# address and excerpt (DEC_OWN_SEARCH_INSTANCE, DEC_LIST_SPLIT_BY_RECORD_SEPARATOR); nothing where nothing is found.
# Usage: sh workflow/search-web.sh QUERY; setting search_url. Exit status: 0 searched; 1 not, saying why; 2 no query.

stop() { echo "search-web: $1" >&2; exit "${2:-1}"; }

# The query without the marks SearXNG takes a word starting with for a command.
query=$(printf '%s' "${1:-}" | tr -s '[:space:]' ' ' | sed 's/^ //; s/ $//; s/\(^\| \)[!:<?]\{1,\}/\1/g')
[ -n "$query" ] || stop "usage: sh workflow/search-web.sh QUERY" 2
[ -n "${search_url:-}" ] || stop "the setting search_url has no text" 2

tries=1
while :; do
  answer=$(printf '%s' "$query" | curl -q -sS -f --noproxy '*' --connect-timeout 5 --max-time 45 -G \
    --data-urlencode q@- --data format=json "$search_url/search" 2>&1) ||
    stop "the search service at $search_url does not answer: $(printf '%s' "$answer" | sed 's/^curl: ([0-9]*) //' | tail -n 1)"
  printf '%s' "$answer" | jq -e '.results | type == "array"' > /dev/null 2>&1 || stop "the search service at $search_url gave no results to read"
  silent=$(printf '%s' "$answer" | jq -r 'if (.results | length) == 0 then [.unresponsive_engines[]? | join(": ")] | join(", ") else "" end')
  [ -n "$silent" ] || break
  [ "$tries" -lt 2 ] || stop "no search engine answered ($silent)"
  tries=$((tries + 1))
  sleep 5
done
printf '%s' "$answer" | jq -rj '
  def line($most): (. // "") | tostring | gsub("[\\s\\p{Cc}]+"; " ") | sub("^ "; "") | sub(" $"; "") | if length > $most then .[:$most] + "..." else . end;
  [.results[] | select(.url | test("^https?://")) | "\(.title | line(200))\n\(.url | line(2000))\n\(.content | line(600))"] | .[:10] | join("\u001e")'

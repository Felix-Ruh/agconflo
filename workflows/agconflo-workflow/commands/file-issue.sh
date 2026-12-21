#!/bin/sh
# File an issue in the tracker, its sections one after the other, and print its number (STEP_FILE_IT).
# Usage: sh workflow/file-issue.sh TITLE SECTION...; settings tracker, github_client and github_installation.

. "$(dirname "$0")/github.sh"

settings tracker
title=$(printf '%s' "${1:-}" | tr -s '[:space:]' ' ' | sed 's/^ //; s/ $//')
[ $# -ge 2 ] && [ -n "$title" ] || misused "an issue needs a title and a text"
shift
for section in "$@"; do printf '%s\n\n' "$section"; done | jq -Rsj 'sub("^\\s+"; "") | sub("\\s+$"; "")' | within 65536 > "$dir/body"
[ -s "$dir/body" ] || misused "the issue '$title' has no text"

as_app "$tracker" '{"issues":"write"}'
jq -n --arg title "$title" --rawfile body "$dir/body" \
  '{title: (if ($title | length) > 256 then $title[:253] + "..." else $title end), body: $body}' > "$dir/issue.json"
call_once POST "repos/$tracker/issues" "$dir/issue.json"
[ "$status" = 201 ] || stop "the issue '$title' could not be filed in $tracker: $(why)"
field .number

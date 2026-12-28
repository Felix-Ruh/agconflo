#!/bin/sh
# One need of the graph as a text, its id and title, its statement or observation and its body; nothing for what is no need:
# sh profile/need-text.sh ID

. "$(dirname "$0")/graph.sh"
case ${1:-} in '' | *[!A-Z0-9_]*) exit 0 ;; esac
ask "MATCH (n) WHERE n.id = \"$1\" RETURN n.id AS id, n.title AS title, n.statement AS statement, n.observation AS observation, n.content AS content" \
  '.[] | "\(.id): \(.title)", ((.statement, .observation, .content) | select(. != null and . != "") | "\n" + .)'

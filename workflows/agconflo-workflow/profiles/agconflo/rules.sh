#!/bin/sh
# The rules a step of a workflow keeps during activities, "ID: statement" a line: sh profile/rules.sh all ACTIVITY...,
# or reviewed ACTIVITY... without those a gate checks.

. "$(dirname "$0")/graph.sh"
which=${1:-}
[ $# -gt 1 ] || stop "usage: sh profile/rules.sh all|reviewed ACTIVITY..."
shift
case $which in all) but='' ;; reviewed) but=' AND r.checked = "review"' ;; *) stop "the rules are all or reviewed" ;; esac
activities=$(printf '%s\n' "$@" | listed)
ask "MATCH (r:rule)-[:during]->(a:activity) WHERE a.id IN $activities AND r.audience IN [\"all\", \"workflow\"]$but RETURN DISTINCT r.id AS id, r.statement AS statement ORDER BY id" \
  '.[] | "\(.id): \(.statement)"'

#!/bin/sh
# Those of the ids given, one a line, that are requirements: sh profile/requirements-among.sh IDS

. "$(dirname "$0")/graph.sh"
ids=$(printf '%s\n' "${1:-}" | listed)
[ "$ids" != '[]' ] || exit 0
ask "MATCH (n) WHERE n.type IN [\"stkh_req\", \"feat_req\", \"comp_req\"] AND n.id IN $ids RETURN n.id AS id" '.[].id'

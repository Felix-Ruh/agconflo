# What the profile's scripts asking Agconflo's requirements graph share; each reads it with "." and runs in /work.

set -u
command=$(basename "$0" .sh)
cd "${AGCONFLO_PROJECT:-project}" || exit 2
scratch=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch"' EXIT

stop() { echo "$command: $1" >&2; exit 1; }

# ask QUERY FILTER: the rows of a query as jq prints them.
ask() {
  tools/ubc query cypher --project docs --strict --no-cache --format json "$1" > "$scratch/rows" 2> "$scratch/said" ||
    stop "the graph does not answer: $(grep -v '^Building\|^Processing' "$scratch/said" | tail -n 3)"
  jq -r "$2" "$scratch/rows"
}

# listed: the ids of standard input, one a line, as a list of the query language; those that are no id are left out.
listed() {
  grep -oE '[A-Z][A-Z0-9]*(_[A-Z0-9]+)+' | sort -u | jq -Rnc '[inputs]'
}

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

# line MOST TEXT: the text as one line of plain characters, cut after a word where it is longer.
line() {
  printf '%s' "$2" | iconv -f UTF-8 -t ASCII//TRANSLIT -c | tr '\n\t' '  ' | tr -s ' ' | sed 's/^ //; s/ $//' |
    awk -v most="$1" '{ if (length($0) > most) { $0 = substr($0, 1, most - 3); sub(/ [^ ]*$/, ""); $0 = $0 "..." } print }'
}

# listed: the ids of standard input, one a line, as a list of the query language; those that are no id are left out.
listed() {
  grep -oE '[A-Z][A-Z0-9]*(_[A-Z0-9]+)+' | sort -u | jq -Rnc '[inputs]'
}

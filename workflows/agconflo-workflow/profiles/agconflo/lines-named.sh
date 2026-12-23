#!/bin/sh
# Each line of a file that a need changed since the base names by its number, with the marker that stands there to be named in its
# place (DEC_CODE_NAMED_BY_ITS_MARKER); evidence and plans speak of one commit and may: sh profile/lines-named.sh. Exit status: 1 any.

here=$(cd "$(dirname "$0")" && pwd)
. "$here/graph.sh"
git diff -U0 --no-color refs/agconflo/base -- docs ':!docs/evidence' ':!docs/pull-requests.rst' | grep '^+' |
  grep -oE '[A-Za-z0-9_./-]+\.(rs|sh|lua|awk|toml):[0-9]+' | sort -u > "$scratch/named"
[ -s "$scratch/named" ] || exit 0
while IFS=: read -r file line; do
  path=$(git ls-files -- "$file" "*/$file" | head -n 1)
  near=""
  [ -z "$path" ] || near=$(awk -v lines="$line" -f "$here/markers.awk" "$path" | grep -oE '(IMPL|TRACE)_[A-Z0-9_]+' | head -n 1)
  echo "$file:$line names a line by its number, and lines move: name the code by its marker${near:+, there $near}"
done < "$scratch/named"
exit 1

#!/bin/sh
# The decisions named by the markers nearest to what the work changed, "ID: statement" a line:
# sh profile/decisions-of-the-change.sh

here=$(cd "$(dirname "$0")" && pwd)
. "$here/graph.sh"
git diff --name-only --diff-filter=d refs/agconflo/plan HEAD -- '*.rs' > "$scratch/files" || stop "the work's changes cannot be read"
while IFS= read -r path; do
  lines=$(git diff -U0 refs/agconflo/plan HEAD -- "$path" | sed -n 's/^@@ -[0-9,]* +\([0-9]*\).*/\1/p' | tr '\n' ' ')
  awk -v lines="$lines" -f "$here/markers.awk" "$path"
done < "$scratch/files" > "$scratch/markers"
ids=$(sed 's/.*\[\([^]]*\)\][^]]*$/\1/' "$scratch/markers" | listed)
[ "$ids" != '[]' ] || exit 0
ask "MATCH (d:dec) WHERE d.id IN $ids RETURN d.id AS id, d.statement AS statement" '.[] | "\(.id): \(.statement)"'

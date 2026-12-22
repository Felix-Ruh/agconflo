#!/bin/sh
# For each name given, one a line, the file it marks a place in, the decision that took a superseded one's place, "-" for a
# document of the graph and where the project has no such file or need, or the name itself: sh profile/place-of.sh NAMES.
# A test's need names no file; its run's title is its crate, with the file of a test outside src, and its function.

. "$(dirname "$0")/graph.sh"
grep -rnoE '@[^,]*,(IMPL|TRACE)_[A-Z0-9_]+' crates workflows 2> /dev/null |
  sed -n 's/^\([^:]*\):[0-9]*:@.*,\([A-Z0-9_]*\)$/\2 \1/p' > "$scratch/places"
ids=$(printf '%s\n' "${1:-}" | listed)
: > "$scratch/needs"
[ "$ids" = '[]' ] || ask "MATCH (n) WHERE n.id IN $ids RETURN n.id AS id" '.[].id' > "$scratch/needs"
ask 'MATCH (new:dec)-[:supersedes]->(old:dec) WHERE old.dec_status = "superseded" RETURN old.id AS old, new.id AS new' \
  '.[] | "\(.old) \(.new)"' > "$scratch/superseded"
git ls-files > "$scratch/files"

# named PATH: the one file of the project of that name, whatever its folder, PATH itself where there are more, "-" for none.
named() {
  awk -v path="$1" -v name="${1##*/}" -F / '$NF == name { found = $0; n++ }
    END { if (n == 1) print found; else if (n) print path; else print "-" }' "$scratch/files"
}
printf '%s\n' "${1:-}" | while IFS= read -r name; do
  place=""
  case $name in
    IMPL_* | TRACE_*) place=$(sed -n "s|^$name ||p" "$scratch/places" | head -n 1) ;;
    TEST[_/]* | RUN_*)
      run=RUN_$(printf '%s' "$name" | sed 's/^TEST[_/]//; s/^RUN_//')
      title=$(jq -r --arg id "$run" 'first(.. | objects | .[$id]? | .title? // empty)' docs/test-runs.json 2> /dev/null)
      crate=${title%% *} function=${title##* }
      [ -z "$title" ] || place=$(grep -rlE "fn ${function##*:}\(" "crates/${crate%%::*}" 2> /dev/null | head -n 1)
      ;;
    */* | *.*) [ -e "$name" ] || place=$(named "$name") ;;
    DEC_*)
      latest=$name
      while newer=$(sed -n "s|^$latest ||p" "$scratch/superseded" | head -n 1) && [ -n "$newer" ]; do latest=$newer; done
      [ "$latest" = "$name" ] || place=$latest
      ;;
  esac
  case ${place:-$name} in docs/*.rst) place=- ;; esac
  if [ -z "$place" ] && printf '%s\n' "$name" | grep -qE '^[A-Z][A-Z0-9]*(_[A-Z0-9]+)+$'; then
    grep -qxF "$name" "$scratch/needs" || place=-
  fi
  printf '%s\n' "${place:-$name}"
done

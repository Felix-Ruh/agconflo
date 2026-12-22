#!/bin/sh
# For each name given, one a line, the file it marks a place in, "-" where the project has no such file or need, or the
# name itself: sh profile/place-of.sh NAMES. A test's need names no file; its run's title is its crate and its function.

. "$(dirname "$0")/graph.sh"
grep -rnoE '@[^,]*,(IMPL|TRACE)_[A-Z0-9_]+' crates workflows 2> /dev/null |
  sed -n 's/^\([^:]*\):[0-9]*:@.*,\([A-Z0-9_]*\)$/\2 \1/p' > "$scratch/places"
ids=$(printf '%s\n' "${1:-}" | listed)
: > "$scratch/needs"
[ "$ids" = '[]' ] || ask "MATCH (n) WHERE n.id IN $ids RETURN n.id AS id" '.[].id' > "$scratch/needs"
printf '%s\n' "${1:-}" | while IFS= read -r name; do
  place=""
  case $name in
    IMPL_* | TRACE_*) place=$(sed -n "s|^$name ||p" "$scratch/places" | head -n 1) ;;
    TEST[_/]* | RUN_*)
      run=RUN_$(printf '%s' "$name" | sed 's/^TEST[_/]//; s/^RUN_//')
      title=$(jq -r --arg id "$run" 'first(.. | objects | .[$id]? | .title? // empty)' docs/test-runs.json 2> /dev/null)
      [ -z "$title" ] || place=$(grep -rlE "fn ${title##*:}\(" "crates/${title%% *}" 2> /dev/null | head -n 1)
      ;;
    */*) [ -e "$name" ] || place=- ;;
  esac
  if [ -z "$place" ] && printf '%s\n' "$name" | grep -qE '^[A-Z][A-Z0-9]*(_[A-Z0-9]+)+$'; then
    grep -qxF "$name" "$scratch/needs" || place=-
  fi
  printf '%s\n' "${place:-$name}"
done

#!/bin/sh
# The rules of the activities the work went through, by the files it changed, less those a gate checks:
# sh profile/rules-of-the-change.sh

here=$(cd "$(dirname "$0")" && pwd)
files=$(git -C "${AGCONFLO_PROJECT:-project}" diff --name-only refs/agconflo/plan HEAD) || exit 1
activities=ACT_IMPLEMENT
for path in $files; do
  case $path in
    docs/ubproject.toml | docs/schemas.json | docs-selftest/*) activities="$activities ACT_CHANGE_METAMODEL" ;;
    docs/tests/* | */tests/* | */test/*) activities="$activities ACT_TEST" ;;
    docs/*) activities="$activities ACT_AUTHOR_NEED ACT_RECORD" ;;
    workflows/*) activities="$activities ACT_WORKFLOW" ;;
  esac
done
sh "$here/rules.sh" reviewed $activities

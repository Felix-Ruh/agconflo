#!/bin/sh
# Note a defect a test of the work met that stood before the change, as a commit changing nothing, for the review to test and
# file (DEC_OLDER_DEFECT_A_TEST_MET): sh workflow/note-older.sh CASE DEFECT; work.sh older prints those noted.

. "$(dirname "$0")/project.sh"
[ -n "${1:-}" ] && [ -n "${2:-}" ] || stop "usage: sh workflow/note-older.sh CASE DEFECT" 2
printf 'wip older defect: %s\n\n%s\n' "$(printf '%s\n' "$1" | head -n 1)" "$2" > "$scratch/message"
git_w commit -q --allow-empty -F "$scratch/message" > "$scratch/said" 2>&1 || stop "it could not be noted: $(tail -n 1 "$scratch/said")"
echo "noted for the review"

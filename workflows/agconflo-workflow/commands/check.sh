#!/bin/sh
# Hold the project as it stands to its build and to its graph's check: sh workflow/check.sh [APPLIED], APPLIED what
# applying the edit gave back, whose first line says its status; one refused is not checked, and is no success.
# Settings build and graph_check.

. "$(dirname "$0")/project.sh"
case ${1:-exit status 0} in "exit status 0"*) ;; *) echo "not checked: the edit was not applied"; exit 1 ;; esac
anew "$clone"
for name in build graph_check; do
  eval "asked=\${$name:-}"
  [ -n "$asked" ] || continue
  run_in "$clone/.." "$asked"
  [ "$status" = 0 ] || { clip 12000 < "$scratch/out"; exit "$status"; }
done
echo "it builds, and the requirements graph is as it has to be"

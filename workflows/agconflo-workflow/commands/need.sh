#!/bin/sh
# Change the project's requirements graph by one need and answer with the graph's check and the change
# (DEC_NEED_NODES_EDIT_BY_A_RUST_TOOL): sh workflow/need.sh set ID PROPERTY VALUE | insert AFTER TYPE ID TITLE |
# link ID LINK TARGET | delete ID. Settings graph_files, graph_check, graph_kept and graph_status.

. "$(dirname "$0")/project.sh"
how=${1:-}
[ $# -gt 1 ] && [ -n "${graph_files:-}" ] || stop "usage: sh workflow/need.sh set|insert|link|delete VALUE..." 2
shift
cd "$clone" || stop "there is no project" 2
case $how in
  set | link | delete)
    workflow-edit "$how" --base refs/agconflo/base --keep "$graph_kept" --status "$graph_status" "$graph_files" "$@"
    ;;
  *) workflow-edit "$how" "$graph_files" "$@" ;;
esac || exit
(cd .. && sh -c "$graph_check") > "$scratch/check" 2>&1
status=$?
clip 12000 < "$scratch/check"
git diff -U1 --no-color HEAD -- "$graph_files" | clip 30000
exit "$status"

#!/bin/sh
# Apply every edit of the block a model answered with, or none of them, or nothing for NONE, each where its old text
# stands in its file once (DEC_CHANGE_MADE_BY_THE_EDITS_IT_TAKES): sh workflow/apply.sh BLOCK; setting graph_files.

. "$(dirname "$0")/project.sh"
cd "$clone" || stop "there is no project" 2
workflow-edit edit ${graph_files:+--refuse "$graph_files"} "${1:-}"

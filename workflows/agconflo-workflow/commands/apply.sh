#!/bin/sh
# Apply one edit, given as the block a model answered with, or nothing for NONE, where its old text stands in the
# file once (DEC_EDIT_APPLIED_BY_ITS_STATUS): sh workflow/apply.sh BLOCK; setting graph_files.

. "$(dirname "$0")/project.sh"
cd "$clone" || stop "there is no project" 2
workflow-edit edit ${graph_files:+--refuse "$graph_files"} "${1:-}"

#!/bin/sh
# Stands in for searching the tracker: two issues for any words but those of a finding nothing is found for.
. "$(dirname "$0")/github.sh"
kept searched "$1"
case $1 in *unheard*) exit 0 ;; esac
printf '#3 rotate.sh follows a link out of its folder (open)\n\nA link named x.log is renamed.\036#5 The usage says nothing of spaces (closed)\n\nIt could.'

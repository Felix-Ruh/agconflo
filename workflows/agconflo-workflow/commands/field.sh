#!/bin/sh
# Print the first line under the line "NAME:" of a sheet given as text: sh workflow/field.sh NAME SHEET

printf '%s\n' "${2:-}" | awk -v name="${1:-}:" 'on { print; exit } $0 == name { on = 1 }'

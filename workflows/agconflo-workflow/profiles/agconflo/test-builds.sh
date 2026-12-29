#!/bin/sh
# Build what a test's command runs and run nothing: the packages it names, else all: sh profile/test-builds.sh COMMAND

cd project || exit 2
packages=$(printf '%s\n' "$1" | grep -oE -- '(-p|--package)[ =]+[a-z][a-z0-9-]*' | sed 's/.*[ =]/-p /' | sort -u)
exec cargo test --quiet --no-run --all-targets ${packages:---workspace}

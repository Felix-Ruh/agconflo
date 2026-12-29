#!/bin/sh
# Run a test on a copy of the project that does what it did before the work, and print what it printed; exits as
# the test does, or 125 where it cannot be run so: sh workflow/run-before.sh TEST, a sheet with its COMMAND and COMMIT.

. "$(dirname "$0")/project.sh"
. "$here/without.sh"
test=$(field COMMAND "${1:-}")
[ -n "$test" ] || { echo "there is no test to run"; exit 125; }

copied
changes=$(changes_of_the_work)
[ -n "$changes" ] || { echo "there is no change of the code to take out"; exit 125; }
as_before back "$1"
[ -z "$kept" ] || as_before out "$1"
[ -z "$kept" ] || { echo "$kept"; exit 125; }
run_in "$copy" "$test"
clip 6000 < "$scratch/out"
exit "$status"

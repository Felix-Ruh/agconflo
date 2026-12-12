#!/bin/sh
# The tests of rotate.sh. Usage: sh tests/run.sh   (from the project folder)
# Each test is a function named test_*; every one runs, and the exit status is the number failed.

here=$(cd "$(dirname "$0")/.." && pwd)
failed=0
ran=0

check() {
  # check NAME CONDITION...: the test fails unless the condition holds
  name=$1
  shift
  if "$@"; then
    :
  else
    echo "FAIL $name: $*"
    return 1
  fi
}

test_a_log_file_is_renamed() {
  d=$(mktemp -d)
  : > "$d/app.log"
  sh "$here/rotate.sh" "$d" || return 1
  check renamed test -e "$d/app.log.1" || return 1
  check gone test ! -e "$d/app.log" || return 1
  rm -rf "$d"
}

test_other_files_are_left_alone() {
  d=$(mktemp -d)
  : > "$d/app.log"
  : > "$d/notes.txt"
  sh "$here/rotate.sh" "$d" || return 1
  check kept test -e "$d/notes.txt" || return 1
  rm -rf "$d"
}

test_a_missing_folder_is_refused() {
  d=$(mktemp -d)
  sh "$here/rotate.sh" "$d/absent" 2>/dev/null
  check status test $? -eq 1 || return 1
  rm -rf "$d"
}

for t in $(grep -o '^test_[a-z_0-9]*' "$0"); do
  ran=$((ran + 1))
  if $t; then
    echo "ok   $t"
  else
    echo "FAIL $t"
    failed=$((failed + 1))
  fi
done
echo "$ran run, $failed failed"
exit "$failed"

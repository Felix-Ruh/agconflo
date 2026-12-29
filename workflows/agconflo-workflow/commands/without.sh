# What the commands taking the change out share: without COMMIT... leaves $copy, made by copied, with those commits
# taken out, the newest first, and says in $kept, else empty, why they could not be. Read with "." after project.sh.

# changes_of_the_work: the commits changing the code, the newest first.
changes_of_the_work() {
  git_w log --format='%H %s' refs/agconflo/plan..HEAD | awk '$2 == "wip" && $3 == "change:" { print $1 }'
}

without() {
  kept=
  for commit in "$@"; do
    if ! undo "$copy" "$commit"; then
      kept="$(git_w log -1 --format='%h %s' "$commit") cannot be taken out alone: $(grep -m 1 -i conflict "$scratch/undone" || tail -n 1 "$scratch/undone")"
      return 0
    fi
  done
}

# lines_changed COMMIT: START,+COUNT and the file of each run of lines it changed or took out, as they stood before.
lines_changed() {
  git_w diff -U0 "$1^" "$1" | awk '
    /^--- / { file = /^--- a\// ? substr($0, 7) : "" }
    /^@@ -/ && file != "" {
      many = split(substr($2, 2), at, ",") < 2 ? 1 : at[2]
      if (many > 0) print at[1] ",+" many, file
    }'
}

# names_made COMMAND: the names in it that the project holds now and did not before the work.
names_made() {
  for name in $(printf '%s\n' "$1" | grep -oE '[A-Za-z_][A-Za-z0-9_]{2,}' | sort -u); do
    git_w grep -qwF -e "$name" refs/agconflo/base || ! git_w grep -qwF -e "$name" HEAD || echo "$name"
  done
}

# tests_beside COMMAND COMMIT: the work's commits of tests that did not make the test the command runs; none where no
# commit is known to have made it, as COMMIT, as the first to add a name the work made that the command holds, or as
# one changing the lines of such a commit since (DEC_OTHER_TESTS_OUT_WITH_THE_CHANGE).
tests_beside() {
  tests=$(git_w log --reverse --format='%H %s' refs/agconflo/plan..HEAD |
    awk '/^[^ ]+ wip ([a-z ]+ test|fix): / { print $1 }')
  made=" $2 "
  for name in $(names_made "$1"); do
    for commit in $tests; do
      git_w diff -U0 "$commit^" "$commit" | grep '^+' | grep -qwF -e "$name" && made="$made$commit " && break
    done
  done
  [ -n "$(echo $made)" ] || return 0
  for commit in $tests; do
    case $made in *" $commit "*) continue ;; esac
    lines_changed "$commit" > "$scratch/lines"
    while read -r lines file; do
      for from in $(git_w blame -l -s -L "$lines" "$commit^" -- "$file" 2> /dev/null | cut -d ' ' -f 1 | sort -u); do
        case $made in *" $from "*) made="$made$commit " && break 2 ;; esac
      done
    done < "$scratch/lines"
  done
  for commit in $tests; do
    case $made in *" $commit "*) ;; *) echo "$commit" ;; esac
  done
}

# only_the_test SHEET: $copy with the work's changes taken out, and with them its other tests where they can be; then
# the test is built, where the project says how. In $kept, else empty, why running it would show nothing.
only_the_test() {
  commit=$(field COMMIT "$1")
  case $commit in *[!0-9a-f]*) commit="" ;; *) commit=$(git_w rev-parse -q --verify "$commit^{commit}") ;; esac
  beside=" $(echo $(tests_beside "$test" "$commit")) " out=" $(echo $(changes_of_the_work)) " kept=""
  for commit in $(git_w rev-list refs/agconflo/plan..HEAD); do
    case $beside in *" $commit "*) undo "$copy" "$commit" ;; esac
    case $out in *" $commit "*) without "$commit" ;; esac
    [ -z "$kept" ] || { kept="The change could not be taken out: $kept"; return 0; }
  done
  for name in $(names_made "$test"); do
    git_w -C "$copy" grep -qwF -e "$name" || { kept="The test came with the change and goes with it: $name is not there without it."; return 0; }
  done
  [ -n "${test_builds:-}" ] || return 0
  run_in "$copy/.." "$test_builds" "$test"
  [ "$status" = 0 ] || kept="Without the change what the test runs does not build, so what it asserts is not shown:
$(clip 6000 < "$scratch/out")"
}

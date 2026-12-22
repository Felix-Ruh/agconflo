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

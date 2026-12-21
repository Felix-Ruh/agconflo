# What the commands taking the change out share: without COMMIT... leaves $copy, made by copied, with those commits
# taken out, the newest first, and says in $kept, else empty, why they could not be. Read with "." after project.sh.

without() {
  kept=
  for commit in "$@"; do
    if ! git_w -C "$copy" revert --no-commit "$commit" > "$scratch/reverted" 2>&1; then
      git_w -C "$copy" revert --quit
      kept="$(git_w log -1 --format='%h %s' "$commit") cannot be taken out alone: $(grep -m 1 -i conflict "$scratch/reverted" || tail -n 1 "$scratch/reverted")"
      return 0
    fi
  done
}

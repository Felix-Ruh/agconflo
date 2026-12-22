# The plan as a commit of its own, for the commands that push it, each reading this with "."; it runs nothing by itself.

# plan_commit GIT SUBJECT: what the clone's docs hold committed as the plan, refs/agconflo/plan, by GIT, the clone's git.
# A plan made after work goes onto the plan before and beside that work, so what comes after the plan is the work still
# (DEC_SECOND_PLAN_BESIDE_THE_WORK); done already, it stays as it is.
plan_commit() {
  planned=$("$1" rev-parse --verify --quiet 'refs/agconflo/plan^{commit}') || planned=""
  worked=""
  [ -z "$planned" ] || [ "$planned" = "$("$1" rev-parse HEAD)" ] || worked="wip plan: "
  "$1" add -A -- docs || return 1
  "$1" diff --cached --quiet || "$1" commit -q -m "$worked$2" || return 1
  if [ -z "$worked" ]; then
    planned=$("$1" rev-parse HEAD)
  elif [ "$("$1" log -1 --format=%s)" = "$worked$2" ]; then
    beside=$("$1" merge-tree --write-tree --merge-base=HEAD^ "$planned" HEAD) || return 1
    [ "$beside" = "$("$1" rev-parse "$planned^{tree}")" ] ||
      planned=$("$1" commit-tree "$beside" -p "$planned" -m "$2, a second attempt") || return 1
  fi
  "$1" update-ref refs/agconflo/plan "$planned"
}

# What the commands working on the project's clone share. Each reads it with "."; it runs nothing by itself.
# Exit status of each command: 0 done; 1 not done, saying why; 2 called without what it needs.

set -u
command=$(basename "$0" .sh)
here=$(cd "$(dirname "$0")" && pwd)
clone=/work/project
[ -d "$clone" ] || clone=$PWD/project

stop() { echo "$command: $1" >&2; exit "${2:-1}"; }

# The clone's git, committing as the workflow, unsigned: what reaches GitHub is made there anew.
git_w() {
  git -C "$clone" -c user.name="agconflo workflow" -c user.email="workflow@agconflo.invalid" \
    -c commit.gpgsign=false -c core.hooksPath=/dev/null "$@"
}

# clip MOST: standard input, or its start and end where it is longer than MOST bytes, saying what is left out.
clip() {
  cat > "$scratch/clip"
  length=$(wc -c < "$scratch/clip")
  if [ "$length" -le "$1" ]; then
    cat "$scratch/clip"
  else
    head -c $(($1 / 2)) "$scratch/clip"
    printf '\n[... %s bytes left out ...]\n' $((length - $1 / 2 * 2))
    tail -c $(($1 / 2)) "$scratch/clip"
  fi
}

# field NAME TEXT: the first line under the line "NAME:" of a sheet handed over as text.
field() {
  printf '%s\n' "$2" | awk -v name="$1:" 'on { print; exit } $0 == name { on = 1 }'
}

# anew FOLDER: each file of the project's in it as if written now, since a build kept in the cache may come from another
# copy that stood at its path, and a build tool goes by the times of files (DEC_COPY_BUILT_ANEW).
anew() {
  git_w -C "$1" ls-files -z --cached --others --exclude-standard | (cd "$1" && xargs -0 -r touch -c -h --) ||
    stop "the project's files could not be given a new time"
}

# as_found: this container's copy of the project put back to how the run found it, whatever a command did to it before.
as_found() {
  started=refs/agconflo/started
  git_w rev-parse -q --verify "$started" > /dev/null || git_w update-ref "$started" HEAD || stop "the project's copy has no commit"
  { git_w reset -q --hard && git_w checkout -q --detach "$started" && git_w clean -fdq; } 2> "$scratch/said" ||
    stop "the project's copy could not be put back: $(tail -n 1 "$scratch/said")"
  anew "$clone"
}

# copied: a copy of the clone as it stands, the profile beside it as in /work, at the same path each time so that
# what was built there before is used again, its folder in $copy; removed when the command ends.
copied() {
  copy=$tmp/copy/project
  rm -rf "$tmp/copy"
  mkdir -p "$tmp/copy" && cp -a "$clone" "$copy" || stop "the project could not be copied"
  anew "$copy"
  [ ! -d "$clone/../profile" ] || ln -s "$(cd "$clone/." && cd .. && pwd)/profile" "$tmp/copy/profile"
}

# undo FOLDER COMMIT: what the commit changed taken back in the folder's files and index, where other lines were added
# right beside too; where later work changed the same lines it fails, saying so in $scratch/undone, and changes nothing.
undo() {
  before=$(git_w -C "$1" write-tree) || return 1
  git_w -C "$1" revert --no-commit "$2" > "$scratch/undone" 2>&1 && return 0
  git_w -C "$1" revert --quit
  git_w -C "$1" read-tree --reset -u "$before" || stop "the project could not be put back"
  git_w -C "$1" diff --binary -U0 "$2^" "$2" > "$scratch/patch" &&
    git_w -C "$1" apply -R --unidiff-zero --index "$scratch/patch" >> "$scratch/undone" 2>&1
}

# run_in FOLDER COMMAND [VALUE...]: its output in $scratch/out, its status in $status; the values are its $1 on.
run_in() {
  (cd "$1" && asked=$2 && shift 2 && sh -c "$asked" "$command" "$@") > "$scratch/out" 2>&1
  status=$?
}

tmp=${TMPDIR:-/tmp}
scratch=$(mktemp -d) || stop "there is no room for its files in $tmp"
trap 'rm -rf "$scratch" "$tmp/copy"' EXIT
trap 'exit 1' INT TERM

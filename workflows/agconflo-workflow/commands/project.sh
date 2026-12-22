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

# copied: a copy of the clone as it stands, the profile beside it as in /work, at the same path each time so that
# what was built there before is used again, its folder in $copy; removed when the command ends.
copied() {
  copy=$tmp/copy/project
  rm -rf "$tmp/copy"
  mkdir -p "$tmp/copy" && cp -a "$clone" "$copy" || stop "the project could not be copied"
  anew "$copy"
  [ ! -d "$clone/../profile" ] || ln -s "$(cd "$clone/." && cd .. && pwd)/profile" "$tmp/copy/profile"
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

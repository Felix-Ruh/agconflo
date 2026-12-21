# What the fixture's stand-ins for GitHub share: nothing leaves the machine, and what each was asked is a file under
# .git/said of the run's clone. Each reads this with ".".

set -u
said=/work/project/.git/said
mkdir -p "$said"
[ -r /run/secrets/github ] || { echo "$(basename "$0" .sh): the app's key is not at /run/secrets/github" >&2; exit 2; }

# kept NAME VALUE...: the values as the next file of that name, a line of its own between them.
kept() {
  name=$1
  shift
  number=$(($(ls "$said" | grep -c "^$name-") + 1))
  printf '%s\n----\n' "$@" > "$said/$name-$number"
}
git_w() { git -C /work/project -c user.name=stub -c user.email=stub@agconflo.invalid -c commit.gpgsign=false "$@"; }

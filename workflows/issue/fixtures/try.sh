#!/bin/sh
# Run the whole workflow on one of its fixtures: the fixture's project is copied into a git
# repository of its own, and run.sh works the fixture's task on it.
#
# Usage: sh fixtures/try.sh FIXTURE OUT [run.sh options, such as --models FILE]
#
# OUT must not exist yet. It gets the repository as OUT/source and the run folder as OUT/run.
# The exit status is run.sh's.

set -u

here=$(cd "$(dirname "$0")" && pwd)
[ $# -ge 2 ] || { echo "usage: sh fixtures/try.sh FIXTURE OUT [run.sh options]" >&2; exit 2; }
name=$1 out=$2
shift 2
fixture=$here/$name
[ -d "$fixture/project" ] || { echo "try.sh: no fixture named $name in $here" >&2; exit 2; }
[ -e "$out" ] && { echo "try.sh: $out exists already" >&2; exit 2; }

mkdir -p "$out" || exit 2
cp -R "$fixture/project" "$out/source" || exit 2
git -C "$out/source" init -q || exit 2
git -C "$out/source" add -A || exit 2
git -C "$out/source" -c user.name="agconflo workflow" -c user.email="workflow@agconflo.invalid" \
  -c commit.gpgsign=false -c core.hooksPath=/dev/null commit -q -m "The fixture as given" || exit 2

exec sh "$here/../run.sh" --task "$fixture/task.md" --project "$out/source" \
  --profile "$fixture/profile.sh" --out "$out/run" "$@"

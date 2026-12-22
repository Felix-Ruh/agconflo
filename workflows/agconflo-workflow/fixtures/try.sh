#!/bin/sh
# Run the workflow whole on a fixture with the model of models.toml (DEC_FIXTURE_LAID_OUT_FOR_BOTH_RUNS): sh fixtures/try.sh
# FIXTURE OUT [run.sh options]. OUT, which must not exist, gets what lay-out.sh makes and the run as OUT/run; it exits as
# run.sh does.

set -u

here=$(cd "$(dirname "$0")" && pwd)
[ $# -ge 2 ] || { echo "usage: sh fixtures/try.sh FIXTURE OUT [run.sh options]" >&2; exit 2; }
name=$1 out=$2
shift 2
[ ! -e "$out" ] || { echo "try.sh: $out exists already" >&2; exit 2; }
AGCONFLO_TOOLS_IMAGE=${AGCONFLO_TOOLS_IMAGE:-$(cat "$here/../.local/image-$(docker info --format '{{.ID}}' 2> /dev/null)" 2> /dev/null)}
[ -n "$AGCONFLO_TOOLS_IMAGE" ] || { echo "try.sh: there is no tool image for this Docker daemon yet; run sh workflows/agconflo-workflow/prepare.sh first" >&2; exit 2; }
export AGCONFLO_TOOLS_IMAGE AGCONFLO_FIXTURE_SEARCH=true
mkdir -p "$out" && sh "$here/lay-out.sh" "$name" "$out" --web || exit 2
exec sh "$here/../run.sh" --issue 7 --project "$out/source" --profile "$out/profile" --out "$out/run" "$@"

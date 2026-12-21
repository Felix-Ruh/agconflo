#!/bin/sh
# Make the Docker daemon at hand ready to run the workflow: build its tool image and fetch the crates its tool
# steps build from (WORKFLOW_AGCONFLO). The image's id goes to .local/image-<the daemon's id>; it is tagged by what
# it is built from and built once for that (DEC_TOOL_IMAGE_TAGGED_BY_ITS_SOURCES).

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
cache=${AGCONFLO_WORKFLOW_CACHE:-$HOME/.cache/agconflo-workflow}

[ -x "$root/tools/cargo-nextest" ] || { echo "prepare.sh: tools/cargo-nextest is missing; run sh scripts/get-nextest.sh first" >&2; exit 1; }
daemon=$(docker info --format '{{.ID}}' 2>/dev/null) && [ -n "$daemon" ] || { echo "prepare.sh: Docker cannot be reached" >&2; exit 1; }

context=$(mktemp -d)
trap 'rm -rf "$context"' EXIT
cp "$here/image/Dockerfile" "$context/Dockerfile"
cp "$root/tools/cargo-nextest" "$context/cargo-nextest"
cp -R "$root/crates/workflow-edit/src" "$context/workflow-edit"
tag=agconflo-workflow-tools:$(cd "$context" && find . -type f | LC_ALL=C sort | xargs sha256sum | sha256sum | cut -c 1-16)
docker image inspect "$tag" > /dev/null 2>&1 || docker build -q --build-arg HTTP_PROXY --build-arg HTTPS_PROXY --build-arg NO_PROXY \
    --build-arg http_proxy --build-arg https_proxy --build-arg no_proxy -t "$tag" "$context" >/dev/null
mkdir -p "$here/.local"
docker image inspect "$tag" --format '{{.Id}}' > "$here/.local/image-$daemon"
echo "image: $(cat "$here/.local/image-$daemon")"

mkdir -p "$cache/cargo" "$cache/target"
(cd "$root" && CARGO_HOME="$cache/cargo" cargo fetch --locked >/dev/null)
echo "cache: $cache"

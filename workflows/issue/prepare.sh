#!/bin/sh
# Make the Docker daemon at hand ready to run the issue workflow: build its tool image and fetch the crates
# its tool steps build from (WORKFLOW_ISSUE). The image's id goes to .local/image-<the daemon's id>.
# Usage: sh workflows/issue/prepare.sh

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
cache=${AGCONFLO_ISSUE_CACHE:-$HOME/.cache/agconflo-issue}

[ -x "$root/tools/cargo-nextest" ] || { echo "prepare.sh: tools/cargo-nextest is missing; run sh scripts/get-nextest.sh first" >&2; exit 1; }
daemon=$(docker info --format '{{.ID}}' 2>/dev/null) && [ -n "$daemon" ] || { echo "prepare.sh: Docker cannot be reached" >&2; exit 1; }

context=$(mktemp -d)
trap 'rm -rf "$context"' EXIT
cp "$here/image/Dockerfile" "$context/Dockerfile"
cp "$root/tools/cargo-nextest" "$context/cargo-nextest"
cp -R "$root/crates/workflow-edit/src" "$context/workflow-edit"
docker build -q --build-arg HTTP_PROXY --build-arg HTTPS_PROXY --build-arg NO_PROXY \
    --build-arg http_proxy --build-arg https_proxy --build-arg no_proxy -t agconflo-issue-tools "$context" >/dev/null
mkdir -p "$here/.local"
docker image inspect agconflo-issue-tools --format '{{.Id}}' > "$here/.local/image-$daemon"
echo "image: $(cat "$here/.local/image-$daemon")"

mkdir -p "$cache/cargo" "$cache/target"
(cd "$root" && CARGO_HOME="$cache/cargo" cargo fetch --locked >/dev/null)
echo "cache: $cache"

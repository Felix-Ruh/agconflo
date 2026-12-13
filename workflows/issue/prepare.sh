#!/bin/sh
# Make this machine ready to run the issue workflow: build the image its tool steps run in, and
# fetch the workspace's crates into the cache those steps build from, since they have no network.
# Once per machine, and again after the pinned toolchain or Cargo.lock changes. Free to repeat.
#
# Usage: sh workflows/issue/prepare.sh
#
# Writes the image's id to workflows/issue/.local/image, which the profiles read. The cache is
# $AGCONFLO_ISSUE_CACHE, or ~/.cache/agconflo-issue.

set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
cache=${AGCONFLO_ISSUE_CACHE:-$HOME/.cache/agconflo-issue}

[ -x "$root/tools/cargo-nextest" ] || { echo "prepare.sh: tools/cargo-nextest is missing; run sh scripts/get-nextest.sh first" >&2; exit 1; }
docker version >/dev/null 2>&1 || { echo "prepare.sh: Docker cannot be reached" >&2; exit 1; }

context=$(mktemp -d)
trap 'rm -rf "$context"' EXIT
cp "$here/image/Dockerfile" "$context/Dockerfile"
cp "$root/tools/cargo-nextest" "$context/cargo-nextest"
docker build -q --build-arg HTTP_PROXY --build-arg HTTPS_PROXY --build-arg NO_PROXY \
    --build-arg http_proxy --build-arg https_proxy --build-arg no_proxy -t agconflo-issue-tools "$context" >/dev/null
mkdir -p "$here/.local"
docker image inspect agconflo-issue-tools --format '{{.Id}}' > "$here/.local/image"
echo "image: $(cat "$here/.local/image")"

mkdir -p "$cache/cargo" "$cache/target"
(cd "$root" && CARGO_HOME="$cache/cargo" cargo fetch --locked >/dev/null)
echo "cache: $cache"

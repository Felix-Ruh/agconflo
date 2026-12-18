#!/bin/sh
# Start every session here with the README's line pointing at the graph and with what its agent needs
# installed (DEC_ONE_LINE_ENTRY, DEC_EVERY_SESSION_PROVISIONED). Standard output enters the session's context.

set -u

if ! cd "${CLAUDE_PROJECT_DIR:-$(dirname "$0")/../..}"; then
    echo 'session-start: the repository was not found; read its README.md'
    exit 0
fi

# The README's line, its one copy.
hint=$(sed -n '/^\*\*Working on Agconflo/{p;q;}' README.md 2>/dev/null)
if [ -n "$hint" ]; then
    printf '%s\n' "$hint"
else
    echo 'session-start: the line pointing at the graph is missing from README.md; read README.md'
fi

ready='' failed=''
# Runs one step with its output on standard error, and adds its name ($1) to what is ready or what failed.
step() {
    name=$1
    shift
    if "$@" >&2; then
        ready="$ready, $name"
    else
        echo "session-start: $name failed" >&2
        failed="$failed, $name"
    fi
}

# Starts the Docker daemon of a session on the web, detached, and waits for it up to 30 s.
start_docker() {
    docker info >/dev/null 2>&1 && return 0
    command -v dockerd >/dev/null 2>&1 || { echo 'session-start: dockerd not found'; return 1; }
    pidfile=/var/run/docker/containerd/containerd.pid
    if [ -f "$pidfile" ] && [ "$(cat "/proc/$(cat "$pidfile")/comm" 2>/dev/null)" != containerd ]; then
        rm -f "$pidfile"
    fi
    nohup setsid dockerd >/tmp/dockerd.log 2>&1 &
    i=0
    while [ "$i" -lt 30 ]; do
        docker info >/dev/null 2>&1 && return 0
        sleep 1
        i=$((i + 1))
    done
    echo 'session-start: dockerd did not come up; see /tmp/dockerd.log'
    return 1
}

# Pulls each image the tool tests pin, read from where they pin them, that is not here yet.
pull_images() {
    images=$(grep -o '[a-z][a-z0-9._/-]*@sha256:[0-9a-f]\{64\}' crates/agconflo-runner/src/testing.rs | sort -u)
    [ -n "$images" ] || { echo 'session-start: no pinned images found in testing.rs'; return 1; }
    for image in $images; do
        docker image inspect "$image" >/dev/null 2>&1 && continue
        docker pull -q "$image" >/dev/null || return 1
    done
}

# Prepares the issue workflow unless its image and cache are there and its stamp matches what they are built from.
prepare_issue_workflow() {
    dir=workflows/issue
    cache=${AGCONFLO_ISSUE_CACHE:-$HOME/.cache/agconflo-issue}
    daemon=$(docker info --format '{{.ID}}')
    stamp=$(cat Cargo.lock rust-toolchain.toml "$dir/image/Dockerfile" tools/cargo-nextest crates/workflow-edit/src/*.rs |
        sha256sum | cut -c1-64)
    image=$(cat "$dir/.local/image-$daemon" 2>/dev/null)
    if [ "$stamp" = "$(cat "$dir/.local/prepared-$daemon" 2>/dev/null)" ] && [ -n "$image" ] && [ -d "$cache/cargo" ] &&
        docker image inspect "$image" >/dev/null 2>&1; then
        return 0
    fi
    sh "$dir/prepare.sh" && printf '%s\n' "$stamp" > "$dir/.local/prepared-$daemon"
}

step ubc sh scripts/get-ubc.sh
step cargo-nextest sh scripts/get-nextest.sh
step 'the commit hook' git config core.hooksPath .githooks
if [ "${CLAUDE_CODE_REMOTE:-}" = true ]; then
    step 'the Docker daemon' start_docker
fi
if docker info >/dev/null 2>&1; then
    step "the images the tool tests pin" pull_images
    step "the issue workflow's image and crate cache" prepare_issue_workflow
else
    failed="$failed, Docker (no daemon answers: the tool tests and the development workflows cannot run)"
fi
if [ "${CLAUDE_CODE_REMOTE:-}" = true ]; then
    step 'a first build of the workspace' cargo build -q --workspace --all-targets
fi

if [ -n "$ready" ]; then
    echo "session-start: installed, so nothing needs installing: ${ready#, }."
fi
if [ -n "$failed" ]; then
    echo "session-start: not installed: ${failed#, }. Tell the maintainer; sh .claude/hooks/session-start.sh shows why."
fi
exit 0

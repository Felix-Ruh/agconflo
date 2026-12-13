# How the wrap fixture is built and checked. Read by run.sh, which sets profile_dir to this
# file's folder; the commands run in /work, where the project is the folder `project`. Cargo
# keeps its registry and its build output in /work/cache.
IMAGE=$(cat "$profile_dir/../../.local/image-$(docker info --format '{{.ID}}' 2>/dev/null)" 2>/dev/null) \
  || { echo "profile: no tool image for this Docker daemon yet; run sh workflows/issue/prepare.sh first" >&2; exit 2; }
BUILD="cd project && cargo check -q --all-targets 2>&1"
GATE="cd project && cargo test -q 2>&1"
NOTES="notes.md"
CACHE="${AGCONFLO_ISSUE_CACHE:-$HOME/.cache/agconflo-issue}"
STEP_SECONDS=300

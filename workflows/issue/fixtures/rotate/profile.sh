# How the rotate fixture is built and checked. Read by run.sh, which sets profile_dir to this
# file's folder; the commands run in /work, where the project is the folder `project`.
IMAGE=$(cat "$profile_dir/../../.local/image-$(docker info --format '{{.ID}}' 2>/dev/null)" 2>/dev/null) \
  || { echo "profile: no tool image for this Docker daemon yet; run sh workflows/issue/prepare.sh first" >&2; exit 2; }
BUILD="cd project && sh -n rotate.sh && sh -n tests/run.sh"
GATE="cd project && sh -n rotate.sh && sh tests/run.sh"
NOTES="notes.md"
STEP_SECONDS=120

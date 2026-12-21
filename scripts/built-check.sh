#!/bin/sh
# Holds the one development workflow as check --structure prints it, or STRUCTURE, its scripts
# included, to its board's needs, questions and limits (DEC_BUILT_CHECKED_BY_THE_BOARD_TOOL,
# NOTE_BUILT_CHECK_EXPECTED, DEC_STRUCTURE_PRINTED_BY_THE_LAUNCHER): sh scripts/built-check.sh [STRUCTURE]

set -eu

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
workflow="$root/workflows/agconflo-workflow"
manifest="$workflow/manifest.toml"

needs=$(mktemp)
structure=$(mktemp)
trap 'rm -f "$needs" "$structure"' EXIT INT TERM
sh "$root/scripts/board-needs.sh" > "$needs"
if [ $# -gt 0 ]; then
    cp "$1" "$structure"
elif [ -f "$manifest" ]; then
    # The image is only looked for, never run: the one the tool tests pin.
    image=$(sed -n 's/.*\(alpine@sha256:[0-9a-f]*\).*/\1/p' "$root/crates/agconflo-runner/src/testing.rs" | head -n 1)
    cargo build --quiet --manifest-path "$root/Cargo.toml" --package agconflo-cli
    AGCONFLO_TOOLS_IMAGE=$image sh "$workflow/run.sh" --structure --profile "$workflow/fixtures/rotate/profile" \
        --agconflo "${CARGO_TARGET_DIR:-$root/target}/debug/agconflo" > "$structure"
else
    printf '{}' > "$structure"
fi
cargo run --quiet --manifest-path "$root/Cargo.toml" --package board-check -- built "$needs" "$structure" --root "$workflow"
echo "built-check: ok - nothing is built otherwise than the board's needs say"

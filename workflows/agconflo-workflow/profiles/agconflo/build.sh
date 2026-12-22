#!/bin/sh
# What each edit of Agconflo is held to at once, before it is committed (DEC_EDIT_HELD_TO_THE_CHEAP_CHECKS): laid out by
# rustfmt, no lint, and the hook's checks of comments and Markdown: sh profile/build.sh

cd project || exit 2
cargo fmt --all || exit 1
cargo clippy --quiet --workspace --all-targets -- -D warnings || exit 1
git add -A
sh scripts/comment-rules.sh --staged && sh scripts/markdown-files.sh --staged && sh scripts/comment-length.sh --staged

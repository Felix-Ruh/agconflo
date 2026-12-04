#!/bin/sh
#
# Prove that the self-tests of scripts/comment-rules.sh and
# scripts/change-records.sh work on their own scratch repositories when they are
# run for a commit made from a linked worktree. Git gives such a commit's hook
# GIT_DIR and GIT_INDEX_FILE as absolute paths into the repository being
# committed to.
#
#     sh scripts/worktree-selftest.sh
#
# Builds a throwaway repository holding this tree's two scripts and a hook that
# runs both self-tests and the staged comment check, then:
#
#   main checkout   a commit passes the hook
#   worktree        a commit lands as staged, and the repository's config is unchanged
#   partial commit  from the worktree, a refused comment is refused by the staged check
#   set by hand     both self-tests, run with GIT_DIR and GIT_INDEX_FILE naming the
#                   repository, leave its config, index and branches unchanged
#
# Exit status: 0 when every case holds; 1 when one does not, each named; 2 when
# the throwaway repository cannot be built.

set -u

# Run by the commit hook, so possibly handed the same variables it tests for.
# shellcheck disable=SC2046
unset $(git rev-parse --local-env-vars)

LC_ALL=C
export LC_ALL

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
scratch=$(mktemp -d) || exit 2
trap 'rm -rf "$scratch"' EXIT
repo=$scratch/repo
worktree=$scratch/worktree
failures=0

pass() { echo "worktree-selftest ok   : $1"; }
fails() { echo "worktree-selftest FAILS: $1"; failures=1; }

# The throwaway repository, with its own identity and settings so that the
# machine's configuration decides nothing.
git init -q -b main "$repo" || exit 2
(
    cd "$repo" &&
        git config user.email worktree-selftest@example.invalid &&
        git config user.name worktree-selftest &&
        git config commit.gpgsign false &&
        git config core.autocrlf false &&
        git config core.hooksPath .githooks
) || exit 2
mkdir -p "$repo/scripts" "$repo/.githooks" "$repo/crates/junit-to-needs/src" || exit 2
cp "$root/scripts/comment-rules.sh" "$root/scripts/change-records.sh" "$repo/scripts/" || exit 2
printf '//! A crate.\n' > "$repo/crates/junit-to-needs/src/lib.rs"
# The hook: both self-tests, then the staged comment check, as .githooks/pre-commit
# runs them. SKIP_SELFTESTS leaves the self-tests out where a case needs only the
# staged check.
cat > "$repo/.githooks/pre-commit" <<'HOOK'
#!/bin/sh
echo "hook GIT_DIR=${GIT_DIR:-}"
if [ -z "${SKIP_SELFTESTS:-}" ]; then
    sh scripts/comment-rules.sh --selftest || exit 1
    sh scripts/change-records.sh --selftest || exit 1
fi
sh scripts/comment-rules.sh --staged || exit 1
HOOK
chmod +x "$repo/.githooks/pre-commit"

# --- main checkout -----------------------------------------------------------
( cd "$repo" && git add -A && git commit -q -m base ) > "$scratch/main.out" 2>&1
code=$?
if [ "$code" -eq 0 ] && grep -q '^hook GIT_DIR=' "$scratch/main.out" &&
    ! grep -q 'selftest FAILS' "$scratch/main.out"; then
    pass "main checkout"
else
    fails "main checkout - the commit exited $code: $(cat "$scratch/main.out")"
fi
base=$(git -C "$repo" rev-parse main) || exit 2
git -C "$repo" worktree add -q -b side "$worktree" || exit 2
cp "$repo/.git/config" "$scratch/config.before"

# --- worktree ----------------------------------------------------------------
printf 'b\n' > "$worktree/b.txt"
( cd "$worktree" && git add b.txt && git commit -q -m from-worktree ) > "$scratch/worktree.out" 2>&1
code=$?
expected=$({ git -C "$repo" ls-tree -r --name-only "$base"; echo b.txt; } | sort)
landed=$(git -C "$repo" ls-tree -r --name-only side 2> /dev/null | sort)
if ! grep -qE '^hook GIT_DIR=(/|[A-Za-z]:)' "$scratch/worktree.out"; then
    fails "worktree - the hook was not given an absolute GIT_DIR, so nothing here tested the leak: $(cat "$scratch/worktree.out")"
elif [ "$code" -ne 0 ]; then
    fails "worktree - the commit exited $code: $(cat "$scratch/worktree.out")"
elif ! cmp -s "$repo/.git/config" "$scratch/config.before"; then
    fails "worktree - the repository's config changed: $(diff "$scratch/config.before" "$repo/.git/config")"
elif [ "$(git -C "$repo" rev-parse side~1 2> /dev/null)" != "$base" ] ||
    [ "$(git -C "$repo" log -1 --format=%s side)" != from-worktree ]; then
    fails "worktree - the branch is not the base plus the one commit: $(git -C "$repo" log --format='%h %s' side | head -5)"
elif [ "$landed" != "$expected" ]; then
    fails "worktree - the commit's tree is not what was staged: $landed"
else
    pass "worktree"
fi

# --- partial commit ----------------------------------------------------------
# git commit -- <path> commits through a temporary index, which is the one the
# staged check has to read.
printf '// Meets CREQ_READER_CALLS here.\n' > "$worktree/crates/junit-to-needs/src/lib.rs"
printf 'staged, not part of the commit\n' > "$worktree/c.txt"
tip=$(git -C "$repo" rev-parse side)
(
    cd "$worktree" && git add c.txt &&
        SKIP_SELFTESTS=1 git commit -q -m refused -- crates/junit-to-needs/src/lib.rs
) > "$scratch/partial.out" 2>&1
code=$?
if [ "$code" -eq 0 ]; then
    fails "partial commit - a comment naming a need was committed"
elif ! grep -q 'crates/junit-to-needs/src/lib.rs:1: need id CREQ_READER_CALLS in a comment' "$scratch/partial.out"; then
    fails "partial commit - refused, but not by the staged comment check: $(cat "$scratch/partial.out")"
elif [ "$(git -C "$repo" rev-parse side)" != "$tip" ] || ! cmp -s "$repo/.git/config" "$scratch/config.before"; then
    fails "partial commit - refused, but the branch or the config changed"
else
    pass "partial commit"
fi

# --- set by hand -------------------------------------------------------------
cp "$repo/.git/index" "$scratch/index.before"
refs_before=$(git -C "$repo" for-each-ref --format='%(refname) %(objectname)')
(
    cd "$scratch" &&
        GIT_DIR=$repo/.git GIT_INDEX_FILE=$repo/.git/index &&
        export GIT_DIR GIT_INDEX_FILE &&
        sh "$repo/scripts/comment-rules.sh" --selftest &&
        sh "$repo/scripts/change-records.sh" --selftest
) > "$scratch/byhand.out" 2>&1
code=$?
if [ "$code" -ne 0 ]; then
    fails "set by hand - a self-test exited $code: $(grep FAILS "$scratch/byhand.out")"
elif ! cmp -s "$repo/.git/config" "$scratch/config.before"; then
    fails "set by hand - the repository's config changed: $(diff "$scratch/config.before" "$repo/.git/config")"
elif ! cmp -s "$repo/.git/index" "$scratch/index.before"; then
    fails "set by hand - the repository's index changed"
elif [ "$(git -C "$repo" for-each-ref --format='%(refname) %(objectname)')" != "$refs_before" ]; then
    fails "set by hand - the repository's branches moved"
else
    pass "set by hand"
fi

exit "$failures"

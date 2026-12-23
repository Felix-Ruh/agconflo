#!/bin/sh
# Tries on a throwaway repository whether the commit hook's tests change the one being committed to.
# Usage: sh scripts/worktree-selftest.sh; 1 when a case does not hold, 2 when none can be tried.
# @Tests of the commit hook leave its repository alone,TRACE_WORKTREE_SELFTEST,trace,[],[DEC_HOOK_TESTS_WITHOUT_THE_REPOSITORY]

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
mkdir -p "$repo/scripts" "$repo/.githooks" "$repo/crates/junit-to-needs/src" \
    "$repo/gate" "$repo/.claude/hooks" "$scratch/bin" || exit 2
cp "$root"/scripts/*.sh "$repo/scripts/" && cp "$root/.githooks/pre-push" "$repo/.githooks/" || exit 2
printf '//! A crate.\n' > "$repo/crates/junit-to-needs/src/lib.rs"
# A hook running both self-tests, which says the GIT_DIR it is given.
cat > "$repo/.githooks/pre-commit" <<'HOOK'
#!/bin/sh
echo "hook GIT_DIR=${GIT_DIR:-}"
sh scripts/comment-rules.sh --selftest || exit 1
sh scripts/change-records.sh --selftest || exit 1
HOOK
chmod +x "$repo/.githooks/pre-commit"
# This tree's own hook, with stand-ins for the two scripts that need a real test run or take seconds.
cp "$root/.githooks/pre-commit" "$repo/gate/pre-commit" || exit 2
chmod +x "$repo/gate/pre-commit"
echo 'exit 0' > "$repo/scripts/import-test-runs.sh"
echo 'exit 0' > "$repo/.claude/hooks/graph-files.sh"
# A stand-in for cargo and cargo-nextest, whose tests build a repository with plain git commands as
# crates/workflow-edit/tests/cli.rs does.
cat > "$scratch/bin/cargo" <<'CARGO'
#!/bin/sh
case "$*" in
    metadata*) echo '{"packages":[{"name":"demo"}]}' ;;
    test* | "nextest run"*)
        echo "tests started by ${0##*/}"
        dir=$(mktemp -d "$STAND_IN_TESTS/XXXXXX") && cd "$dir" && echo x > x.txt &&
            git init -q && git add -A &&
            git -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -q -m base &&
            git update-ref refs/issue/base HEAD
        ;;
esac
CARGO
chmod +x "$scratch/bin/cargo"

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

# --- this tree's hook --------------------------------------------------------
git -C "$repo" config core.hooksPath gate
cp "$repo/.git/config" "$scratch/config.before"
STAND_IN_TESTS=$scratch/tests
export STAND_IN_TESTS
mkdir "$STAND_IN_TESTS" || exit 2

# --- partial commit ----------------------------------------------------------
# git commit -- <path> commits through a temporary index, which is the one the
# staged check has to read.
printf '// Meets CREQ_READER_CALLS here.\n' > "$worktree/crates/junit-to-needs/src/lib.rs"
printf 'staged, not part of the commit\n' > "$worktree/c.txt"
tip=$(git -C "$repo" rev-parse side)
(
    cd "$worktree" && git add c.txt && PATH=$scratch/bin:$PATH &&
        git commit -q -m refused -- crates/junit-to-needs/src/lib.rs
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
git -C "$worktree" checkout -q -- crates/junit-to-needs/src/lib.rs

# --- the hook's tests --------------------------------------------------------
# refs_but BRANCH: every ref of the repository but BRANCH, with what it names.
refs_but() {
    git -C "$repo" for-each-ref --format='%(refname) %(objectname)' | grep -v "^refs/heads/$1 "
}

# commits CASE DIR BRANCH RUNNER ARG...: git commit ARG... in DIR, on BRANCH, has its tests started
# by RUNNER, lands as staged with the changes of tracked files, and changes nothing else.
commits() {
    name=$1 dir=$2 branch=$3 runner=$4
    shift 4
    tip=$(git -C "$repo" rev-parse "$branch")
    others=$(refs_but "$branch")
    cp "$(git -C "$dir" rev-parse --absolute-git-dir)/index" "$scratch/index.staged"
    tree=$(
        cd "$dir" && GIT_INDEX_FILE=$scratch/index.staged && export GIT_INDEX_FILE &&
            git add -u && git write-tree
    )
    ( cd "$dir" && PATH=$scratch/bin:$PATH && git commit -q -m "$name" "$@" ) > "$scratch/gate.out" 2>&1
    code=$?
    if ! grep -qx "tests started by $runner" "$scratch/gate.out"; then
        fails "$name - no tests were started by $runner: $(cat "$scratch/gate.out")"
    elif ! cmp -s "$repo/.git/config" "$scratch/config.before"; then
        fails "$name - the repository's config changed: $(diff "$scratch/config.before" "$repo/.git/config")"
    elif [ "$(refs_but "$branch")" != "$others" ]; then
        fails "$name - another ref changed: $(refs_but "$branch")"
    elif [ "$code" -ne 0 ]; then
        fails "$name - the commit exited $code: $(cat "$scratch/gate.out")"
    elif [ "$(git -C "$repo" log -2 --format='%s %T' "$branch")" != "$name $tree
$(git -C "$repo" log -1 --format='%s %T' "$tip")" ]; then
        fails "$name - the branch is not its tip plus what was staged: $(git -C "$repo" log --stat --format='%h %s' "$tip..$branch")"
    elif ! git -C "$dir" diff --cached --quiet; then
        fails "$name - the index is not what was committed: $(git -C "$dir" diff --cached --stat)"
    else
        pass "$name"
    fi
}

printf '//! A crate, changed.\n' > "$repo/crates/junit-to-needs/src/lib.rs"
commits "tests of commit -a from the main checkout" "$repo" main cargo -a
commits "tests from a worktree" "$worktree" side cargo
mkdir "$worktree/tools" && cp "$scratch/bin/cargo" "$worktree/tools/cargo-nextest" || exit 2
printf 'c\n' > "$worktree/b.txt"
git -C "$worktree" add b.txt
commits "tests from a worktree under nextest" "$worktree" side cargo-nextest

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

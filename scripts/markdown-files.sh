#!/bin/sh
# Refuse a Markdown file other than the root README and a workflow fixture's data (RULE_NO_MARKDOWN_DOCUMENT).
#
#     sh scripts/markdown-files.sh             every tracked file
#     sh scripts/markdown-files.sh --staged    the files a commit adds, copies, renames or changes
#     sh scripts/markdown-files.sh --selftest  planted paths, each against its verdict
#
# Exit status: 0 none refused; 1 one or more refused, each named; 2 an unknown argument.

set -u

LC_ALL=C
export LC_ALL

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)

# The paths read from standard input, one to a line, that the rule refuses.
refused() {
    grep -iE '\.(md|markdown)$' | grep -vxE 'README\.md|workflows/[^/]+/fixtures/.+'
}

# Name each refused path on standard error; fail when there is one.
check() {
    found=$(refused)
    [ -z "$found" ] && return 0
    printf '%s\n' "$found" | while IFS= read -r path; do
        echo "markdown-files: $path is a Markdown file; what it says belongs in the requirements graph (RULE_NO_MARKDOWN_DOCUMENT)" >&2
    done
    return 1
}

selftest() {
    failures=0
    while read -r verdict path; do
        got=keep
        [ -n "$(printf '%s\n' "$path" | refused)" ] && got=refuse
        if [ "$got" = "$verdict" ]; then
            echo "markdown-files selftest ok   : $verdict $path"
        else
            echo "markdown-files selftest FAILS: $verdict $path, but the check would $got it"
            failures=1
        fi
    done <<'CASES'
refuse AGENTS.md
refuse CLAUDE.md
refuse CLAUDE.local.md
refuse docs/CLAUDE.md
refuse .claude/memory/MEMORY.md
refuse workflows/agconflo-workflow/README.md
refuse workflows/agconflo-workflow/TALLY.md
refuse crates/agconflo-core/README.md
refuse notes.markdown
refuse NOTES.MD
refuse readme.md
refuse workflows/fixtures/task.md
refuse docs/workflows/agconflo-workflow/fixtures/notes.md
keep README.md
keep workflows/agconflo-workflow/fixtures/rotate/notes.md
keep workflows/agconflo-workflow/fixtures/rotate/project/README.md
keep docs/index.rst
keep scripts/md.sh
keep docs/usage/markdown.rst
CASES
    return "$failures"
}

case "${1:-}" in
    '') git -C "$root" -c core.quotePath=false ls-files | check ;;
    --staged) git -c core.quotePath=false diff --cached --name-only --diff-filter=ACMR | check ;;
    --selftest) selftest ;;
    *)
        echo "markdown-files: unknown argument '$1' (only --staged and --selftest are accepted)" >&2
        exit 2
        ;;
esac

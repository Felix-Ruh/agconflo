#!/bin/sh
# Refuse a comment block over three lines where a change writes a line of it, and list every such block.
# Usage: sh scripts/comment-length.sh [--staged | --since REV | --strict | --selftest]; 1 when one is refused.
# @Comment block length gate,TRACE_COMMENT_LENGTH_GATE,trace,[],[DEC_COMMENT_BLOCKS_RATCHETED]

set -u

LC_ALL=C
export LC_ALL

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
LIMIT=3

# The comment mark of a path, or nothing for a path the limit does not cover.
style() {
    case "$1" in
        */fixtures/* | */testdata/*) ;;
        *.rs | *.cypher) echo '//' ;;
        *.lua) echo '--' ;;
        *.sh | *.toml | *.yml | *.yaml | *.gitignore | *.gitattributes | *.example | *Dockerfile | .githooks/*) echo '#' ;;
    esac
}

# "first last" of each block of more than LIMIT comment lines in file $2 written with mark $1.
long_blocks() {
    awk -v mark="$1" -v limit="$LIMIT" '
        function flush() { if (run > limit) print first, first + run - 1; run = 0 }
        {
            line = $0
            sub(/^[ \t]+/, "", line)
            if (index(line, mark) == 1 && !(NR == 1 && index(line, "#!") == 1) && index(line, mark " @") != 1) {
                if (run == 0) first = NR
                run++
            } else flush()
        }
        END { flush() }' "$2"
}

# The long blocks of file $2 (mark $1) holding a line of the "first last" ranges in $3.
written_blocks() {
    long_blocks "$1" "$2" | while read -r first last; do
        printf '%s\n' "$3" | while read -r from to; do
            [ -n "$from" ] && [ "$from" -le "$last" ] && [ "$to" -ge "$first" ] && echo "$first $last" && break
        done
    done
}

# The "first last" ranges of the new side's lines that a unified diff with no context adds.
added_ranges() {
    awk '/^@@/ {
        split($3, n, ",")
        start = substr(n[1], 2) + 0
        count = (n[2] == "") ? 1 : n[2] + 0
        if (count > 0) print start, start + count - 1
    }'
}

# Name the long blocks a change writes: the index against HEAD, or HEAD against $1.
changed() {
    found=$(
        if [ -z "${1:-}" ]; then
            git -c core.quotePath=false diff --cached --name-only --diff-filter=ACMR
        else
            git -c core.quotePath=false diff --name-only --diff-filter=ACMR "$1" HEAD
        fi | while IFS= read -r path; do
            mark=$(style "$path")
            [ -n "$mark" ] || continue
            new=$(mktemp)
            if [ -z "${1:-}" ]; then
                git show ":$path" > "$new"
                ranges=$(git diff --cached -U0 -- "$path" | added_ranges)
            else
                git show "HEAD:$path" > "$new"
                ranges=$(git diff -U0 "$1" HEAD -- "$path" | added_ranges)
            fi
            written_blocks "$mark" "$new" "$ranges" | while read -r first last; do
                echo "comment-length: $path:$first: a comment block of $((last - first + 1)) lines, over $LIMIT; say what the item is and name the need holding the rest (RULE_COMMENT_AT_MOST_THREE_LINES)"
            done
            rm -f "$new"
        done
    )
    [ -z "$found" ] && return 0
    printf '%s\n' "$found" >&2
    return 1
}

# Every long block in the tracked files; with $1 set, fail when there is one.
listing() {
    found=$(git -C "$root" -c core.quotePath=false ls-files | while IFS= read -r path; do
        mark=$(style "$path")
        [ -n "$mark" ] || continue
        long_blocks "$mark" "$root/$path" | while read -r first last; do
            echo "$path:$first: $((last - first + 1)) comment lines"
        done
    done)
    [ -n "$found" ] && printf '%s\n' "$found"
    echo "comment-length: $(printf '%s' "$found" | grep -c .) comment blocks over $LIMIT lines"
    [ -z "${1:-}" ] || [ -z "$found" ]
}

selftest() {
    scratch=$(mktemp -d) || exit 2
    failures=0
    expect() {
        if [ "$2" = "$3" ]; then
            echo "comment-length selftest ok   : $1"
        else
            echo "comment-length selftest FAILS: $1 gave '$2' where '$3' was due"
            failures=1
        fi
    }
    plant() { printf '%b' "$2" > "$scratch/$1"; }
    blocks_of() { long_blocks "$(style "$1")" "$scratch/$1" | tr '\n' ';'; }
    plant three.rs '/// one\n/// two\n/// three\npub fn f() {}\n'
    expect "three doc lines in Rust" "$(blocks_of three.rs)" ""
    plant four.rs '/// one\n/// two\n/// three\n/// four\npub fn f() {}\n'
    expect "four doc lines in Rust" "$(blocks_of four.rs)" "1 4;"
    plant marker.rs '/// one\n/// two\n/// three\n// @T,TRACE_T,trace,[],[]\nfn f() {}\n'
    expect "a marker after three doc lines" "$(blocks_of marker.rs)" ""
    plant shebang.sh '#!/bin/sh\n# one\n# two\n# three\necho\n'
    expect "a shebang above three comment lines" "$(blocks_of shebang.sh)" ""
    plant four.sh '#!/bin/sh\n# one\n# two\n# three\n# four\necho\n'
    expect "four comment lines in a script" "$(blocks_of four.sh)" "2 5;"
    plant four.toml '# one\n# two\n# three\n# four\na = 1\n'
    expect "four comment lines in TOML" "$(blocks_of four.toml)" "1 4;"
    plant four.yml 'jobs:\n  # one\n  # two\n  # three\n  # four\n  a: 1\n'
    expect "four indented comment lines in YAML" "$(blocks_of four.yml)" "2 5;"
    plant four.cypher '// one\n// two\n// three\n// four\nMATCH (n) RETURN n\n'
    expect "four comment lines in Cypher" "$(blocks_of four.cypher)" "1 4;"
    plant four.lua '-- one\n-- two\n-- three\n-- four\nreturn 1\n'
    expect "four comment lines in Lua" "$(blocks_of four.lua)" "1 4;"
    plant trailing.toml 'a = 1 # one\nb = 2 # two\nc = 3 # three\nd = 4 # four\ne = 5 # five\n'
    expect "comments after code on five lines" "$(blocks_of trailing.toml)" ""
    plant strings.rs 'let a = "// one";\nlet b = "// two";\nlet c = "// three";\nlet d = "// four";\n'
    expect "four strings holding a comment mark" "$(blocks_of strings.rs)" ""
    plant split.sh '# one\n# two\n\n# three\n# four\n'
    expect "two blocks of two split by a blank line" "$(blocks_of split.sh)" ""
    expect "a text file is not covered" "$(style notes.txt)" ""
    expect "a document of needs is not covered" "$(style docs/process/plan.rst)" ""
    expect "the metamodel's configuration is covered" "$(style docs/ubproject.toml)" "#"
    expect "a metamodel fixture is not covered" "$(style docs-selftest/fixtures/ok_usage.rst)" ""
    expect "a fixture is not covered" "$(style workflows/agconflo-workflow/fixtures/wrap/project/x.sh)" ""
    expect "the commit hook is covered" "$(style .githooks/pre-commit)" "#"
    ranges=$(printf '@@ -2,0 +3,2 @@\n@@ -9 +11 @@\n@@ -20,3 +22,0 @@\n' | added_ranges | tr '\n' ';')
    expect "the lines a diff adds" "$ranges" "3 4;11 11;"
    written() { written_blocks '//' "$scratch/four.rs" "$1" | tr '\n' ';'; }
    expect "a line added after a long block" "$(written '5 5')" ""
    expect "a line added inside a long block" "$(written '2 2')" "1 4;"
    expect "lines added across a long block's end" "$(written '4 6')" "1 4;"
    expect "nothing added" "$(written '')" ""
    rm -rf "$scratch"
    return "$failures"
}

case "${1:-}" in
    '') listing ;;
    --strict) listing strict ;;
    --staged) changed ;;
    --since)
        [ -n "${2:-}" ] || { echo "comment-length: --since takes a revision" >&2; exit 2; }
        changed "$2"
        ;;
    --selftest) selftest ;;
    *)
        echo "comment-length: unknown argument '$1'" >&2
        exit 2
        ;;
esac

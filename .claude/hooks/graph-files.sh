#!/bin/sh
# Refuse a shell search or read, or a Grep, of the requirements graph's documents (DEC_GRAPH_FILES_GUARDED_BY_A_HOOK).
# A PreToolUse hook: the call as JSON on standard input, exit 2 refusing it; --selftest runs planted calls.

set -u

LC_ALL=C
export LC_ALL

# Whether word $1 names a program that searches or reads files.
is_tool() {
    case $1 in grep | egrep | fgrep | rg | ag | ack | sed | awk | gawk | cat | head | tail | less | more | nl | perl | python | python3 | strings) return 0 ;; esac
    return 1
}

# The repository this hook belongs to, and its graph's documents.
root=$(cd "$(dirname "$0")/../.." && pwd)

# Path $2 made absolute from directory $1 and normalised: / for \, /c/ for C:/, $HOME for ~, no . or ..
resolve() {
    printf '%s\n%s\n' "$1" "$2" | awk -v home="${HOME:-}" '
        function fix(p) {
            gsub(/\037/, " ", p); gsub(/\036/, "\t", p); gsub(/\035/, ";", p); gsub(/\034/, "|", p)
            gsub(/\033/, "\\&", p); gsub(/\032/, "(", p); gsub(/\031/, ")", p)
            gsub(/\\/, "/", p)
            if (p ~ /^[A-Za-z]:(\/|$)/) p = "/" tolower(substr(p, 1, 1)) substr(p, 3)
            if (p == "~" || p ~ /^~\//) p = home substr(p, 2)
            return p
        }
        NR == 1 { dir = fix($0) }
        NR == 2 { path = fix($0) }
        END {
            if (path !~ /^\//) path = dir "/" path
            n = split(path, part, "/")
            k = 0
            for (i = 1; i <= n; i++) {
                if (part[i] == "" || part[i] == ".") continue
                if (part[i] == "..") { if (k > 0) k--; continue }
                kept[++k] = part[i]
            }
            out = ""
            for (i = 1; i <= k; i++) out = out "/" kept[i]
            print (out == "" ? "/" : out)
        }'
}

docs=$(resolve / "$root/docs")

# Whether folder $1 is a checkout of this repository: its graph and this hook are there.
is_checkout() {
    [ -f "$1/docs/ubproject.toml" ] && [ -f "$1/.claude/hooks/graph-files.sh" ]
}

# Whether absolute path $1 is a graph's documents folder or inside it, in this checkout or another one.
in_docs() {
    case "$1/" in "$docs"/*) return 0 ;; esac
    case "$1/" in */docs/*) ;; *) return 1 ;; esac
    candidate=$1/
    is_checkout "${candidate%%/docs/*}" || is_checkout "${candidate%/docs/*}"
}

# The command on standard input as one part a line, ( and ) on lines of their own: text in single quotes
# dropped, text in double quotes one word but for a $( ) in it. In such a word and in the root's path,
# blanks and ; | & ( ) are written as \037 to \031, which resolve() turns back.
parts() {
    GRAPH_FILES_ROOT=$root awk '
        function literal(s, from, to,   out, i) {
            out = ""
            while ((i = index(s, from)) > 0) { out = out substr(s, 1, i - 1) to; s = substr(s, i + length(from)) }
            return out s
        }
        function protect(s) {
            gsub(/ /, "\037", s); gsub(/\t/, "\036", s); gsub(/;/, "\035", s); gsub(/\|/, "\034", s)
            gsub(/&/, "\033", s); gsub(/\(/, "\032", s); gsub(/\)/, "\031", s)
            return s
        }
        BEGIN { from = ENVIRON["GRAPH_FILES_ROOT"]; to = protect(from) }
        { text = text (NR > 1 ? "\n" : "") $0 }
        END {
            gsub(/\047[^\047]*\047/, " ", text)
            if (from != to) text = literal(text, from, to)
            out = ""; quoted = 0; depth = 0; n = length(text)
            for (i = 1; i <= n; i++) {
                c = substr(text, i, 1)
                if (c == "\\") { out = out (quoted && depth == 0 ? protect(substr(text, i, 2)) : substr(text, i, 2)); i++; continue }
                if (quoted && depth == 0) {
                    if (c == "\"") { quoted = 0; continue }
                    if (c == "$" && substr(text, i + 1, 1) == "(") { depth = 1; out = out "\n(\n"; i++; continue }
                    out = out protect(c == "\n" ? " " : c)
                    continue
                }
                if (c == "\"") { if (depth == 0) quoted = 1; continue }
                if (depth > 0 && c == "(") depth++
                if (depth > 0 && c == ")" && --depth == 0) { out = out "\n)\n"; continue }
                if (c == "(" || c == ")") out = out "\n" c "\n"
                else if (c == ";" || c == "|" || c == "&" || c == "\n") out = out "\n"
                else out = out c
            }
            print out
        }'
}

# Whether the shell command on standard input, run in directory $1, reads or searches a document of the graph.
looks_in_docs() {
    dir=$1 outer= nl='
'
    parts | while IFS= read -r part; do
        case $part in
            '(') outer=$dir$nl$outer; continue ;;
            ')') [ -n "$outer" ] && dir=${outer%%"$nl"*} && outer=${outer#*"$nl"}; continue ;;
        esac
        set -f
        # shellcheck disable=SC2086
        set -- $part
        set +f
        [ $# -gt 0 ] || continue
        if [ "$1" = cd ]; then
            dir=$(resolve "$dir" "${2:-~}")
            continue
        fi
        tool=
        for word; do is_tool "$word" && tool=yes && break; done
        [ -n "$tool" ] || continue
        for word; do
            word=${word##*=}
            case $word in '' | -*) continue ;; esac
            is_tool "$word" && continue
            case "/$word/" in
                */docs/*) ;;
                *) in_docs "$dir" || continue ;;
            esac
            case $word in
                '$'*) echo yes; break 2 ;;
            esac
            in_docs "$(resolve "$dir" "$word")" && echo yes && break 2
        done
    done
}

# Whether the Grep call on standard input, made in directory $1, searches the graph's documents.
greps_docs() {
    call=$(cat)
    path=$(printf '%s' "$call" | jq -r '.tool_input.path // ""')
    glob=$(printf '%s' "$call" | jq -r '.tool_input.glob // ""')
    type=$(printf '%s' "$call" | jq -r '.tool_input.type // ""')
    where=$(resolve "$1" "${path:-.}")
    if in_docs "$where"; then
        echo yes
        return
    fi
    above=
    case "$docs/" in "${where%/}"/*) above=yes ;; esac
    is_checkout "$where" && above=yes
    if [ -n "$above" ]; then
        if [ "$type" = rst ]; then echo yes; fi
        case "$glob" in *.rst*) echo yes ;; esac
    fi
}

# The verdict on one call: "refuse" or "allow".
verdict() {
    input=$(cat)
    cwd=$(printf '%s' "$input" | jq -r '.cwd // ""')
    cwd=${cwd:-$(pwd)}
    case $(printf '%s' "$input" | jq -r '.tool_name // ""') in
        Bash) found=$(printf '%s' "$input" | jq -r '.tool_input.command // ""' | looks_in_docs "$cwd") ;;
        Grep) found=$(printf '%s' "$input" | greps_docs "$cwd") ;;
        *) found= ;;
    esac
    if [ -n "$found" ]; then echo refuse; else echo allow; fi
}

# Text $1 with every $2 in it replaced by $3.
fill() {
    rest=$1 out=
    while :; do
        case $rest in
            *"$2"*) out=$out${rest%%"$2"*}$3 rest=${rest#*"$2"} ;;
            *) printf '%s' "$out$rest" && return ;;
        esac
    done
}

# Runs each planted call from the repository's root; ROOT stands for that root, OTHER for another checkout.
selftest() {
    cd "$root" || return 1
    other=$(mktemp -d) || return 1
    trap 'rm -rf "$other"' EXIT
    mkdir -p "$other/docs" "$other/.claude/hooks" "$other/notes/docs"
    : > "$other/docs/ubproject.toml"
    : > "$other/.claude/hooks/graph-files.sh"
    failures=0
    while IFS='	' read -r expected line; do
        call=$(fill "$(fill "$line" ROOT "$root")" OTHER "$other")
        got=$(printf '%s' "$call" | verdict)
        if [ "$got" = "$expected" ]; then
            echo "graph-files selftest ok   : $expected $call"
        else
            echo "graph-files selftest FAILS: $expected $call, and the hook would $got it"
            failures=1
        fi
    done <<'CASES'
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -rn setuid docs"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -n x docs/process/plan.rst | head -3"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cd ROOT && sed -n 1,40p docs/decisions/toolchain.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cat \"ROOT/docs/evidence/knowledge.rst\""}}
refuse	{"tool_name":"Bash","tool_input":{"command":"echo \"$(cat docs/index.rst)\""}}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -rn \"issue 2\\|issue #2\\|issues/2\" --include=\"*.rst\" docs/ README.md workflows/ 2>/dev/null | head -20"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -n \"a;b\" docs/index.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cat \"docs/my notes.rst\""}}
refuse	{"tool_name":"Bash","tool_input":{"command":"echo \\\" ; cat docs/index.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cat OTHER/docs/process/plan.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cd OTHER && grep -rn x docs"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"x","path":"OTHER/docs"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"x","glob":"**/*.rst","path":"OTHER"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"awk '/id/' ./docs/usage/grants.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"git grep -n RULE_ docs"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"rg 'statement' docs/"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"ls; tail -5 docs/index.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cd docs && cat index.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cd crates && grep -n x ../docs/index.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cat ROOT/crates/../docs/./index.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -n --file=docs/process/plan.rst x crates"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cat \"$CLAUDE_PROJECT_DIR\"/docs/index.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cat index.rst"},"cwd":"ROOT/docs"}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -n x ../docs/index.rst"},"cwd":"ROOT/crates"}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"setuid","path":"docs"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"setuid","path":"ROOT/docs/process"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"setuid","glob":"**/*.rst"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"setuid","type":"rst"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"setuid"},"cwd":"ROOT/docs"}
allow	{"tool_name":"Bash","tool_input":{"command":"tools/ubc query cypher --project docs --strict 'MATCH (n) RETURN n.id' | head -5"}}
allow	{"tool_name":"Bash","tool_input":{"command":"( cd docs && ../tools/ubc check --deny warning 2>&1 | tail -1 )"}}
allow	{"tool_name":"Bash","tool_input":{"command":"git diff -- docs | grep '^+'"}}
allow	{"tool_name":"Bash","tool_input":{"command":"git add docs/process/plan.rst && git status --porcelain"}}
allow	{"tool_name":"Bash","tool_input":{"command":"wc -l docs/process/plan.rst"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -n x docs-selftest/fixtures/ok_usage.rst"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -rn host.complete crates"}}
allow	{"tool_name":"Bash","tool_input":{"command":"for c in 'a | tail -3' 'b -- docs'; do echo \"$c\"; done"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -rli x dsh/docs/*.md"}}
allow	{"tool_name":"Bash","tool_input":{"command":"cd /opt/tool && grep -rn y docs"}}
allow	{"tool_name":"Bash","tool_input":{"command":"cat /opt/tool/docs/a.md"}}
allow	{"tool_name":"Bash","tool_input":{"command":"(cd docs && ls); grep -n x README.md"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -n \"x;cat docs/index.rst\" crates"}}
allow	{"tool_name":"Bash","tool_input":{"command":"cat OTHER/notes/docs/a.md"}}
allow	{"tool_name":"Grep","tool_input":{"pattern":"fn main","path":"crates"}}
allow	{"tool_name":"Grep","tool_input":{"pattern":"y","path":"/opt/tool/docs"}}
allow	{"tool_name":"Grep","tool_input":{"pattern":"y","glob":"**/*.rst","path":"/opt/tool"}}
allow	{"tool_name":"Read","tool_input":{"file_path":"ROOT/docs/process/plan.rst"}}
CASES
    return "$failures"
}

if ! command -v jq > /dev/null 2>&1; then
    echo "graph-files: jq is not installed, so the check on the graph's documents did not run" >&2
    [ "${1:-}" = --selftest ] && exit 0
    exit 1
fi

if [ "${1:-}" = --selftest ]; then
    selftest
    exit
fi

if [ "$(verdict)" = refuse ]; then
    echo "graph-files: the requirements graph's documents are read only to edit them (RULE_GRAPH_FILES_READ_ONLY_TO_EDIT). Ask the graph instead: tools/ubc query cypher --project docs --strict 'MATCH (n) WHERE n.content CONTAINS \"<text>\" RETURN n.id, n.docname'; read the part you edit with the Read tool." >&2
    exit 2
fi
exit 0

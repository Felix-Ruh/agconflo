#!/bin/sh
# Refuse a shell search or read, or a Grep, of the requirements graph's documents (DEC_GRAPH_FILES_GUARDED_BY_A_HOOK).
# A PreToolUse hook: the call as JSON on standard input, exit 2 refusing it; --selftest runs planted calls.

set -u

LC_ALL=C
export LC_ALL

DOCS='(^|[[:space:]"'"'"'=])([^[:space:]"'"'"']*/)?docs(/[^[:space:]"'"'"']*)?([[:space:]"'"'"';)]|$)'
TOOLS='(^|[[:space:]])(grep|egrep|fgrep|rg|ag|ack|sed|awk|gawk|cat|head|tail|less|more|nl|perl|python|python3|strings)([[:space:]]|$)'

# Whether the shell command on standard input reads or searches a document of the graph.
looks_in_docs() {
    sed "s/'[^']*'/ /g" | tr ';|&()\n' '\n\n\n\n\n\n' | while IFS= read -r part; do
        printf '%s\n' "$part" | grep -Eq "$TOOLS" && printf '%s\n' "$part" | grep -Eq "$DOCS" && echo yes && break
    done
}

# Whether the Grep call on standard input searches the graph's documents.
greps_docs() {
    call=$(cat)
    path=$(printf '%s' "$call" | jq -r '.tool_input.path // ""')
    glob=$(printf '%s' "$call" | jq -r '.tool_input.glob // ""')
    type=$(printf '%s' "$call" | jq -r '.tool_input.type // ""')
    if printf ' %s ' "$path" | grep -Eq "$DOCS" || [ "$type" = rst ]; then
        echo yes
    else
        case "$glob" in *.rst*) echo yes ;; esac
    fi
}

# The verdict on one call: "refuse" or "allow".
verdict() {
    input=$(cat)
    case $(printf '%s' "$input" | jq -r '.tool_name // ""') in
        Bash) found=$(printf '%s' "$input" | jq -r '.tool_input.command // ""' | looks_in_docs) ;;
        Grep) found=$(printf '%s' "$input" | greps_docs) ;;
        *) found= ;;
    esac
    if [ -n "$found" ]; then echo refuse; else echo allow; fi
}

selftest() {
    failures=0
    while IFS='	' read -r expected call; do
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
refuse	{"tool_name":"Bash","tool_input":{"command":"cd /repo && sed -n 1,40p docs/decisions/toolchain.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cat /data/x/agconflo/docs/evidence/knowledge.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"awk '/id/' ./docs/usage/grants.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"git grep -n RULE_ docs"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"rg 'statement' docs/"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"ls; tail -5 docs/index.rst"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"setuid","path":"docs"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"setuid","path":"/data/x/agconflo/docs/process"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"setuid","glob":"**/*.rst"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"setuid","type":"rst"}}
allow	{"tool_name":"Bash","tool_input":{"command":"tools/ubc query cypher --project docs --strict 'MATCH (n) RETURN n.id' | head -5"}}
allow	{"tool_name":"Bash","tool_input":{"command":"( cd docs && ../tools/ubc check --deny warning 2>&1 | tail -1 )"}}
allow	{"tool_name":"Bash","tool_input":{"command":"git diff -- docs | grep '^+'"}}
allow	{"tool_name":"Bash","tool_input":{"command":"git add docs/process/plan.rst && git status --porcelain"}}
allow	{"tool_name":"Bash","tool_input":{"command":"wc -l docs/process/plan.rst"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -n x docs-selftest/fixtures/ok_usage.rst"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -rn host.complete crates"}}
allow	{"tool_name":"Bash","tool_input":{"command":"for c in 'a | tail -3' 'b -- docs'; do echo \"$c\"; done"}}
allow	{"tool_name":"Grep","tool_input":{"pattern":"fn main","path":"crates"}}
allow	{"tool_name":"Read","tool_input":{"file_path":"/data/x/agconflo/docs/process/plan.rst"}}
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

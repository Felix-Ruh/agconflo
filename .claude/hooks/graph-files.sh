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

# How program $1 takes its words (DEC_GRAPH_FILES_HOOK_SKIPS_PATTERNS): pattern, then paths; script,
# then paths; code by -c or -e, then paths; or paths alone.
kind_of() {
    case $1 in
        grep | egrep | fgrep | rg | ag | ack) echo pattern ;;
        sed | awk | gawk) echo script ;;
        perl | python | python3) echo code ;;
        *) echo files ;;
    esac
}

# The mark parts() puts where single-quoted text begins, and word $1 without it.
q=$(printf '\030')
plain() {
    p_word=$1
    while :; do
        case $p_word in
            *"$q"*) p_word=${p_word%%"$q"*}${p_word#*"$q"} ;;
            *) printf '%s' "$p_word" && return ;;
        esac
    done
}

# The repository this hook belongs to, and its graph's documents.
root=$(cd "$(dirname "$0")/../.." && pwd)

# Path $2 made absolute from directory $1 and normalised: / for \, /c/ for C:/, $HOME for ~, no . or ..
resolve() {
    printf '%s\n%s\n' "$1" "$2" | awk -v home="${HOME:-}" '
        function fix(p) {
            gsub(/\030/, "", p)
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
# one word marked by \030, text in double quotes one word but for a $( ) in it. In such a word and in
# the root's path, blanks and ; | & ( ) are written as \037 to \031, which resolve() turns back.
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
            if (from != to) text = literal(text, from, to)
            out = ""; quoted = 0; depth = 0; n = length(text)
            for (i = 1; i <= n; i++) {
                c = substr(text, i, 1)
                if (c == "\\") { out = out (quoted && depth == 0 ? protect(substr(text, i, 2)) : substr(text, i, 2)); i++; continue }
                if (c == "\047" && !(quoted && depth == 0)) {
                    j = index(substr(text, i + 1), "\047")
                    if (j == 0) j = n - i + 1
                    single = substr(text, i + 1, j - 1)
                    gsub(/\n/, " ", single)
                    out = out "\030" protect(single)
                    i += j
                    continue
                }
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

# Whether file name $1 may name a document of the graph or a folder of them: one ending in .rst, one
# with no ending, or a glob whose ending is not another kind of file's (DEC_GRAPH_FILES_HOOK_GUARDS_RST_ONLY).
graph_name() {
    case $1 in *.rst | '') return 0 ;; esac
    case $1 in *.*) ;; *) return 0 ;; esac
    case ${1##*.} in *[*?[]*) return 0 ;; esac
    return 1
}

# Whether absolute path $1 is a document of the graph or a folder holding them: under docs/, a folder, an
# .rst file, or a name that may be one; the metamodel's own files are not.
guarded() {
    in_docs "$1" || return 1
    [ -d "$1" ] && return 0
    if [ -e "$1" ]; then
        case $1 in *.rst) return 0 ;; esac
        return 1
    fi
    graph_name "${1##*/}"
}

# guard_word DIR WORD: whether WORD, a path taken from directory DIR, leads into the graph's documents.
guard_word() {
    g_plain=$(plain "$2")
    case "/$g_plain/" in
        */docs/*) ;;
        *) in_docs "$1" || return 1 ;;
    esac
    case $g_plain in '$'*) graph_name "${g_plain##*/}"; return ;; esac
    guarded "$(resolve "$1" "$2")"
}

# Whether absolute folder $1 holds the graph's documents, of this checkout or of the one it is.
above() {
    case "$docs/" in "${1%/}"/*) return 0 ;; esac
    is_checkout "$1"
}

# leaves_out HOW VALUE: whether VALUE, given as an excluded folder (dir), a glob (glob) or a git
# pathspec (spec), leaves the graph's documents out of a search.
leaves_out() {
    case $1:$2 in
        dir:docs | dir:docs/ | dir:./docs | dir:./docs/) return 0 ;;
        glob:!docs | glob:!docs/ | glob:!docs/\*\* | glob:!/docs | glob:!/docs/ | glob:!/docs/\*\*) return 0 ;;
        spec::!docs | spec::!docs/ | spec::^docs | spec::^docs/ | spec::\(exclude\)docs | spec::\(exclude\)docs/) return 0 ;;
    esac
    return 1
}

# judge_find DIR WORD...: whether a find run in DIR hands what it finds to a reading tool by -exec,
# -execdir, -ok or -okdir from a folder holding the graph's documents, which it does not prune.
judge_find() {
    f_dir=$1 f_starts= f_exec= f_tool= f_prune= f_docs=
    shift 2
    for w; do
        w_plain=$(plain "$w")
        if [ -z "$f_exec" ] && [ -z "$f_tool" ]; then
            case $w_plain in
                -* | '(' | '!' | '\(' | '\!') f_exec=no ;;
                *) f_starts=$f_starts$nl$(resolve "$f_dir" "$w"); continue ;;
            esac
        fi
        case $w_plain in
            -exec | -execdir | -ok | -okdir) f_exec=yes; continue ;;
            -prune) f_prune=yes ;;
            *docs*) f_docs=yes ;;
        esac
        [ "$f_exec" = yes ] && is_tool "$w_plain" && f_tool=yes
    done
    [ -n "$f_tool" ] || return 1
    [ -n "$f_prune" ] && [ -n "$f_docs" ] && return 1
    [ -n "$f_starts" ] || f_starts=$nl$f_dir
    printf '%s\n' "$f_starts" | while IFS= read -r f_start; do
        [ -n "$f_start" ] || continue
        if above "$f_start" || guarded "$f_start"; then echo yes; break; fi
    done | grep -q yes
}

# judge DIR WORD...: whether the reading tool among the words of one part of a command, run in DIR,
# reads the graph's documents, its pattern, script, code and options' values taken for no path; a
# recursive search counts by the folders it searches (DEC_GRAPH_FILES_HOOK_REFUSES_SEARCHES_FROM_ABOVE).
judge() {
    j_dir=$1
    shift
    [ "${1:-}" = find ] && { judge_find "$j_dir" "$@"; return; }
    j_xargs=
    for w; do
        [ "$w" = xargs ] && j_xargs=yes && continue
        [ -n "$j_xargs" ] && is_tool "$w" && return 0
    done
    j_prev=
    while [ $# -gt 0 ] && ! is_tool "$1"; do j_prev=$1; shift; done
    [ $# -gt 0 ] || return 1
    j_kind=$(kind_of "$1") j_recursive= j_git=
    case $1 in rg | ag | ack) j_recursive=yes ;; esac
    [ "$1" = grep ] && [ "$j_prev" = git ] && j_recursive=yes j_git=yes
    shift
    j_have= j_next= j_out= j_folders= j_dashes=
    for w; do
        w_plain=$(plain "$w")
        case $j_next in
            path) j_next=; guard_word "$j_dir" "$w" && return 0; continue ;;
            skip) j_next=; continue ;;
            dir | glob) leaves_out "$j_next" "$w_plain" && j_out=yes; j_next=; continue ;;
        esac
        case $j_kind:$w_plain in
            pattern:--exclude-dir=* | pattern:--ignore-dir=*) leaves_out dir "${w_plain#*=}" && j_out=yes; continue ;;
            pattern:--glob=* | pattern:--iglob=*) leaves_out glob "${w_plain#*=}" && j_out=yes; continue ;;
            pattern:--exclude-dir | pattern:--ignore-dir | pattern:--ignore) j_next=dir; continue ;;
            pattern:-g | pattern:--glob | pattern:--iglob) j_next=glob; continue ;;
            pattern:--recursive | pattern:--dereference-recursive | pattern:--directories=recurse) j_recursive=yes; continue ;;
            pattern:--) j_dashes=yes; continue ;;
            pattern:-[rR]* | pattern:-[!-]*[rR]*) j_recursive=yes ;;
        esac
        case $j_kind:$w_plain in
            files:-*) continue ;;
            *:--file=* | *:--exclude-from=* | *:--ignore-file=*)
                case $w_plain in --file=*) j_have=yes ;; esac
                guard_word "$j_dir" "${w#*=}" && return 0
                continue ;;
            *:-f | *:--file | pattern:-[!-]*f | script:-[!-]*f) j_have=yes; j_next=path; continue ;;
            pattern:-f?* | script:-f?*) j_have=yes; guard_word "$j_dir" "${w#*-f}" && return 0; continue ;;
            pattern:-e | pattern:--regexp | script:-e | script:--expression | script:--source | code:-e | code:-c | \
                pattern:-[!-]*e | script:-[!-]*e | code:-[!-]*e | code:-[!-]*c)
                j_have=yes; j_next=skip; continue ;;
            pattern:-e?* | script:-e?*) j_have=yes; continue ;;
            pattern:--regexp=* | script:--expression=*) j_have=yes; continue ;;
            pattern:-m | pattern:-A | pattern:-B | pattern:-C | pattern:-t | pattern:-T | pattern:-j | pattern:-M | \
                pattern:-d | pattern:-D | pattern:--include | pattern:--exclude | \
                pattern:--max-count | pattern:--type | pattern:--type-not | pattern:--max-depth | pattern:--context | \
                pattern:--after-context | pattern:--before-context | pattern:--color | pattern:--sort | \
                pattern:--threads | script:-v | script:-F)
                j_next=skip; continue ;;
            *:-*) continue ;;
        esac
        if [ -z "$j_have" ] && { [ "$j_kind" = pattern ] || [ "$j_kind" = script ]; }; then
            j_have=yes
            continue
        fi
        if [ -n "$j_git" ]; then
            leaves_out spec "$w_plain" && { j_out=yes; continue; }
            [ -n "$j_dashes" ] || [ -e "$(resolve "$j_dir" "$w")" ] || continue
        fi
        guard_word "$j_dir" "$w" && return 0
        j_folders=$j_folders$nl$(resolve "$j_dir" "$w")
    done
    { [ -n "$j_recursive" ] && [ -z "$j_out" ]; } || return 1
    [ -n "$j_folders" ] || j_folders=$nl$j_dir
    printf '%s\n' "$j_folders" | while IFS= read -r j_folder; do
        [ -n "$j_folder" ] || continue
        if above "$j_folder" || guarded "$j_folder"; then echo yes; break; fi
    done | grep -q yes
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
        judge "$dir" "$@" && echo yes && break
    done
}

# Whether the Grep call on standard input, made in directory $1, searches the graph's documents: one of
# them, or a folder holding or inside them unless its type or glob keeps it to other files or leaves them out.
greps_docs() {
    call=$(cat)
    path=$(printf '%s' "$call" | jq -r '.tool_input.path // ""')
    glob=$(printf '%s' "$call" | jq -r '.tool_input.glob // ""')
    type=$(printf '%s' "$call" | jq -r '.tool_input.type // ""')
    where=$(resolve "$1" "${path:-.}")
    if in_docs "$where" && ! [ -d "$where" ]; then
        guarded "$where" && echo yes
        return
    fi
    if above "$where" || in_docs "$where"; then
        case $type:$glob in rst:* | *:*rst*) echo yes; return ;; esac
        [ -n "$type" ] && return
        ! in_docs "$where" && leaves_out glob "$glob" && return
        case $glob in '' | '*' | '**' | '**/*' | '*.*' | '**/*.*' | '!'*) echo yes ;; esac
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
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -e x docs/process/plan.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -f docs/process/plan.rst x crates"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cat 'docs/index.rst'"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"sed -e 's/docs/x/' docs/index.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -m 3 -n x docs/index.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"awk -v n=1 '{print}' docs/index.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"python3 -c 'import sys' docs/index.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -ex docs/index.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -ne x docs/index.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -fdocs/process/plan.rst x crates"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"perl -ne 'print' docs/index.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -rn \"MODEL_LOG\" -I ."}}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -rn MODEL_LOG"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -R --include=\"*.rst\" x ."}}
refuse	{"tool_name":"Bash","tool_input":{"command":"rg MODEL_LOG"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"rg MODEL_LOG ."}}
refuse	{"tool_name":"Bash","tool_input":{"command":"ag MODEL_LOG"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"ack x ROOT"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"git grep -n MODEL_LOG"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"git grep x HEAD"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -rn x .."},"cwd":"ROOT/crates"}
refuse	{"tool_name":"Bash","tool_input":{"command":"cd ROOT/.. && grep -rn x ."}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cd OTHER && rg x"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cd docs && grep -r x"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cd docs/process && grep -r x"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -rn x . --exclude-dir=docsx"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"rg x -g '!docs/a'"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"git diff --name-only | xargs grep -ln MODEL_LOG"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"git ls-files crates | xargs -n 1 cat"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"find . -name '*.rst' -exec grep -l x {} +"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"find docs -exec cat {} \\;"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"x"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"x","glob":"*"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"x","path":"ROOT/.."}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cat docs/*"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cat docs/process"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"grep -n x docs/process/*.rst"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cat docs/*.rs?"}}
refuse	{"tool_name":"Bash","tool_input":{"command":"cat \"$CLAUDE_PROJECT_DIR\"/docs/process"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"x","path":"docs","glob":"*"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"x","path":"docs","glob":"!docs/**"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"x","path":"docs/index.rst"}}
refuse	{"tool_name":"Grep","tool_input":{"pattern":"x","glob":"!target/**"}}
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
allow	{"tool_name":"Bash","tool_input":{"command":"grep -rn \"docs\" .claude/settings.json"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -n 'docs/index.rst' README.md"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -e docs -n README.md"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -e x -e docs/a README.md"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -m 3 docs README.md"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -rn --regexp=docs/a README.md crates"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -rn MODEL_LOG --exclude-dir=docs crates"}}
allow	{"tool_name":"Bash","tool_input":{"command":"sed -n 's/docs/x/p' README.md"}}
allow	{"tool_name":"Bash","tool_input":{"command":"awk -F docs '{print $1}' README.md"}}
allow	{"tool_name":"Bash","tool_input":{"command":"python3 -c 'print(\"docs/index.rst\")'"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -rn x --exclude-dir=docs ."}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -rn x . --exclude-dir docs"}}
allow	{"tool_name":"Bash","tool_input":{"command":"rg x -g '!docs'"}}
allow	{"tool_name":"Bash","tool_input":{"command":"rg x --glob='!docs/**' ."}}
allow	{"tool_name":"Bash","tool_input":{"command":"ag x --ignore-dir docs"}}
allow	{"tool_name":"Bash","tool_input":{"command":"git grep x -- ':!docs'"}}
allow	{"tool_name":"Bash","tool_input":{"command":"git grep -n x -- crates workflows"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -rn x crates README.md"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -n x README.md"},"cwd":"ROOT"}
allow	{"tool_name":"Bash","tool_input":{"command":"find . -path ./docs -prune -o -name '*.rs' -exec grep -l x {} +"}}
allow	{"tool_name":"Bash","tool_input":{"command":"find crates -name '*.rs' -exec grep -l x {} +"}}
allow	{"tool_name":"Bash","tool_input":{"command":"find docs -name '*.rst'"}}
allow	{"tool_name":"Bash","tool_input":{"command":"git ls-files crates | xargs -n 1 echo"}}
allow	{"tool_name":"Grep","tool_input":{"pattern":"x","glob":"*.rs"}}
allow	{"tool_name":"Grep","tool_input":{"pattern":"x","type":"rust"}}
allow	{"tool_name":"Grep","tool_input":{"pattern":"x","glob":"!docs/**"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -n DEC_ docs/schemas.json"}}
allow	{"tool_name":"Bash","tool_input":{"command":"python3 -c 'import json' docs/schemas.json"}}
allow	{"tool_name":"Bash","tool_input":{"command":"cat docs/ubproject.toml docs/test-runs.json"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -n x docs/*.json"}}
allow	{"tool_name":"Bash","tool_input":{"command":"grep -rn x docs/schemas.json"}}
allow	{"tool_name":"Bash","tool_input":{"command":"cat \"$CLAUDE_PROJECT_DIR\"/docs/schemas.json"}}
allow	{"tool_name":"Grep","tool_input":{"pattern":"x","path":"docs/schemas.json"}}
allow	{"tool_name":"Grep","tool_input":{"pattern":"x","path":"docs","glob":"*.json"}}
allow	{"tool_name":"Grep","tool_input":{"pattern":"x","path":"docs","type":"json"}}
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
    echo "graph-files: the requirements graph's documents are read only to edit them (RULE_GRAPH_FILES_READ_ONLY_TO_EDIT). Ask the graph instead: tools/ubc query cypher --project docs --strict 'MATCH (n) WHERE n.content CONTAINS \"<text>\" RETURN n.id, n.docname'; read the part you edit with the Read tool. A search of a folder holding docs/ passes when it leaves docs out: --exclude-dir=docs, -g '!docs', ':!docs', or a Grep glob such as '!docs/**' or '*.rs'." >&2
    exit 2
fi
exit 0

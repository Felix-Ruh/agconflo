#!/bin/sh
# What a model may look at of the project (DEC_MODEL_LOOKS_THROUGH_NARROW_NODES), the folder of its requirements
# graph left to the tool graph: sh workflow/look.sh read PATH LINES | search PATTERN FOLDER | list FOLDER |
# history PATH LINES. Setting graph_files names the graph's folder, or is empty.

. "$(dirname "$0")/project.sh"
hidden=${graph_files:-}
cd "$clone" || stop "there is no project" 2

# within PATH: whether it lies in the graph's folder, by whatever way it is written.
within() {
  [ -n "$hidden" ] || return 1
  case "$(realpath -m --relative-to=. -- "$1" 2> /dev/null)/" in "$hidden"/*) return 0 ;; esac
  return 1
}
refuse_graph() {
  within "$1" || return 0
  echo "$1 holds the requirements graph, which $what does not show: ask graph instead, such as $2"
  exit 1
}
lines() {
  case $1 in
    '') echo '1,$' ;;
    [0-9]*-[0-9]*) echo "${1%%-*},${1#*-}" ;;
    *) echo "lines is FIRST-LAST, such as 40-80, or empty for the whole file" >&2; return 1 ;;
  esac
}

what=${1:-}
[ $# -eq 0 ] || shift
case $what in
  read)
    refuse_graph "$1" 'MATCH (n {id: "ID"}) RETURN n.title, n.statement, n.content'
    [ -f "$1" ] || { echo "no such file: $1"; exit 1; }
    range=$(lines "${2:-}" 2>&1) || { echo "$range"; exit 1; }
    nl -ba -- "$1" | sed -n "${range}p" | clip 200000
    ;;
  search)
    refuse_graph "$2" 'MATCH (n) WHERE n.content CONTAINS "word" RETURN n.id, n.title'
    if [ -n "$hidden" ]; then set -- "$1" "$2" -g "!/$hidden/**"; fi
    pattern=$1 folder=$2
    shift 2
    rg -n --no-heading --max-columns 300 "$@" -e "$pattern" -- "$folder" > "$scratch/found" 2>&1
    found=$?
    [ "$found" != 1 ] || echo "no line matches"
    clip 60000 < "$scratch/found"
    [ -z "$hidden" ] || echo "($hidden, the requirements graph, is not searched: ask graph for it)"
    [ "$found" -le 1 ]
    ;;
  list)
    refuse_graph "$1" 'MATCH (n) WHERE n.docname CONTAINS "decisions" RETURN n.id, n.title'
    [ -e "$1" ] || { echo "no such folder: $1"; exit 1; }
    if [ -n "$hidden" ]; then set -- "$1" ":(exclude)$hidden"; fi
    git ls-files -co --exclude-standard -- "$@" | clip 60000
    ;;
  history)
    refuse_graph "$1" 'MATCH (n {id: "ID"}) RETURN n.decided_on, n.content'
    [ -f "$1" ] || { echo "no such file: $1"; exit 1; }
    range=$(lines "${2:-}" 2>&1) || { echo "$range"; exit 1; }
    if [ -z "${2:-}" ]; then
      git log -n 10 --date=short --format='%n== %h %ad %s%n%n%b' --stat -- "$1"
    else
      git log -n 6 --date=short --format='%n== %h %ad %s%n%n%b' -L "$range:$1"
    fi 2>&1 | clip 60000
    ;;
  *) stop "usage: sh workflow/look.sh read|search|list|history ..." 2 ;;
esac

#!/bin/sh
# Tests the commands working on the project's clone, on a small project of its own in a temporary folder, with
# git, ripgrep and workflow-edit at hand: sh workflows/agconflo-workflow/commands/test/project_cases.sh

set -u
commands=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d) || exit 2
trap 'rm -rf "$work"' EXIT
mkdir "$work/tmp" "$work/bin"
export TMPDIR="$work/tmp"
ln -s "$commands" "$work/workflow"
cd "$work" || exit 2
if ! workflow-edit edit NONE > /dev/null 2>&1; then
  rustc --edition 2024 -o "$work/bin/workflow-edit" "$commands/../../../crates/workflow-edit/src/main.rs" || exit 2
  PATH="$work/bin:$PATH"
fi

failed=0 passed=0
is() {
  if [ "$2" = "$3" ]; then passed=$((passed + 1)); else
    failed=$((failed + 1))
    printf 'FAILED %s\n  got:    %s\n  wanted: %s\n' "$1" "$2" "$3"
  fi
}
holds() {
  case $2 in *"$3"*) passed=$((passed + 1)) ;; *) failed=$((failed + 1)); printf 'FAILED %s\n  it says: %s\n  not: %s\n' "$1" "$2" "$3" ;; esac
}
without() {
  case $2 in *"$3"*) failed=$((failed + 1)); printf 'FAILED %s\n  it says: %s\n  which holds: %s\n' "$1" "$2" "$3" ;; *) passed=$((passed + 1)) ;; esac
}
# run COMMAND VALUE...: its output in $said, its status in $status.
run() {
  name=$1
  shift
  said=$(sh "workflow/$name.sh" "$@" 2>&1)
  status=$?
}
g() { git -C project -c user.name=t -c user.email=t@t.invalid -c commit.gpgsign=false "$@"; }
sheet() { printf 'COMMAND:\n%s\n\nCOMMIT:\n%s\n\nKIND:\n%s\n\nFILE:\n%s\n\nCASE:\n%s\n\nNOTICED:\n\n' "$@"; }
block() { printf 'FILE: %s\n<<<<<<< FIND\n%s\n=======\n%s\n>>>>>>> END' "$1" "$2" "$3"; }

# A project whose sum.sh adds wrongly, with a graph of requirements in docs.
git init -q -b main project
mkdir project/docs project/src project/tests
printf 'add_numbers() { echo $(($1 - $2)); }\n' > project/src/sum.sh
printf 'Use `add_numbers`.\n' > project/README.md
printf 'add_numbers is required\n' > project/docs/req.rst
printf 'tools/\n' > project/.gitignore
printf '#!/bin/sh\nfor t in tests/*.sh; do [ ! -f "$t" ] || sh "$t" || exit 1; done\necho all passed\n' > project/gate.sh
mkdir project/tools && echo ignored > project/tools/held
g add -A && g commit -q -m base
g update-ref refs/agconflo/base HEAD
echo 'add_numbers is to add' > project/PLAN.txt
g add -A && g commit -q -m plan
g update-ref refs/agconflo/plan HEAD

# Looking
export graph_files=docs
run look read README.md ""
is "a file is read with its lines numbered" "$said" "$(printf '     1\tUse `add_numbers`.')"
run look read gate.sh 2-2
is "a range of lines" "$(printf '%s\n' "$said" | wc -l)$status" 10
run look read gate.sh two
is "no range" "$status:$said" "1:lines is FIRST-LAST, such as 40-80, or empty for the whole file"
run look read docs/req.rst ""
holds "the graph is not read" "$status$said" "1docs/req.rst holds the requirements graph, which read does not show"
run look read ./src/../docs/req.rst ""
holds "the graph is not read by another way" "$status$said" "1./src/../docs/req.rst holds the requirements graph"
run look read nothing.md ""
is "a file not there" "$status:$said" "1:no such file: nothing.md"
run look search add_numbers .
holds "a search finds the code" "$said" "src/sum.sh:1:add_numbers()"
without "a search leaves the graph out" "$said" "is required"
holds "a search says what it left out" "$said" "(docs, the requirements graph, is not searched"
run look search 'no such thing' .
holds "a search for nothing" "$status$said" "0no line matches"
run look search '(' .
is "a pattern that is none" "$([ "$status" != 0 ] && echo refused)" refused
run look list .
holds "a list" "$said" "src/sum.sh"
without "a list without the graph" "$said" "docs/req.rst"
without "a list without what git ignores" "$said" "tools/held"
run look history src/sum.sh 1-1
holds "the history of a line" "$said" "base"
(graph_files='' && export graph_files && sh workflow/look.sh read docs/req.rst '' > /dev/null) && is "no graph, nothing hidden" 0 0 || is "no graph, nothing hidden" 1 0

run names-in "$(printf 'add_numbers\nno_such_name\nadd_numbers')"
is "the files holding a name, the plan's own not" "$said" "$(printf 'README.md: names `add_numbers`\nsrc/sum.sh: names `add_numbers`')"
g update-ref -d refs/agconflo/plan
run names-in add_numbers
is "the files holding a name before there is a plan" "$status:$(printf '%s\n' "$said" | wc -l)" 0:3
g update-ref refs/agconflo/plan HEAD
for n in 1 2 3 4 5 6 7 8 9 10 11 12 13; do echo common_name > "project/src/$n"; done
run names-in "common_name"
is "a name too common" "$status:$said" "0:"
rm project/src/[0-9]*

run asked graph x
holds "a setting without a text" "$status$said" "2asked: the setting graph has no text"
graph='printf "%s|%s\n" "$1" "$PWD"; exit 3'; export graph
run asked graph "a b'c"
is "a setting run with its values in /work" "$status:$said" "3:a b'c|$work"

# What Agconflo's own profile hands a step of its graph, ubc a stand-in that answers with the files answer, said and ends.
ln -s "$commands/../profiles/agconflo" "$work/profile"
graph=$(sed -n "s/^GRAPH='\(.*\)'$/\1/p" profile/profile.sh)
printf '#!/bin/sh\nfor asked; do :; done\nprintf %%s "$asked" > ../asked\ncat ../said >&2\ncat ../answer\nexit "$(cat ../ends)"\n' > project/tools/ubc
chmod +x project/tools/ubc
echo 'Processing 3 files' > said
echo 0 > ends
echo '[{"n.id": "REQ_A", "n.title": "One"}, {"n.id": "REQ_LONGER", "n.title": "Two"}]' > answer
run asked graph 'MATCH (n) WHERE n.id = "A" RETURN n.id'
is "rows of one line each" "$status:$said" "0:n.id | n.title
REQ_A | One
REQ_LONGER | Two
2 rows returned."
is "the query as it was given" "$(cat asked)" 'MATCH (n) WHERE n.id = "A" RETURN n.id'
printf '%s' '[{"n.content": "first\n\n  indented | \"quoted\"", "n.id": "REQ_A", "n.kind": null}, {"n.content": "short", "n.id": "REQ_B", "n.kind": 7}]' > answer
run asked graph x
is "a value of several lines as it stands" "$status:$said" "0:n.content:
first

  indented | \"quoted\"
n.id: REQ_A
n.kind: null

n.content: short
n.id: REQ_B
n.kind: 7

2 rows returned."
echo '[{"n": {"labels": ["dec"], "properties": {"board": null, "hide": false, "id": "DEC_A"}}}]' > answer
run asked graph x
is "a need without the fields it does not have" "$status:$said" '0:n
{"labels":["dec"],"properties":{"hide":false,"id":"DEC_A"}}
1 row returned.'
echo '[]' > answer
run asked graph x
is "no rows" "$status:$said" "0:0 rows returned."
printf 'Building the index\nunknown label `rulee`\ndid you mean `rule`?\n' > said
echo 2 > ends
: > answer
run asked graph x
is "a query refused, with all that is said of it" "$status:$said" "2:unknown label \`rulee\`
did you mean \`rule\`?"
rm profile project/tools/ubc asked said ends answer

# The Agconflo profile's check that a need names code by its marker and not by a line's number
named=$work/named
mkdir -p "$named/docs/evidence" "$named/src"
printf '%s\n' '// @One,IMPL_ONE,impl,[CREQ_A],[]' 'fn one() {}' '' '// @Two,TRACE_TWO,trace,[],[DEC_B]' 'fn two() {' '    // here' '}' > "$named/src/a.rs"
echo 'See a.rs:2, as it stood.' > "$named/docs/old.rst"
git -C "$named" init -q && git -C "$named" add -A && git -C "$named" -c user.name=t -c user.email=t@t commit -q -m base
git -C "$named" update-ref refs/agconflo/base HEAD
lines_named() { said=$(AGCONFLO_PROJECT=$named sh "$commands/../profiles/agconflo/lines-named.sh" 2>&1) && status=0 || status=$?; }
echo 'IMPL_ONE does it, for 3:1 reasons.' > "$named/docs/new.rst"
echo 'Seen at src/a.rs:6.' > "$named/docs/evidence/e.rst"
echo 'Then a.rs:2 changes.' > "$named/docs/pull-requests.rst"
git -C "$named" add -A
lines_named
is "code named by its marker, evidence and plans by a line" "$status:$said" "0:"
echo 'It is decided at src/a.rs:6 and a.rs:2–3, not in gone.rs:7.' >> "$named/docs/new.rst"
lines_named
is "a line named by its number, with the marker there" "$status:$said" "1:a.rs:2 names a line by its number, and lines move: name the code by its marker, there IMPL_ONE
gone.rs:7 names a line by its number, and lines move: name the code by its marker
src/a.rs:6 names a line by its number, and lines move: name the code by its marker, there TRACE_TWO"

# The Agconflo profile's list of what a change decided and no marker names
marks=$work/marks
mkdir -p "$marks/docs" "$marks/src"
printf '%s\n' '// @One,IMPL_ONE,impl,[CREQ_A],[DEC_OLD]' 'fn one() {}' > "$marks/src/a.rs"
printf '.. dec:: Old\n   :id: DEC_OLD_UNMARKED\n   :statement: It stood.\n' > "$marks/docs/a.rst"
git -C "$marks" init -q && git -C "$marks" add -A && git -C "$marks" -c user.name=t -c user.email=t@t commit -q -m plan
git -C "$marks" update-ref refs/agconflo/plan HEAD
for id in DEC_ONE DEC_TWO DEC_CHANGE_A CREQ_NEW; do
  printf '\n.. dec:: Title\n   :id: %s\n   :dec_status: proposed\n   :statement: %s shall hold.\n' "$id" "$id"
done >> "$marks/docs/a.rst"
unmarked() { said=$(AGCONFLO_PROJECT=$marks sh "$commands/../profiles/agconflo/unmarked.sh" 2>&1) && status=0 || status=$?; }
unmarked
is "what a change decided, but for change records" "$status:$said" "0:CREQ_NEW: CREQ_NEW shall hold.
DEC_ONE: DEC_ONE shall hold.
DEC_TWO: DEC_TWO shall hold."
printf '%s\n' '// @Two,TRACE_TWO,trace,[],[DEC_ONE]' 'fn two() {}' > "$marks/src/new.rs"
sed -i 's/\[CREQ_A\]/[CREQ_A, CREQ_NEW]/' "$marks/src/a.rs"
echo '// DEC_TWO in a comment is no marker' >> "$marks/src/a.rs"
unmarked
is "what no marker names yet, one in a new file counted" "$status:$said" "0:DEC_TWO: DEC_TWO shall hold."

# The Agconflo profile's need as a text
one=$work/one
mkdir -p "$one/tools"
printf '%s\n' '#!/bin/sh' 'for query; do :; done' 'case $query in *"\"CREQ_ONE\""*) cat need.json ;; *"\"EVD_ONE\""*) cat seen.json ;; *) echo "[]" ;; esac' > "$one/tools/ubc"
chmod +x "$one/tools/ubc"
echo '[{"id": "CREQ_ONE", "title": "One adds", "statement": "It shall add.", "observation": null, "content": "And so on.\\nTwo lines."}]' > "$one/need.json"
echo '[{"id": "EVD_ONE", "title": "Seen", "statement": null, "observation": "It added.", "content": ""}]' > "$one/seen.json"
need_text() { said=$(AGCONFLO_PROJECT=$one sh "$commands/../profiles/agconflo/need-text.sh" "$1" 2>&1) && status=0 || status=$?; }
need_text CREQ_ONE
is "a need with its statement and its body" "$status:$said" "0:CREQ_ONE: One adds

It shall add.

And so on.
Two lines."
need_text EVD_ONE
is "a need with an observation and no body" "$status:$said" "0:EVD_ONE: Seen

It added."
need_text CREQ_GONE
is "no text of a need that is none" "$status:$said" "0:"
need_text 'src/a.rs" OR n.id = "CREQ_ONE'
is "no text of what is no id" "$status:$said" "0:"

# A decision's status as the settings let a run give it
given=$work/given
mkdir -p "$given/project/docs"
printf '.. dec:: One\n   :id: DEC_ONE\n   :dec_status: accepted\n' > "$given/project/docs/needs.rst"
git -C "$given/project" init -q && git -C "$given/project" add -A
git -C "$given/project" -c user.name=t -c user.email=t@t.invalid -c commit.gpgsign=false commit -q -m base
git -C "$given/project" update-ref refs/agconflo/base HEAD
need() {
  said=$(cd "$given" && graph_files=docs graph_check=true graph_kept=dec graph_status=dec_status:proposed:superseded sh "$commands/need.sh" "$@" 2>&1)
  status=$?
}
need insert DEC_ONE dec DEC_TWO Two
need set DEC_TWO dec_status accepted
is "a run accepts no decision of its own" "$status:$said" "3:refused: DEC_TWO this run inserted, and the only dec_status a run gives such a need is proposed"
need link DEC_TWO dec_status accepted
is "nor by a link" "$status:$said" "3:refused: dec_status is no link"
need set DEC_TWO dec_status proposed
is "it proposes one" "$status:$(grep -c 'dec_status: proposed' "$given/project/docs/needs.rst")" 0:1

# The Agconflo profile's needs a run leaves as they are, and those that say what a test shows
sorted=$work/sorted
mkdir -p "$sorted/tools"
printf '%s\n' '#!/bin/sh' 'for query; do :; done' 'printf "%s\n" "$query" > query' 'cat rows.json' > "$sorted/tools/ubc"
chmod +x "$sorted/tools/ubc"
echo '[{"id": "DEC_ONE", "type": "dec", "status": "accepted"}, {"id": "DEC_OLD", "type": "dec", "status": "superseded"}, {"id": "DEC_OWN", "type": "dec", "status": "proposed"}, {"id": "EVD_ONE", "type": "evd", "status": null}, {"id": "TEST_ONE", "type": "test_case", "status": null}]' > "$sorted/rows.json"
kept_or_test() { said=$(graph_kept="$1" AGCONFLO_PROJECT=$sorted sh "$commands/../profiles/agconflo/kept-or-test.sh" "$2" 2>&1) && status=0 || status=$?; }
kept_or_test "dec evd" 'DEC_ONE
TEST_ONE
src/a.rs'
is "needs that keep their words, decisions by their status and one of a test" "$status:$said" "0:DEC_ONE decision
DEC_OLD kept
DEC_OWN own
EVD_ONE kept
TEST_ONE test"
is "asked by the ids and the types of the setting" "$(cat "$sorted/query")" 'MATCH (n) WHERE n.id IN ["DEC_ONE","TEST_ONE"] AND (n.type = "test_case" OR n.type IN ["dec","evd"]) RETURN n.id AS id, n.type AS type, n.dec_status AS status'
kept_or_test "" 'TEST_ONE'
holds "with no type that keeps its words" "$(cat "$sorted/query")" 'n.type IN []'
rm "$sorted/query"
kept_or_test "dec" 'src/a.rs: a comment'
is "nothing asked where no need is named" "$status:$said:$(ls "$sorted" | tr '\n' ' ')" "0::rows.json tools "

# What this work recorded, a stand-in giving the rows asked for
here_at=$work/here
mkdir -p "$here_at/docs" "$here_at/tools"
printf '%s\n' '#!/bin/sh' 'for query; do :; done' 'echo "$query" > asked' 'cat rows.json' > "$here_at/tools/ubc"
chmod +x "$here_at/tools/ubc"
printf '%s\n' '   :id: DEC_BEFORE' > "$here_at/docs/a.rst"
h() { git -C "$here_at" -c user.name=t -c user.email=t@t.invalid -c commit.gpgsign=false "$@"; }
h init -q && h add -A && h commit -q -m base && h update-ref refs/agconflo/base HEAD
echo '[{"id": "EVD_SEEN", "title": "Seen", "statement": null, "observation": "It adds."}, {"id": "DEC_MADE", "title": "Made", "statement": "It shall add.", "observation": null}]' > "$here_at/rows.json"
printf '%s\n' '   :id: DEC_BEFORE' '   :id: DEC_MADE' '   :id: EVD_SEEN' '   :id: DEC_CHANGE_ONE' '   :id: EVD_IMPACT_ONE' '   :id: CREQ_ONE' > "$here_at/docs/a.rst"
h add -A && h commit -q -m work
printf '%s\n' '   :id: DEC_NOT_COMMITTED' >> "$here_at/docs/a.rst"
is "what this work recorded, in order" "$(AGCONFLO_PROJECT=$here_at sh "$commands/../profiles/agconflo/recorded-here.sh" 2>&1)" "DEC_MADE: Made. It shall add.
EVD_SEEN: Seen. It adds."
is "asked of its decisions and evidence alone, those committed" "$(grep -oE '\[[^]]*\]' "$here_at/asked" | head -n 1)" '["DEC_MADE","EVD_SEEN"]'
h reset -q --hard refs/agconflo/base && rm "$here_at/asked" 2> /dev/null
is "nothing of a work that recorded nothing" "$(AGCONFLO_PROJECT=$here_at sh "$commands/../profiles/agconflo/recorded-here.sh" 2>&1):$(ls "$here_at/asked" 2> /dev/null)" ":"

# A decision of the Agconflo profile's superseded, the graph's check a stand-in that refuses what holds the word unholy
placed=$work/placed
mkdir -p "$placed/profile" "$placed/project/docs" "$placed/project/src" "$placed/project/tools" "$placed/project/scripts"
cp "$commands"/../profiles/agconflo/graph.sh "$commands"/../profiles/agconflo/supersede.sh "$placed/profile/"
printf '%s\n' '! grep -rn unholy project/docs' > "$placed/profile/graph-check.sh"
printf '%s\n' '.. dec:: One' '   :id: DEC_ONE' '   :dec_status: accepted' '   :decided_on: 2026-12-01' '   :decided_in: PR_1' \
  '   :supersedes: DEC_OLDEST' '   :supported_by: EVD_A, EVD_B' '   :concerns: TOOL_X' '   :statement: It shall add.' '' '   As ``DEC_ONE`` says.' '' \
  '.. dec:: Two' '   :id: DEC_TWO' '   :dec_status: superseded' '   :statement: It shall not.' > "$placed/project/docs/needs.rst"
printf '%s\n' '.. rule:: A rule' '   :id: RULE_ONE' '   :follows: DEC_THREE, DEC_ONE' '' '   After ``DEC_ONE``.' > "$placed/project/docs/rules.rst"
printf '%s\n' '// @It adds,IMPL_ADD,impl,[CREQ_ADD],[DEC_ONE, DEC_ONE_MORE]' '// DEC_ONE in words' > "$placed/project/src/a.rs"
echo '.. pull_request:: Old' > "$placed/project/docs/pull-requests.rst"
p() { git -C "$placed/project" -c user.name=t -c user.email=t@t.invalid -c commit.gpgsign=false "$@"; }
p init -q && p add -A && p commit -q -m base && p update-ref refs/agconflo/base HEAD
printf '%s\n' '' '.. pull_request:: This work' '   :id: PR_9' >> "$placed/project/docs/pull-requests.rst"
p add -A && p commit -q -m opened
supersede() { said=$(cd "$placed" && AGCONFLO_PROJECT=project sh profile/supersede.sh "$@" 2>&1) && status=0 || status=$?; }
supersede DEC_ONE DEC_NEW "It adds twice." "It shall add twice – always." "EVD_C" "It adds, as before.

Twice, as measured."
is "a decision is put in the place of one" "$status:$said" "0:DEC_NEW stands in the place of DEC_ONE, linked as that one is, and what followed DEC_ONE follows it: src/a.rs 
DEC_ONE is superseded; DEC_NEW is proposed, as a run proposes a decision and the maintainer accepts it."
is "with what the old one had, dated and proposed" "$(sed -n '/dec:: It adds twice/,/dec:: Two/p' "$placed/project/docs/needs.rst")" ".. dec:: It adds twice
   :id: DEC_NEW
   :dec_status: proposed
   :decided_on: $(date +%F)
   :decided_in: PR_9
   :supersedes: DEC_ONE
   :supported_by: EVD_A, EVD_B, EVD_C
   :concerns: TOOL_X
   :statement: It shall add twice - always.

   It adds, as before.

   Twice, as measured.

.. dec:: Two"
is "the old one superseded and nothing else of it changed" "$(p diff -U0 -- docs/needs.rst | grep -c '^-')$(sed -n 3p "$placed/project/docs/needs.rst")" "2   :dec_status: superseded"
is "a marker and a link follow it, words do not" "$(cat "$placed/project/src/a.rs" "$placed/project/docs/rules.rst")" '// @It adds,IMPL_ADD,impl,[CREQ_ADD],[DEC_NEW, DEC_ONE_MORE]
// DEC_ONE in words
.. rule:: A rule
   :id: RULE_ONE
   :follows: DEC_THREE, DEC_NEW

   After ``DEC_ONE``.'
supersede DEC_ONE DEC_NEWER "It adds thrice" "It shall add thrice." "" "Thrice."
is "another try begins from the last commit" "$status:$(grep -c 'DEC_NEW$\|DEC_NEWER$' "$placed/project/docs/needs.rst"):$(grep -c 'supported_by: EVD_A, EVD_B$' "$placed/project/docs/needs.rst")" "0:1:2"
supersede DEC_ONE DEC_NEW "It is unholy" "It shall add." "" "Why."
holds "what the graph refuses is said" "$status:$said" "1:supersede: the graph does not hold it: project/docs/needs.rst"
is "and nothing is left of it" "$(p status --porcelain)" ""
printf '%s\n' '// @It adds too,TRACE_BOTH,trace,[],[DEC_ONE, DEC_X, DEC_HERE]' > "$placed/project/src/b.rs"
printf '%s\n' '' '.. rule:: Another' '   :id: RULE_BOTH' '   :follows: DEC_HERE, DEC_ONE' >> "$placed/project/docs/rules.rst"
printf '%s\n' '' '.. dec:: This work decided it' '   :id: DEC_HERE' '   :dec_status: proposed' '   :decided_in: PR_9' '   :refines: DEC_ONE' '   :concerns: TOOL_X, DEC_ONE' '   :statement: It shall add twice.' '' '   So.' >> "$placed/project/docs/needs.rst"
p add -A && p commit -q -m decided
supersede DEC_ONE DEC_HERE "" "" "" ""
is "a decision this work recorded takes the place of one" "$status:$said:$(p diff -U0 -- docs/needs.rst | grep '^[-+] ')" "0:DEC_HERE stands in the place of DEC_ONE, linked as that one is, and what followed DEC_ONE follows it: src/a.rs src/b.rs 
DEC_ONE is superseded; DEC_HERE is proposed, as a run proposes a decision and the maintainer accepts it.:-   :dec_status: accepted
+   :dec_status: superseded
-   :refines: DEC_ONE
-   :concerns: TOOL_X, DEC_ONE
+   :concerns: TOOL_X
+   :supersedes: DEC_ONE"
is "where both were named it is named once" "$(cat "$placed/project/src/b.rs"):$(tail -n 1 "$placed/project/docs/rules.rst")" "// @It adds too,TRACE_BOTH,trace,[],[DEC_HERE, DEC_X]:   :follows: DEC_HERE"
is "and is followed as one written for it is" "$(grep -c DEC_HERE "$placed/project/src/a.rs")$(grep -c 'follows: DEC_THREE, DEC_HERE' "$placed/project/docs/rules.rst")" "11"
supersede DEC_ONE DEC_HERE "Another" "It shall." "" "B"
is "its words are never written over" "$status:$said:$(p status --porcelain)" "1:supersede: this work recorded DEC_HERE already: its id alone names it, and another decision takes another id:"
supersede DEC_ONE DEC_TWO "" "" "" ""
is "one that stood before this work is not named alone" "$status:$said:$(p status --porcelain)" "1:supersede: this work recorded no decision DEC_TWO, so it takes more than its id:"
for wrong in "DEC_TWO DEC_NEW|DEC_TWO is no decision that stands" "DEC_GONE DEC_NEW|no need has the id DEC_GONE" \
  "RULE_ONE DEC_NEW|RULE_ONE is no decision that stands" "DEC_ONE DEC_TWO|a need with the id DEC_TWO stands already" \
  "DEC_ONE NEW|the id of a decision begins with DEC_, not NEW" "DEC_ONE DEC_new|an id holds capital letters, digits and underscores alone"; do
  # shellcheck disable=SC2086
  supersede ${wrong%|*} "T" "It shall." "" "B"
  holds "refused: ${wrong#*|}" "$status:$said" "1:supersede: "
  holds "refused with its reason" "$said" "${wrong#*|}"
  is "nothing changed by it" "$(p status --porcelain)" ""
done

# The Agconflo profile's needs a text names and the graph does not hold
lacks=$work/lacks
mkdir -p "$lacks/tools"
printf '%s\n' '#!/bin/sh' 'cat rows.json' > "$lacks/tools/ubc"
chmod +x "$lacks/tools/ubc"
echo '[{"id": "CREQ_ONE"}, {"id": "CREQ_ONE_MORE"}, {"id": "DEC_ONE"}, {"id": "TEST_A_B"}]' > "$lacks/rows.json"
lacking() { said=$(AGCONFLO_PROJECT=$lacks sh "$commands/../profiles/agconflo/needs-lacking.sh" "$1" 2>&1) && status=0 || status=$?; }
lacking 'CREQ_ONE: reads as `DEC_ONE` and `CREQ_GONE` have it, by CREQ_ONE_MORE.
DEC_ONE_LESS: at most MAX_TOKENS, as every CREQ_ONE_* and DEC_* says, CREQ_GONE among them'
is "the needs named that are none, within a sentence and at its head" "$status:$said" "0:CREQ_GONE
DEC_ONE_LESS"
lacking 'CREQ_ONE: `counted` reads MAX_TOKENS'
is "no need lacking" "$status:$said" "0:"
echo '[]' > "$lacks/rows.json"
lacking 'CREQ_ONE: stays'
is "a graph that answers nothing is no graph without needs" "$status:$said" "1:needs-lacking: the graph holds no need"

# The Agconflo profile's needs beside what a plan changes, in each file a change goes through
both=$work/both
mkdir -p "$both/src"
printf '%s\n' '// @One,IMPL_ONE,impl,[CREQ_ONE],[]' 'fn one() {' '    // @Within,IMPL_WITHIN,impl,[CREQ_WITHIN],[]' '    two()' '}' '' '// @Two,IMPL_TWO,impl,[CREQ_TWO],[]' 'fn two() {}' > "$both/src/a.rs"
printf '%s\n' '// @Three,IMPL_THREE,impl,[CREQ_THREE],[]' 'fn three() {}' '' '// @Four,IMPL_FOUR,impl,[CREQ_FOUR],[]' 'fn four() {}' > "$both/src/b.rs"
git -C "$both" init -q
said=$(AGCONFLO_PROJECT=$both sh "$commands/../profiles/agconflo/markers-in.sh" 'src/a.rs: `one` takes a number, which `three` in `b.rs` gives it
src/gone.rs: `four` goes' 2>&1) && status=0 || status=$?
is "the needs beside a change in both its files" "$status:$said" "0:CREQ_ONE
CREQ_THREE
CREQ_WITHIN"

# Editing
export build='sh -n project/src/sum.sh' graph_check=''
run apply "$(block src/sum.sh 'add_numbers() { echo $(($1 - $2)); }' 'add_numbers() { echo $(($1 + $2)); }')"
is "an edit applied" "$status:$said" "0:applied: changed src/sum.sh"
run diff-now
holds "what changed" "$said" '+add_numbers() { echo $(($1 + $2)); }'
run check "$(printf 'exit status 0\napplied: changed src/sum.sh')"
is "it builds" "$status:$said" "0:it builds, and the requirements graph is as it has to be"
run check "$(printf 'exit status 3\nrefused: x')"
is "a refused edit is not checked" "$status:$said" "1:not checked: the edit was not applied"
run work changes
is "no change of the code stands yet" "$status:$said" "0:"
run commit-edit change "$(printf 'src/sum.sh: `add_numbers` adds\nand more')"
change=$said
is "a commit" "$status:$(g log -1 --format=%s)" '0:wip change: src/sum.sh: `add_numbers` adds'
is "the commit printed" "$change" "$(g rev-parse HEAD)"
run commit-edit change "nothing"
is "nothing to commit" "$status:$said" "0:"
run apply "$(block docs/req.rst add_numbers x)"
holds "the graph is not edited" "$status$said" "3refused: docs/req.rst holds the requirements graph"
run apply "$(block .git/config core x)"
holds "git's own is not edited" "$status$said" "3refused: .git/config is git's own"
run apply NONE
is "no edit" "$status" 0
run apply "$(block src/sum.sh 'add_numbers()' 'added()'; echo; block src/new.sh '' ': new'; echo; block src/sum.sh 'no such line' x)"
holds "several edits, one of them refused" "$status$said" "3refused: edit 3 of 3, and so none of them: the FIND text stands 0 times"
is "none of them made" "$(g status --porcelain)" ""

run apply-test "$(block src/sum.sh 'echo' 'echo (')"
is "an edit breaking the build is taken back" "$status:$(g status --porcelain):$(grep -c 'echo (' project/src/sum.sh)" "2::0"
run apply-test "$(block tests/one.sh '' '. src/sum.sh; [ "$(add_numbers 2 3)" = 5 ]')"
is "a test applied" "$status" 0
run commit-edit "positive test" "2 and 3 give 5"
one=$said

# Proving
run run-twice "$(sheet 'sh tests/one.sh' "$one" 'revert proof test' tests/one.sh '2 and 3 give 5')"
is "a test needing the change proves it" "$status" 0
holds "with the change" "$said" "WITH THE CHANGE it passed"
holds "without it" "$said" "WITH THE CHANGE TAKEN OUT it failed (exit status 1)"
run run-twice "$(sheet 'true' "$one" x x x)"
is "a test passing either way proves nothing" "$status" 1
run run-twice "$(sheet 'false' "$one" x x x)"
is "a test failing either way proves nothing" "$status" 1
run run-twice "$(printf 'KIND:\nx\n\nWHY NONE WAS WRITTEN:\ny\n')"
is "no test" "$status:$said" "1:there is no test to run"
run run-before "$(sheet 'sh tests/one.sh; echo "so: $?"; sh tests/one.sh' "$one" x x x)"
is "a test of what the change puts right fails before it" "$status:$said" "1:so: 1"
run run-before "$(sheet 'true' "$one" x x x)"
is "one of what stood passes before it" "$status" 0
run run-before "$(sheet '' "$one" x x x)"
is "none is run where there is none" "$status:$said" "125:there is no test to run"
# A test file of several, one of which calls what another change adds, so that none of them builds without it.
before=$(g rev-parse HEAD)
printf '. src/sum.sh\n. tests/all\n: "$(true)"\n"$1"\n' > project/tests/run
printf 'sums_right() { [ "$(add_numbers 4 5)" = 9 ]; }\n' > project/tests/all
run commit-edit "positive test" "4 and 5"
echo 'twice_of() { echo $(($1 * 2)); }' >> project/src/sum.sh
run commit-edit change "src/sum.sh: twice"
echo 'doubles_right() { [ "$(twice_of 2)" = 4 ]; }' >> project/tests/all
run commit-edit "edge case test" "twice 2"
doubled=$said
sed -i 's/^sums_right() {/& echo as changed since;/' project/tests/all
run commit-edit "revert proof test" "4 and 5, telling so"
changed=$said
test_builds='cd project && for name in $(grep -oE "add_numbers|twice_of" tests/all); do grep -q "^$name()" src/sum.sh || { echo "no $name"; exit 1; }; done'
export test_builds
stood='(its test stood already)'
run run-twice "$(sheet 'sh tests/run sums_right' "$stood" x x x)"
is "one test is run without the others" "$status" 0
holds "and fails by what it asserts" "$said" "$(printf 'WITH THE CHANGE TAKEN OUT it failed (exit status 1):\nas changed since')"
run run-twice "$(sheet 'sh tests/run doubles_right' "$doubled" x x x)"
is "one that does not build without the change proves nothing" "$status" 1
holds "saying so" "$said" "$(printf 'does not build, so what it asserts is not shown:\nno twice_of')"
run run-twice "$(sheet 'sh tests/run "$(head -n 1 tests/all | cut -d "(" -f 1)"' "$(g rev-parse --short "$changed")" x x x)"
is "one the command does not name is told by its commit" "$status$(printf '%s' "$said" | grep -c "as changed since")" 02
run run-twice "$(sheet 'sh tests/run "$(head -n 1 tests/all | cut -d "(" -f 1)"' "$stood" x x x)"
is "and none taken out where nothing tells it" "$status$(printf '%s' "$said" | grep -c 'no twice_of')" 11
run run-before "$(sheet 'sh tests/run sums_right' "$stood" x x x)"
is "a failed test is run without the others as well" "$status:$said" "1:as changed since"
run run-before "$(sheet 'sh tests/run doubles_right' "$doubled" x x x)"
is "and not where it does not build" "$status" 125
# What the program did before, written back once: every test builds against it as it is.
adds='add_numbers() { echo $(($1 + $2)); }' takes='add_numbers() { echo $(($1 - $2)); }'
doubles='twice_of() { echo $(($1 * 2)); }' nothing='twice_of() { :; }'
all_tests='cd project && [ ! -e tests/all ] && . src/sum.sh && [ "$(add_numbers 5 0)" = 5 ]'; export all_tests
run write-back settled
is "nothing is kept at first" "$status" 1
run write-back keep "$(block src/sum.sh 'no such line' x)"
holds "edits that do not fit" "$status$said" "1the edits could not be applied:"
run write-back keep "$(block src/sum.sh "$doubles" '')"
holds "a name that is gone" "$status$said" "$(printf '1with them the project and every test in it have to build still, and do not:\nno twice_of')"
run write-back keep "$(block gate.sh 'echo all passed' ':')"
is "a line from before the work" "$status:$said" "1:they change lines that the changes of this work did not write, which stay as they are:
gate.sh:$(grep -n 'echo all passed' project/gate.sh | cut -d : -f 1)) echo all passed"
run write-back keep "$(block tests/all 'sums_right() {' 'sums_right() { return;')"
holds "nor one of a test the work wrote" "$status$said" "1they change lines that the changes of this work did not write"
run write-back keep "$(block tests/run ': "$(true)"' ':')"
holds "one that ends in a bracket" "$status$said" "$(printf '1they change lines that the changes of this work did not write, which stay as they are:\ntests/run:3) : "$(true)"')"
run write-back keep "$(block src/sum.sh "$adds" 'add_numbers() { echo 0; }')"
holds "too much written back" "$status$said" "1with them the tests from before this work have to pass"
run write-back settled
is "tried in vain it is not asked for again" "$status$(g rev-parse -q --verify refs/agconflo/back)" 0
run write-back keep "$(block src/sum.sh "$adds" "$takes")"
run write-back settled
is "one that holds is kept" "$status$(g status --porcelain)$(g rev-parse -q --verify refs/agconflo/back-none)" 0
is "beside the work" "$(g cat-file -t refs/agconflo/back)" blob
run run-twice "$(sheet 'sh tests/run doubles_right' "$doubled" x x x)"
holds "a test passing on it" "$status$said" "1WITH THE CHANGE it passed"
holds "is told so" "$said" "WITH WHAT IT CHANGED WRITTEN BACK it passed"
holds "and tried with the change taken out" "$said" "WITH THE CHANGE TAKEN OUT nothing is shown."
run write-back keep "$(block src/sum.sh "$doubles" "$nothing")"
run run-twice "$(sheet 'sh tests/run sums_right' "$stood" x x x)"
is "which can show it as well" "$status$(printf '%s' "$said" | grep -c 'WRITTEN BACK it passed\|TAKEN OUT it failed (exit status 1)')" 02
run write-back keep "$(block src/sum.sh "$adds" "$takes"; echo; block src/sum.sh "$doubles" "$nothing")"
run run-twice "$(sheet 'sh tests/run doubles_right' "$doubled" x x x)"
is "a test of a name that the change made proves it" "$status" 0
holds "by what it asserts" "$said" "WITH WHAT IT CHANGED WRITTEN BACK it failed (exit status 1)"
without "in one way alone" "$said" "TAKEN OUT"
run run-before "$(sheet 'sh tests/run doubles_right' "$doubled" x x x)"
is "a failed test is run so as well" "$status" 1
kept=$(g rev-parse HEAD)
# A test from before that a change has made say what the program does now.
echo '[ "$(add_numbers 5 2)" = 7 ]' > project/src/older
run commit-edit change "src/older: 5 and 2 are 7"
all_tests='cd project && . src/sum.sh && . src/older'
run write-back keep "$(block src/sum.sh "$adds" "$takes")"
holds "one left as the change has it fails" "$status$said" "1with them the tests from before this work have to pass"
run write-back keep "$(block src/sum.sh "$adds" "$takes"; echo; block src/older '= 7' '= 3')"
is "and goes back with what it says" "$status" 0
g reset -q --hard "$kept"
sed -i 's/^twice_of() {/& :;/' project/src/sum.sh
run commit-edit fix "twice 2"
run run-twice "$(sheet 'sh tests/run sums_right' "$stood" x x x)"
is "where it no longer fits the change is taken out" "$status$(printf '%s' "$said" | grep -c 'WRITTEN BACK\|TAKEN OUT it failed')" 01
g reset -q --hard "$kept"
echo ': more' >> project/src/sum.sh
run commit-edit change "src/sum.sh: more"
run write-back settled
is "after another change it is written anew" "$status" 1
g reset -q --hard "$kept"
unset all_tests
echo 'triples_right() { [ "$(thrice_of 1)" = 3 ]; }' >> project/tests/all
echo 'thrice_of() { echo $(($1 * 3)); }' >> project/src/sum.sh
run commit-edit change "src/sum.sh: thrice, and its test"
unset test_builds
run run-twice "$(sheet 'sh tests/run triples_right' "$stood" x x x)"
is "a test that goes with the change proves nothing" "$status" 1
holds "saying that it goes" "$said" "triples_right is not there without it"
g reset -q --hard "$before"
is "the clone is left alone" "$(g status --porcelain)$(g rev-parse HEAD)" "$one"
is "no copy is left" "$(ls "$work/tmp")" ""

mkdir profile && echo 'cd project && sh gate.sh' > profile/gate.sh
export gate='sh profile/gate.sh'
run gate
is "the gate passes" "$status:$said" "0:all passed"
printf '%s' "$(block tests/two.sh '' '. src/sum.sh; [ "$(add_numbers 0 0)" = 1 ]')" > "$work/edit"
run apply-test "$(cat "$work/edit")"
run commit-edit "edge case test" "nothing and nothing give nothing"
two=$said
run gate
is "the gate fails" "$status" 1

renew='cd project && ls tests > docs/runs'; export renew
said=$(sh workflow/run-tests.sh "$(sheet 'sh tests/one.sh' "$one" 'positive test' tests/one.sh '2 and 3 give 5')" \
  "$(sheet 'echo why; sh tests/two.sh' "$two" 'edge case test' tests/two.sh 'nothing and nothing give nothing'; sheet '' '' 'edge case test' '' 'never written')" "" "" "" 2>&1 | tr '\036' '#')
is "every test, and not the gate one of them fails" "$(printf '%s' "$said" | tr -cd '#' | wc -c)" 2
holds "one that passed" "$said" "$(printf 'PASSED\nCOMMAND: sh tests/one.sh\nCOMMIT: %s\nKIND: positive test\nFILE: tests/one.sh\nCASE: 2 and 3 give 5\nFIXES: 0\nOUTPUT:\n#' "$one")"
holds "one that failed" "$said" "$(printf '#FAILED\nCOMMAND: echo why; sh tests/two.sh\n')"
holds "what it printed" "$said" "$(printf 'FIXES: 0\nOUTPUT:\nwhy')"
is "what is written anew is committed" "$(g log -1 --format=%s)" "wip renewed: what the project writes anew after its tests change"
run apply-test "$(block tests/two.sh '= 1' '= 0')"
run commit-edit fix "nothing and nothing give nothing"
fixed=$said
said=$(sh workflow/run-tests.sh "$(sheet 'sh tests/two.sh' "$two" 'edge case test' tests/two.sh 'nothing and nothing give nothing')" "" "" "" \
  "$(sheet 'sh tests/two.sh' "$fixed" 'edge case test' tests/two.sh 'nothing and nothing give nothing')" 2>&1 | tr '\036' '#')
is "a test fixed runs once, and then the gate" "$(printf '%s' "$said" | tr -cd '#' | wc -c)" 2
holds "the gate where each passed" "$said" "$(printf '#PASSED\nCOMMAND: the project'"'"'s own checks, all of them\n')"
holds "as it was fixed, and how often" "$said" "$(printf 'PASSED\nCOMMAND: sh tests/two.sh\nCOMMIT: %s\nKIND: edge case test\nFILE: tests/two.sh\nCASE: nothing and nothing give nothing\nFIXES: 1' "$fixed")"
said=$(gate='echo old; exit 1' sh workflow/run-tests.sh "$(sheet 'sh tests/one.sh' "$one" 'positive test' tests/one.sh '2 and 3 give 5')" 2>&1 | tr '\036' '#')
holds "a check failing beside them" "$said" "$(printf '#FAILED\nCOMMAND: the project'"'"'s own checks, all of them\n')"
said=$(sh workflow/run-tests.sh "" "" "" "" "" 2>&1 | tr '\036' '#')
is "the gate alone where no test is new" "$(printf '%s' "$said" | tr -cd '#' | wc -c):$(printf '%s' "$said" | sed -n 2p)" "1:COMMAND: the project's own checks, all of them"

run prove-change "$(printf 'COMMIT:\n%s\n\nKIND:\nchange\n\nWHAT:\nit adds' "$change")"
holds "a change the checks need" "$status$said" "0CAUGHT: without it the checks fail: it adds"
run apply "$(block src/more.sh '' ': more')"
run commit-edit change "src/more.sh: more"
run prove-change "$(printf 'COMMIT:\n%s\n\nKIND:\nchange\n\nWHAT:\nmore' "$said")"
holds "a change no check needs" "$status$said" "0NOT CAUGHT: every check passes without it: more"
run prove-change "$(printf 'COMMIT:\n%s\n\nKIND:\ntext\n\nWHAT:\nwords' "$one")"
holds "a text is passed over" "$status$said" "0PASSED OVER, for no check reads it: words"
run prove-change "$(printf 'COMMIT:\n(nothing had to change)\n\nKIND:\nchange\n\nWHAT:\nnone')"
holds "no commit is passed over" "$status$said" "0PASSED OVER, for it changed nothing: none"
run apply "$(block src/more.sh ': more' ': much more')"
run commit-edit change "src/more.sh: much more"
run prove-change "$(printf 'COMMIT:\n%s\n\nKIND:\nchange\n\nWHAT:\nfirst more' "$(g log --format=%H --grep 'src/more.sh: more')")"
holds "a change another stands on" "$status$said" "0NOT SHOWN: "

# An experiment
run experiment 'echo probe > probe_x; cat src/sum.sh | wc -l; exit 4'
is "a command run in the copy" "$status:$said" "4:1"
run experiment 'ls probe_x'
is "the next finds the copy as the first did" "$([ "$status" != 0 ] && echo gone)" gone
run experiment "git checkout -q --detach refs/agconflo/base && { cat src/sum.sh
}"
holds "the code before the change" "$said" '$1 - $2'
run experiment 'cat src/sum.sh'
holds "and the change again after it" "$said" '$1 + $2'
run experiment ""
is "no command" "$status:$said" "1:experiment: no command was found to run"
run tried
is "none is tried yet" "$status:$said" "0:"
run try "$(printf 'echo tried > probe_x\npwd\nexit 3')"
is "a command of several lines tried in the project" "$status:$said" "3:$work/project"
run try 'echo "$(ls probe_x 2> /dev/null)|"'
is "the next begins on the project as it stands" "$said" "|"
run tried
is "the one tried last is told word for word" "$said" 'echo "$(ls probe_x 2> /dev/null)|"'
run tried
is "and told once" "$status:$said" "0:"

# A defect older than the change, met by a test
run work older
is "none is noted yet" "$status:$said" "0:"
run note-older "nothing and nothing give nothing" "Nothing and nothing are refused."
run note-older "another" "A second one, with a \"quote\"."
run work older
is "each noted is an item" "$(printf '%s' "$said" | tr '\036' '#')" 'Nothing and nothing are refused.#A second one, with a "quote".#'
is "nothing is changed by it" "$(g status --porcelain)$(g show --format= --stat HEAD)" ""
said=$(renew="" sh workflow/run-tests.sh "$(sheet 'sh tests/one.sh' "$one" 'positive test' tests/one.sh '2 and 3 give 5')" \
  "$(sheet 'false' "$two" 'edge case test' tests/two.sh 'nothing and nothing give nothing')" "" "" "" 2>&1 | tr '\036' '#')
is "the test that met it is not run again" "$(printf '%s' "$said" | grep '^COMMAND')" "$(printf "COMMAND: sh tests/one.sh\nCOMMAND: the project's own checks, all of them")"
run note-older x ""
is "a defect without words is none" "$status" 2

# The work as a whole
generated=docs/runs; export generated
run work diff
holds "the work's changes" "$said" "tests/one.sh"
without "but what is generated" "$said" "docs/runs"
run work commits
holds "its commits by kind" "$said" "wip edge case test: nothing and nothing give nothing"
run work changes
holds "its changes of the code, each with its diff" "$said" 'wip change: src/sum.sh: `add_numbers` adds

diff --git a/src/sum.sh b/src/sum.sh'
holds "the next one after it" "$said" "wip change: src/more.sh: more"
without "and none of its tests" "$said" "wip edge case test"
run take-out "$two"
holds "a test later changed is left in" "$said" "left in, for it could not be taken out alone"
is "and nothing half done" "$(g status --porcelain)" ""
run take-out "$one"
is "a test taken out" "$said:$([ -f project/tests/one.sh ] && echo there)" "taken out: wip positive test: 2 and 3 give 5:"
# Three tests in one file, each added right after the one before, the last one changed since.
stood=$(g rev-parse HEAD)
printf 'start\n' > project/tests/all
run commit-edit change "tests/all: a file"
for word in first second third; do
  printf '%s() {\n  same\n}\n' "$word" >> project/tests/all
  run commit-edit "edge case test" "$word"
  eval "$word=\$said"
done
sed -i 's/^third() {$/third() { # so/' project/tests/all
run commit-edit fix third
run take-out "$second"
is "one between two others is taken out alone" "$said:$(tr '\n' ' ' < project/tests/all)" \
  "taken out: wip edge case test: second:start first() {   same } third() { # so   same } "
run take-out "$third"
is "one changed since is left in" "$said" "left in, for it could not be taken out alone: wip edge case test: third"
is "and nothing of it done" "$(g status --porcelain)$(grep -c 'CONFLICT\|<<<<' project/tests/all)" 0
g reset -q --hard "$stood"
run commit-on-the-plan "$(printf 'Add rather than subtract\n\nIt was wrong.')"
is "one commit on the plan's" "$status:$(g rev-list --count refs/agconflo/plan..HEAD):$said" "0:1:$(g rev-parse HEAD)"
message=$(g log -1 --format=%B)
is "its subject" "$(printf '%s\n' "$message" | head -n 1)" "Add rather than subtract"
holds "what was measured" "$message" "- 3 changes and 1 new test, 1 fix of a test, every check of the project passing."
holds "and proved, as each was found last" "$message" "- Taken out one by one, 1 change was caught by the checks, 1 could not be taken out alone."
is "the steps kept" "$(g log -1 --format=%s refs/agconflo/work)" "wip taken out: wip positive test: 2 and 3 give 5"
is "the content the same" "$(g diff refs/agconflo/work HEAD)" ""
run commit-on-the-plan x
is "a second time it is one commit still" "$(g rev-list --count refs/agconflo/plan..HEAD)" 1

# A second plan, made after work
g reset -q --hard refs/agconflo/work && planned=$(g rev-parse refs/agconflo/plan) && worked=$(g rev-parse HEAD)
work_is() { (sh workflow/work.sh diff && sh workflow/work.sh commits && sh workflow/work.sh older) 2>&1; }
before=$(work_is)
echo 'the second plan' > project/docs/plan.txt
(. workflow/plan-beside.sh && plan_commit g "Plan it")
is "it goes onto the first plan" "$?:$(g rev-parse refs/agconflo/plan~1):$(g log -1 --format=%s refs/agconflo/plan)" \
  "0:$planned:Plan it, a second attempt"
is "and holds that plan and nothing of the work" "$(g diff --name-only "$planned" refs/agconflo/plan)" docs/plan.txt
is "the work stands on where it was" "$(g rev-parse HEAD~1):$(cat project/docs/plan.txt)" "$worked:the second plan"
is "and is the work still" "$(work_is | grep -v ' wip plan: Plan it$')" "$before"
second=$(g rev-parse refs/agconflo/plan)
(. workflow/plan-beside.sh && plan_commit g "Plan it")
is "done again it stays" "$(g rev-parse refs/agconflo/plan):$(g rev-list --count "$worked"..HEAD)" "$second:1"
echo 'the third plan' > project/docs/plan.txt
(. workflow/plan-beside.sh && plan_commit g "Plan it")
is "a third goes onto the second" "$(g rev-parse refs/agconflo/plan~1):$(g show refs/agconflo/plan:docs/plan.txt)" "$second:the third plan"
is "and leaves the work as it is" "$(work_is | grep -v ' wip plan: Plan it$')" "$before"
second=$(g rev-parse refs/agconflo/plan)
run commit-on-the-plan "Add rightly"
is "the work is one commit on the last plan" "$status:$(g rev-parse HEAD~1):$(g show HEAD:docs/plan.txt)" "0:$second:the third plan"
is "with nothing of a plan in it" "$(g diff --name-only HEAD~1 HEAD | grep -c plan.txt)" 0

# A build kept from another copy at the same path
aged() { touch -d '2 hours ago' project/src/sum.sh project/README.md; touch -d '1 hour ago' "$work/built"; g update-index -q --refresh; }
newer='[ -z "$(find src README.md -type f ! -newer '"$work/built"')" ]'
for name in gate run-tests check experiment try; do
  aged
  case $name in
    gate | run-tests) gate="cd project && $newer" renew="cd project && $newer" run "$name" "" ;;
    check) build="cd project && $newer" run check ;;
    *) run "$name" "$newer" ;;
  esac
  is "$name finds every file newer than what was built before" "$status" 0
done
is "and no file changed by it" "$(g status --porcelain)" ""

# Why the change was wrong, written on the code the run started from
export issue=41 record_wrong_turn
head=$(g rev-parse HEAD) stands=$(g status --porcelain)
record_wrong_turn='echo the graph is full; exit 3'
run write-wrong-turn "It adds twice." "An edit."
is "what the project cannot write is not written" "$status:$said" "1:write-wrong-turn: why the change was wrong could not be written: the graph is full "
record_wrong_turn='echo WRONG_1'
run write-wrong-turn "It adds twice." "An edit."
is "nor is nothing" "$status:$said" "1:write-wrong-turn: the project's script wrote nothing"
is "no commit is made of either" "$(g rev-parse --verify --quiet refs/agconflo/wrong)" ""
record_wrong_turn='cp project/src/sum.sh project/docs/seen; printf "%s|%s\n" "$1" "$2" > project/docs/wrong; echo WRONG_1'
run write-wrong-turn "It adds twice." "An edit."
is "written it is told" "$status:$said" "$(printf '0:Record why the change for issue 41 was found wrong\n\nIt adds twice.\n\nWRONG_1')"
is "on the code the run started from" "$(g rev-parse refs/agconflo/wrong^)" "$(g rev-parse refs/agconflo/base)"
is "alone" "$(g diff --name-only refs/agconflo/base refs/agconflo/wrong | tr '\n' ' ')" "docs/seen docs/wrong "
is "with that code in sight" "$(g show refs/agconflo/wrong:docs/seen)" "$(g show refs/agconflo/base:src/sum.sh)"
without "and not the run's" "$(g show refs/agconflo/wrong:docs/seen)" "$(g show HEAD:src/sum.sh)"
is "as it was given" "$(g show refs/agconflo/wrong:docs/wrong)" "It adds twice.|An edit."
is "the clone as it was" "$(g rev-parse HEAD):$(g status --porcelain)" "$head:$stands"
was=$(g rev-parse refs/agconflo/wrong)
run write-wrong-turn "It adds thrice." "A plan."
is "written once in a run" "$status:$(g rev-parse refs/agconflo/wrong)" "0:$was"
holds "and told again" "$said" "It adds twice."
run write-wrong-turn "It adds twice." ""
is "nothing said is refused" "$status" 2
is "no file is left" "$(ls "$work/tmp")" ""

echo "$passed passed, $failed failed"
[ "$failed" = 0 ]

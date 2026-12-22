#!/bin/sh
# Run the workflow on its fixtures, a stand-in for the model answering as each scenario says (DEC_SCENARIOS_ANSWER_BY_QUESTION):
# sh scenarios.sh [--out DIR] [SCENARIO...], those named, or all and then what the runs took held to the board
# (DEC_RUNS_HELD_TO_THE_BOARD). Exit status: 0 each ended as it says and nothing is left out; 1 not, saying what; 2 cannot run.

set -u

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
cannot() { echo "scenarios.sh: $1" >&2; exit 2; }

# one NAME: a scenario's run in $out/NAME, and what it did otherwise than the scenario says on standard output.
one() {
  own=$(ls -d "$here"/fixtures/*/scenarios/"$1") at=$out/$1
  fixture=${own%/scenarios/*}
  mkdir -p "$at" && sh "$here/fixtures/lay-out.sh" "${fixture##*/}" "$at" || return 1
  [ ! -f "$own/gate-fails" ] || cp "$own/gate-fails" "$at/profile/"
  [ ! -f "$own/issue-taken" ] || cp "$own/issue-taken" "$at/profile/commands/"
  [ ! -d "$own/commands" ] || cp "$own/commands"/* "$at/profile/commands/"

  # The scenario's own answers to a question come before those every scenario shares.
  jq -s '.[0] as $all | .[1] as $own | $all + $own | with_entries(.key as $q | .value = ($own[$q] // []) + ($all[$q] // []))' \
    "$fixture/scenarios/base.json" "$own/model.json" > "$at/model.json" || return 1
  "$stub" model "$out/questions.json" "$at/model.json" "$at/asked.log" > "$at/address" 2> "$at/stub.err" &
  model=$!
  trap 'kill "$model" 2> /dev/null' EXIT
  until [ -s "$at/address" ]; do
    kill -0 "$model" 2> /dev/null || { cat "$at/stub.err"; return 1; }
    sleep 0.1
  done
  address=$(cat "$at/address")
  printf '[models]\nstub = { model = "openai::stub", endpoint = "%s", price = { input = 0, output = 0 }, context = 1048576 }\n\n[roles]\nworker = ["stub"]\n' \
    "$address" > "$at/models.toml"

  if [ -f "$own/answers" ]; then set -- --ask; exec < "$own/answers"; else set --; exec < /dev/null; fi
  # One to be paused is asked to once the file it names is there.
  if [ -f "$own/paused" ]; then
    (until [ -e "$at/$(cat "$own/paused")" ]; do sleep 0.1; done; sh "$here/run.sh" --pause "$at/run") > "$at/paused.txt" 2>&1 &
    pausing=$!
  fi
  sh "$here/run.sh" --issue 7 --project "$at/source" --profile "$at/profile" --out "$at/run" --models "$at/models.toml" \
    --agconflo "$agconflo" "$@" > "$at/said.txt" 2>&1
  status=$?
  # And then gone on with.
  if [ -f "$own/paused" ]; then
    kill "$pausing" 2> /dev/null
    [ "$status" = 11 ] || { echo "it ended with $status and was not paused: $(cat "$at/paused.txt")"; return; }
    sh "$here/run.sh" --resume "$at/run" >> "$at/said.txt" 2>&1
    status=$?
  fi
  got="$status $(sed -n '/^\[/q; s/^ending = "\(.*\)"$/\1/p' "$at/run/run.toml" 2> /dev/null)"
  [ "$got" = "$(cat "$own/ends")" ] ||
    { echo "it ended with '$got', not '$(cat "$own/ends")'"; tail -n 4 "$at/said.txt"; grep -m 3 'NO ANSWER' "$at/asked.log"; return; }
  # A draft is told why its run ended early, and told once.
  asked=$(ls "$at/run/work/project/.git/said" 2> /dev/null)
  case $status:$asked in 0:*) told=0 ;; *:*opened-*) told=1 ;; *) told=0 ;; esac
  [ "$(echo "$asked" | grep -c '^comment-')" = "$told" ] || echo "its draft was not told as it should be: $(echo $asked)"
  curl -s "${address%v1/}left" > "$at/left"
  jq -r 'to_entries[] | .key as $q | range(1; 1 + (.value | length)) | "\($q) \(.)"' "$own/model.json" | sort > "$at/own"
  sort "$at/left" | comm -12 - "$at/own" | sed 's/^/its own answer was never asked for: /'
}
if [ "${1:-}" = --one ]; then
  one "$2" > "$out/$2.txt" 2>&1
  [ -s "$out/$2.txt" ] || { echo "ok $2"; exit 0; }
  printf 'FAILED %s\n%s\n' "$2" "$(sed 's/^/    /' "$out/$2.txt")"
  exit 1
fi

out=""
[ "${1:-}" != --out ] || { out=${2:?}; shift 2; mkdir -p "$out" && out=$(cd "$out" && pwd) || cannot "$out cannot be made"; }
[ -n "$out" ] || { out=$(mktemp -d "${TMPDIR:-/tmp}/agconflo-scenarios.XXXXXX") || exit 2; trap 'rm -rf "$out"' EXIT; }
for needed in jq curl git docker; do command -v "$needed" > /dev/null || cannot "it needs $needed on this machine"; done
UBC=$root/tools/ubc
[ -x "$UBC" ] || UBC=$UBC.exe
cargo build --quiet --manifest-path "$root/Cargo.toml" -p agconflo-cli -p workflow-stub -p board-check || cannot "its programs could not be built"
built=${CARGO_TARGET_DIR:-$root/target}/debug
agconflo=$built/agconflo stub=$built/workflow-stub
"$UBC" query cypher --project "$root/docs" --strict --format json \
  'MATCH (q:question) RETURN q.id AS id, q.content AS content' > "$out/questions.json" || cannot "the graph gives no questions"

all=no
# The one taking longest first.
[ $# -gt 0 ] || { all=yes; set -- whole $(cd "$here/fixtures" && ls -d */scenarios/*/ | sed 's|^.*/scenarios/||; s|/$||' | grep -vx whole); }
for name in "$@"; do
  [ -f "$(ls -d "$here"/fixtures/*/scenarios/"$name" 2> /dev/null)/ends" ] || cannot "there is no one scenario $name"
  [ ! -e "$out/$name" ] || cannot "$out holds a run of $name already"
done
AGCONFLO_TOOLS_IMAGE=${AGCONFLO_TOOLS_IMAGE:-$(cat "$here/.local/image-$(docker info --format '{{.ID}}' 2> /dev/null)" 2> /dev/null)}
[ -n "$AGCONFLO_TOOLS_IMAGE" ] || cannot "there is no tool image for this Docker daemon yet; run sh workflows/agconflo-workflow/prepare.sh first"
export out agconflo stub AGCONFLO_TOOLS_IMAGE
printf '%s\n' "$@" | xargs -P "${AGCONFLO_SCENARIOS_AT_ONCE:-4}" -n 1 sh "$here/scenarios.sh" --one || exit 1
[ "$all" = yes ] || exit 0

sh "$root/scripts/board-needs.sh" > "$out/needs.json" || cannot "the graph gives no needs of the board"
sh "$here/run.sh" --structure --profile "$here/fixtures/rotate/profile" --agconflo "$agconflo" > "$out/structure.json" || exit 2
"$built/board-check" taken "$out/needs.json" "$out/structure.json" "$out"/*/run/run.toml || exit 1
echo "scenarios.sh: $# runs ended as they say, and together took every step, arrow and text of the board"

#!/bin/sh
# Prove the commands of this folder against stubs of GitHub's API, the web and SearXNG, each run as a tool step of the
# engine runs one, in containers of the tools' image without a network of the machine's (WORKFLOW_AGCONFLO).
# Usage: sh test.sh [WORD...]: the cases whose names hold a WORD, or all; exit 0 all pass, 1 one fails, 2 cannot run.

# The stubs are crates/workflow-stub, built in that image, or the binary $AGCONFLO_WORKFLOW_STUB names.

set -u

here=$(cd "$(dirname "$0")" && pwd)
daemon=$(docker info --format '{{.ID}}' 2> /dev/null) && [ -n "$daemon" ] || { echo "test.sh: Docker cannot be reached" >&2; exit 2; }
image=${AGCONFLO_TOOLS_IMAGE:-$(cat "$here/../.local/image-$daemon" 2> /dev/null)}
[ -n "$image" ] || { echo "test.sh: no tool image for this Docker daemon yet; run sh workflows/agconflo-workflow/prepare.sh first" >&2; exit 2; }
for needed in git jq; do command -v $needed > /dev/null || { echo "test.sh: it needs $needed on this machine" >&2; exit 2; }; done

run=agconflo-commands-$$
user=$(id -u):$(id -g)
top=$(mktemp -d "${TMPDIR:-/tmp}/agconflo-commands.XXXXXX") || exit 2
finish() {
  docker rm -f "$run-tools" "$run-stub" > /dev/null 2>&1
  docker network rm "$run-public" "$run-private" > /dev/null 2>&1
  rm -rf "$top"
}
trap finish EXIT
trap 'exit 2' HUP INT TERM PIPE
cannot() { echo "test.sh: $1" >&2; exit 2; }

stub=${AGCONFLO_WORKFLOW_STUB:-}
if [ -z "$stub" ]; then
  cache=${AGCONFLO_WORKFLOW_CACHE:-$HOME/.cache/agconflo-workflow}
  [ -d "$cache/cargo" ] || cannot "$cache holds no crates to build the stubs from; run sh workflows/agconflo-workflow/prepare.sh first"
  docker run --rm --pull never --network none -u "$user" -e HOME=/tmp -v "$(cd "$here/../../.." && pwd):/src:ro" \
    -v "$cache:/work/cache" -w /src "$image" cargo build -q --locked -p workflow-stub || cannot "the stubs could not be built"
  stub=$cache/target/debug/workflow-stub
fi

# --- what the cases run against -----------------------------------------------------------

mkdir -p "$top/project" "$top/stub" "$top/keys" "$top/answers" "$top/bin"
docker run --rm --pull never --network none -u "$user" -e HOME=/tmp -v "$top:/t" -v "$here/test:/test:ro" "$image" \
  sh /test/seed.sh > "$top/seed.txt" 2>&1 || cannot "the stubs could not be given what they hold: $(tail -n 5 "$top/seed.txt")"

# A network cut off from the real one whose addresses are of a public range, and one of private addresses.
subnet=33.$(($$ % 200 + 20)).$(($$ / 200 % 250))
docker network create --internal --subnet "$subnet.0/24" "$run-public" > /dev/null &&
  docker network create --internal "$run-private" > /dev/null || cannot "the networks could not be made"
docker run -d --init --pull never --name "$run-stub" --network "$run-public" --ip "$subnet.10" -u "$user" --cap-drop ALL \
  -v "$top/stub:/stub" -v "$stub:/workflow-stub:ro" "$image" \
  sh -c '/workflow-stub web /stub & exec /workflow-stub github /stub' > /dev/null &&
  docker network connect "$run-private" "$run-stub" || cannot "the stubs could not be started"
private=$(docker inspect "$run-stub" --format "{{(index .NetworkSettings.Networks \"$run-private\").IPAddress}}")

# The tools' container, as the engine makes one: read-only, no capabilities, its folders and its secret mounted.
docker run -d --init --pull never --name "$run-tools" --network "$run-public" --read-only --tmpfs /tmp:mode=1777,size=268435456 \
  --cap-drop ALL --security-opt no-new-privileges --workdir /work \
  --add-host "api.github.com=$subnet.10" --add-host "page.test=$subnet.10" --add-host "inner.test=$private" \
  --add-host "mixed.test=11.0.0.1" --add-host "mixed.test=$private" --add-host "nobody.test=$subnet.99" \
  -v "$top/project:/work/project" -v "$here:/work/workflow:ro" -v "$top/keys:/run/secrets:ro" \
  -v "$top/bin:/work/bin:ro" -v "$top/stub/ca.pem:/ca.pem:ro" "$image" sleep infinity > /dev/null &&
  docker network connect "$run-private" "$run-tools" || cannot "the tools' container could not be started"
tries=0
until docker exec "$run-tools" sh -c 'curl -s -o /dev/null --cacert /ca.pem https://api.github.com/ && curl -s -o /dev/null http://page.test/'; do
  tries=$((tries + 1))
  [ "$tries" -lt 50 ] || cannot "the stubs do not answer: $(docker logs "$run-stub" 2>&1 | tail -n 5)"
  sleep 0.2
done

# --- what a case is written with ----------------------------------------------------------

issue=1
# run COMMAND ARGUMENT...: the command as a tool step runs it; its status in $status, what it printed in $out. The
# settings are the case's own where it sets one.
run() {
  name=$1
  shift
  out=$(docker exec -u "$user" -w /work -e HOME=/tmp -e SSL_CERT_FILE="${ca-/ca.pem}" -e "issue=$issue" \
    -e "branch=${branch-workflow/issue-$issue}" -e "repository=${repository-owner/project}" -e "tracker=${tracker-owner/tracker}" \
    -e "base_branch=${base_branch-main}" -e "github_client=${github_client-Iv1.stub}" -e "github_installation=77" \
    -e "search_url=${search_url-http://page.test:8080}" "$run-tools" \
    sh -c "${before:-}sh workflow/$name.sh \"\$@\"" sh "$@" 2>&1)
  status=$?
}
# is STATUS TEXT...: the last command ended so, and what it printed holds each TEXT.
is() {
  [ "$status" = "$1" ] || wrong "exit status $status, not $1"
  shift
  for text in "$@"; do case $out in *"$text"*) ;; *) wrong "nothing says: $text" ;; esac; done
}
# lacks TEXT...: what the last command printed holds none of them.
lacks() { for text in "$@"; do case $out in *"$text"*) wrong "it says: $text" ;; esac; done; }
# same WHAT GOT WANTED
same() { [ "$2" = "$3" ] || wrong "$1 is '$2', not '$3'"; }
wrong() { echo "    $1"; failed=yes; }

tool() { docker exec -u "$user" -w /work -e HOME=/tmp "$run-tools" "$@"; }
# state FILTER: what the stub of GitHub holds now; sent PATTERN: how many requests since the case began match;
# body PATTERN FILTER: of what the first of them sent.
state() { jq -r "$1" "$top/stub/state.json"; }
sent() { grep -c "\"call\":\"$1" "$top/stub/requests.log"; }
body() { grep "\"call\":\"$1" "$top/stub/requests.log" | head -n 1 | jq -r "$2"; }
# faults JSON: what the stub answers wrongly from now on, a list of faults, each "on" a method, a part of the path,
# its end where it ends in $, and a text of the body.
faults() { printf '%s' "$1" > "$top/stub/faults.new" && mv "$top/stub/faults.new" "$top/stub/faults.json"; }
# git_p: git in the clone, with none of this machine's settings.
git_p() { GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null git -C "$top/project" -c user.name=t -c user.email=t@t.invalid "$@"; }
rs=$(printf '\036')

. "$here/test/github_cases.sh"
. "$here/test/web_cases.sh"

# --- the cases ----------------------------------------------------------------------------

names=$(sed -n 's/^\(case_[a-z_0-9]*\)() {.*/\1/p' "$here/test/github_cases.sh" "$here/test/web_cases.sh")
[ $# -eq 0 ] || names=$(for word in "$@"; do printf '%s\n' "$names" | grep -- "$word"; done | sort -u)
[ -n "$names" ] || cannot "no case is named so"

# one CASE: runs it in a shell of its own; what it says goes to answers/CASE, with a last line of ok or FAILED.
one() {
  (
    failed=no
    "$1"
    [ "$failed" = no ] && echo ok || { printf '    status %s, printed:\n%s\n' "$status" "$out" | head -c 3000; echo; echo FAILED; }
  ) > "$top/answers/$1" 2>&1
}
from=$(date +%s)
# The slow ones wait beside the others; they read nothing the others change.
for name in $names; do case $name in *_slow) one "$name" & ;; esac; done
# The two that wait for an answer of GitHub's have asked for it before the others' log begins.
waiting=$(printf '%s\n' "$names" | grep -c 'answer_late_slow$') tries=0
until [ "$(cat "$top/stub/requests.log" 2> /dev/null | grep -vc 'access_tokens\|"GET /"')" -ge "$waiting" ]; do
  tries=$((tries + 1))
  [ "$tries" -lt 200 ] || cannot "the slow cases never asked the stub"
  sleep 0.1
done
# chain FILE LOG: the other cases of FILE one after the other, each with an empty LOG.
chain() {
  for name in $(sed -n 's/^\(case_[a-z_0-9]*\)() {.*/\1/p' "$here/test/$1"); do
    case $name in *_slow) continue ;; esac
    printf '%s\n' "$names" | grep -qx "$name" || continue
    issue=$((issue + 1))
    : > "$top/stub/$2"
    [ "$2" = web.log ] || faults '[]'
    one "$name"
  done
}
chain web_cases.sh web.log &
chain github_cases.sh requests.log
wait

passes=0 fails=0
for name in $names; do
  if [ "$(tail -n 1 "$top/answers/$name")" = ok ]; then
    passes=$((passes + 1))
  else
    fails=$((fails + 1))
    echo "FAILED ${name#case_}"
    sed '$d' "$top/answers/$name"
  fi
done
echo "test.sh: $passes passed, $fails failed, in $(($(date +%s) - from)) s"
[ "$fails" -eq 0 ]

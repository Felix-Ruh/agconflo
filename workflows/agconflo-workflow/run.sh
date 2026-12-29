#!/bin/sh
# Work one issue in a clone of the project, in one run of the workflow (WORKFLOW_AGCONFLO): sh run.sh --issue N --project DIR
# --profile FOLDER [--out DIR] [--base REV] [--into BRANCH] [--models FILE] [--agconflo BINARY] [--ask] [--privileged-engine];
# or --gate in place of --issue N; or --pause OUT; or --resume OUT [--ask]; or --structure --profile FOLDER.

set -u

here=$(cd "$(dirname "$0")" && pwd)
issue="" project="" profile="" out="" base="" into="" models="" agconflo="" privileged=false gate_only=false resume="" pause="" ask=false
structure=false
refuse() { echo "run.sh: $1" >&2; exit 2; }

while [ $# -gt 0 ]; do
  case $1 in
    --privileged-engine) privileged=true; shift; continue ;;
    --gate) gate_only=true; shift; continue ;;
    --ask) ask=true; shift; continue ;;
    --structure) structure=true; shift; continue ;;
    --issue | --project | --profile | --out | --base | --into | --models | --agconflo | --pause | --resume) ;;
    *) refuse "unknown argument: $1" ;;
  esac
  [ $# -ge 2 ] || refuse "$1 needs a value"
  case $1 in
    --issue) issue=$2 ;;
    --project) project=$2 ;;
    --profile) profile=$2 ;;
    --out) out=$2 ;;
    --base) base=$2 ;;
    --into) into=$2 ;;
    --models) models=$2 ;;
    --agconflo) agconflo=$2 ;;
    --pause) pause=$2 ;;
    --resume) resume=$2 ;;
  esac
  shift 2
done

say() { printf '%s  %s\n' "$(date '+%F %T')" "$*" | tee -a "$out/journal.txt" >&2; }

# --- a run already prepared ------------------------------------------------------------------

# in_image FOLDERS COMMAND [VALUE...]: a command of the workflow in the tool image as its GitHub steps run.
in_image() {
  mounted=$1 asked=$2
  shift 2
  # shellcheck disable=SC2086
  docker run --rm --pull never --user "$(id -u):$(id -g)" -e HOME=/tmp -w /work $mounted --env-file "$out/github.env" \
    ${proxy:+-e HTTPS_PROXY="$proxy" -e https_proxy="$proxy" -e HTTP_PROXY="$proxy" -e http_proxy="$proxy"} \
    "$IMAGE" sh -c "$asked" workflow "$@"
}

# opened: whether the run opened a pull request of its own; the issue may have one that is another run's.
opened() {
  awk '/^instance = /{ at = ($0 == "instance = \"open_the_pr\"") } at && /^output = /{ made = 1 } END { exit !made }' "$out/run.toml" 2> /dev/null
}

# told STATUS TEXT: the draft of a run that ended early is told why (DEC_ISSUE_WORKFLOW_LEAVES_A_FAILED_DRAFT).
told() {
  text="The run stopped before marking this ready for review: $2 (exit status $1).

Its record stays on the machine that ran it."
  in_image "-v $out/work/project:/work/project -v $out/workflow/commands:/work/workflow:ro -v $ACCOUNT/app.pem:/run/secrets/github:ro" \
    'sh workflow/comment.sh "$1"' "$text" > "$out/comment.txt" 2>&1 ||
    say "the pull request could not be told: $(tail -n 1 "$out/comment.txt")"
}

# cache_of_its_own: the run's folder for what its tools keep, made from the profile's CACHE, never that one itself: another
# run on the same project would build over what this one builds (DEC_RUN_BUILDS_IN_A_CACHE_OF_ITS_OWN).
cache_of_its_own() {
  mkdir -p "$out/cache/cargo" "$out/cache/target" || refuse "$out/cache cannot be made"
  [ -n "${CACHE:-}" ] && [ -d "$CACHE" ] || return 0
  # Whole where the file system copies without writing, else without what was built, which is large.
  if cp --reflink=always "$out/models.toml" "$out/cache/.copied" 2> /dev/null &&
    [ "$(stat -c %d "$CACHE" 2> /dev/null)" = "$(stat -c %d "$out" 2> /dev/null)" ]; then
    cp -a --reflink=always "$CACHE/." "$out/cache/"
  elif [ -d "$CACHE/cargo" ]; then
    cp -a "$CACHE/cargo/." "$out/cache/cargo/"
  fi || refuse "$CACHE cannot be copied into $out/cache"
  rm -f "$out/cache/.copied"
}

finish() {
  say "finished: $2 (exit status $1)"
  # One that agconflo stopped may be resumed and builds on; the others are done with it.
  [ "$1" = 1 ] || rm -rf "${out:?}/cache"
  [ "$1" = 0 ] || ! opened || told "$1" "$2"
  exit "$1"
}

# reason: why agconflo stopped last, on one line: what it said, without a script's trace of calls.
reason() {
  awk '/^agconflo: /{ said = ""; traced = 0 } /^stack traceback:/{ traced = 1 } !traced { said = said (said == "" ? "" : " ") $0 }
    END { sub(/^agconflo: /, "", said); print substr(said, 1, 800) }' "$out/said.txt"
}

# worked: the run goes on until it ends; one stopped by a step's failure is resumed, that step begun anew where it failed on
# its model's answers (DEC_LAUNCHER_BEGINS_A_FAILED_STEP_ANEW), until the same failure comes twice in a row.
worked() {
  how=$1 before=""
  flag=""
  [ "$ask" = false ] || flag=--answers-from-stdin
  while :; do
    if [ "$how" = run ]; then
      set -- run "$out/workflow/manifest.toml" --record "$out/run.toml"
      for rules in "$out"/rules/*; do set -- "$@" --global-file "$(basename "$rules" .txt)" "$rules"; done
    else
      set -- resume "$out/workflow/manifest.toml" --record "$out/run.toml"
      [ -z "$before" ] || set -- "$@" --anew
    fi
    # shellcheck disable=SC2086
    "$agconflo" "$@" --models "$out/models.toml" --grants "$out/work/grants.toml" $flag > "$out/result.txt" 2> "$out/said.txt"
    status=$?
    cat "$out/said.txt" >> "$out/said-all.txt"
    [ "$status" = 5 ] || return "$status"
    why=$(reason)
    say "a step failed: $why"
    # The resume would take back a pause asked for while that step was performed.
    [ ! -e "$out/run.toml.pause" ] || { say "the run is paused before that step, as was asked; --resume $out performs it again"; exit 11; }
    [ "$why" != "$before" ] || return 5
    before=$why how=resume
  done
}

# ended: the run's ending as this script's status (DEC_ENDING_AS_THE_LAUNCHERS_STATUS).
ended() {
  ending=$(sed -n 's/^ending = "\(.*\)"$/\1/p' "$out/run.toml" | head -n 1)
  case $ending in
    committed) finish 0 "the work is committed and its pull request ready" ;;
    not_shown) finish 3 "what the issue says is the case could not be shown" ;;
    gate_fails) finish 4 "the project's checks fail before any change" ;;
    no_edit_passed) finish 5 "an edit could not be made so that the project builds" ;;
    final_gate_fails) finish 6 "the project's checks fail on the finished work" ;;
    requirement_stands) finish 7 "a requirement would have to change that its parents do not let change" ;;
    nothing_to_change) finish 8 "the issue asks for nothing the project does not do" ;;
    change_is_wrong) finish 9 "the change was found wrong; why is recorded in a pull request of its own" ;;
    *) finish 1 "the run ended at '$ending', which this script does not know" ;;
  esac
}

go_on() {
  worked "$1"
  status=$?
  case $status in
    0) ended ;;
    3) say "the run awaits an answer; resume it with --resume $out --ask"; exit 10 ;;
    9) say "$(reason); --resume $out does that"; exit 11 ;;
    *) finish 1 "agconflo stopped with status $status: $(reason)" ;;
  esac
}

# A run going on asked to finish the step it performs and begin no other (DEC_LAUNCHER_PAUSES_A_RUN).
if [ -n "$pause" ]; then
  out=$(cd "$pause" 2> /dev/null && pwd) && [ -f "$out/run.env" ] || refuse "$pause is no run's folder"
  # shellcheck disable=SC1091
  . "$out/run.env"
  exec "$agconflo" pause "$out/run.toml"
fi

if [ -n "$resume" ]; then
  out=$(cd "$resume" 2> /dev/null && pwd) && [ -f "$out/run.env" ] || refuse "$resume is no run's folder"
  # shellcheck disable=SC1091
  . "$out/run.env"
  [ -d "$out/cache" ] || cache_of_its_own
  if [ -n "$SEARCHED" ]; then sh "$here/search/start.sh" > /dev/null || refuse "the search service could not be started"; fi
  say "resumed"
  [ -f "$out/run.toml" ] && go_on resume || go_on run
fi

# --- a new run -------------------------------------------------------------------------------

[ -n "$profile" ] || refuse "--profile is required"
if [ "$structure" = false ]; then
  [ -n "$project" ] || refuse "--project is required"
  git -C "$project" rev-parse --git-dir > /dev/null 2>&1 || refuse "$project is not a git repository"
  [ "$gate_only" = true ] || [ -n "$issue" ] || refuse "--issue is required"
fi
case $issue in *[!0-9]*) refuse "--issue takes an issue's number, not $issue" ;; esac
[ "${AGCONFLO_DAEMON_CONFINED:-}" = true ] && privileged=true
[ -f "$profile/profile.sh" ] || refuse "$profile holds no profile.sh"
[ -z "$out" ] || [ ! -e "$out" ] || refuse "$out exists already; a run gets a folder of its own"
models=${models:-$here/models.toml}
[ -f "$models" ] || refuse "there are no models at $models"
agconflo=${agconflo:-$here/../../target/debug/agconflo}
[ -x "$agconflo" ] || refuse "no agconflo binary at $agconflo (cargo build, or --agconflo)"

IMAGE="" CACHE="" STEP_SECONDS=600 HOSTS="" COPY="" ORIGIN="" ENGINE="" ENGINE_IMAGES="" ENGINE_STORAGE="" SEARCH=true
TRACKER="" REPOSITORY="" BASE_BRANCH="" ACCOUNT="" ACTIVITIES="" RULES=""
SETTINGS="BUILD TEST_BUILDS ALL_TESTS GATE RENEW GENERATED GRAPH GRAPH_FILES GRAPH_CHECK GRAPH_KEPT GRAPH_STATUS IMPACT MARKERS_IN REQUIREMENTS_AMONG
PLACE_OF NEED_TEXT NEEDS_NAMING KEPT_OR_TEST NEEDS_LACKING RULES_OF_THE_CHANGE DECISIONS_OF_THE_CHANGE UNMARKED RECORD_EVIDENCE RECORD_WRONG_TURN RECORD_OF_A_DECISION RECORD_OF_A_CHANGE
RECORD_OF_A_SUCCESSOR SUPERSEDE RECORDED_HERE FORM_OF_AN_ISSUE"
for key in $SETTINGS; do eval "$key=''"; done
profile_dir=$(cd "$profile" && pwd)
# shellcheck disable=SC1091
. "$profile_dir/profile.sh"
BASE_BRANCH=${into:-$BASE_BRANCH}
for key in IMAGE BUILD GATE ACTIVITIES RULES FORM_OF_AN_ISSUE RECORD_WRONG_TURN; do
  eval "value=\$$key"
  [ -n "$value" ] || refuse "the profile does not set $key"
done
if [ "$gate_only" = false ] && [ "$structure" = false ]; then
  for key in TRACKER REPOSITORY BASE_BRANCH ACCOUNT; do
    eval "value=\$$key"
    [ -n "$value" ] || refuse "a run on an issue opens a pull request, and the profile does not set $key"
  done
  [ -r "$ACCOUNT/app.env" ] && [ -r "$ACCOUNT/app.pem" ] || refuse "the files of the app a run acts as are not in $ACCOUNT"
fi
# A setting is a literal text of the grants, which holds no three single quotes and drops a first line end.
for key in $SETTINGS; do
  eval "value=\$$key"
  case $value in *"'''"*) refuse "the profile's $key holds three single quotes, which a setting cannot hold" ;; esac
  case $value in "
"*) refuse "the profile's $key begins with a line end, which a setting drops" ;; esac
done

# laid_out: the workflow and the profile as this run uses them, whatever becomes of the checkout; a profile's own
# commands take the place of the workflow's of the same name.
laid_out() {
  mkdir -p "$out/workflow" "$out/profile" && (cd "$here" && tar -cf - --exclude=./.local .) | tar -xf - -C "$out/workflow" &&
    cp -R "$profile_dir/." "$out/profile/" && cp "$models" "$out/models.toml" || refuse "the workflow could not be copied into $out"
  [ ! -d "$out/profile/commands" ] || cp "$out/profile/commands"/* "$out/workflow/commands/" || refuse "the profile's commands could not be copied"
}

# grants: what the run's tools may touch at most; each tool narrows it (DEC_TOOL_NAMES_ITS_FOLDERS).
grants() {
  printf 'image = "%s"\nactions = ["run"]\nnetwork = true\n' "$IMAGE"
  [ -z "$proxy" ] || printf 'proxy = "%s"\n' "$proxy"
  printf '\n[folders.project]\npath = "project"\nwritable = true\n\n[folders.workflow]\npath = "../workflow/commands"\n\n[folders.profile]\npath = "../profile"\n'
  [ ! -d "$out/cache" ] || printf '\n[folders.cache]\npath = "../cache"\nwritable = true\n'
  if [ -n "$hosts" ]; then
    printf '\n[hosts]\n'
    for pair in $hosts; do printf '"%s" = "%s"\n' "${pair%%=*}" "${pair#*=}"; done
  fi
  printf '\n[settings]\n'
  for key in $SETTINGS; do
    eval "value=\$$key"
    printf "%s = '''%s'''\n" "$(printf %s "$key" | tr 'A-Z' 'a-z')" "$value"
  done
  printf 'issue = "%s"\ntracker = "%s"\nrepository = "%s"\nbase_branch = "%s"\nbranch = "%s"\n' \
    "$issue" "$TRACKER" "$REPOSITORY" "$BASE_BRANCH" "$branch"
  printf 'github_client = "%s"\ngithub_installation = "%s"\nsearch_url = "%s"\n' "${CLIENT_ID:-}" "${INSTALLATION_ID:-}" "$searched"
  [ -z "$ACCOUNT" ] || printf '\n[secrets]\ngithub = "%s"\n' "$ACCOUNT/app.pem"
  printf '\n[limits]\nseconds = %s\noutput = 500000\ntmp = 2147483648\n' "$STEP_SECONDS"
  [ -n "$ENGINE" ] || return 0
  printf '\n[docker]\nimage = "%s"\n%s\nimages = [' "$ENGINE" "$confinement"
  apart=""
  for loaded in $ENGINE_IMAGES; do
    printf '%s"%s"' "$apart" "$loaded"
    apart=", "
  done
  printf ']\n'
  [ -z "$ENGINE_STORAGE" ] || printf 'storage = "%s"\n' "$ENGINE_STORAGE"
}

# The structure alone: what a run's grants would let through, with no project, no key and no engine of the steps'
# (DEC_STRUCTURE_PRINTED_BY_THE_LAUNCHER).
if [ "$structure" = true ]; then
  out=$(mktemp -d "${TMPDIR:-/tmp}/agconflo-structure.XXXXXX") || refuse "no folder can be made for it"
  trap 'rm -rf "$out"' EXIT
  mkdir -p "$out/work/project" "$out/account" && echo "no key" > "$out/account/app.pem" || refuse "$out cannot be written"
  ACCOUNT=$out/account CACHE="" ENGINE="" proxy="" hosts="" searched="" branch="workflow/issue-$issue"
  laid_out
  grants > "$out/work/grants.toml"
  "$agconflo" check --structure "$out/workflow/manifest.toml" --models "$out/models.toml" --grants "$out/work/grants.toml" 2> "$out/said.txt" ||
    refuse "the workflow would be refused: $(cat "$out/said.txt")"
  exit 0
fi

# How a step reaches out: through the caller's proxy, and each of HOSTS as it resolves here.
proxy=${HTTPS_PROXY:-${https_proxy:-${HTTP_PROXY:-${http_proxy:-}}}}
hosts=""
if [ -n "$proxy" ]; then
  for name in $HOSTS; do
    address=$(getent hosts "$name" | awk '{ print $1; exit }')
    [ -n "$address" ] || refuse "the profile's host $name cannot be resolved here"
    hosts="$hosts $name=$address"
  done
fi

# What confines the steps' Docker engine: sysbox-runc where the daemon has it, else the caller's word.
confinement=""
if [ -n "$ENGINE" ]; then
  if docker info --format ' {{range $name, $_ := .Runtimes}}{{$name}} {{end}}' 2> /dev/null | grep -q ' sysbox-runc '; then
    confinement='runtime = "sysbox-runc"'
  elif [ "$privileged" = true ]; then
    confinement='privileged = true'
  else
    refuse "the profile gives tool steps a Docker engine, and this Docker daemon has no sysbox-runc to confine it; where the daemon is itself confined, as dsh's is, say so with --privileged-engine or AGCONFLO_DAEMON_CONFINED=true"
  fi
fi

if [ -n "$out" ]; then
  mkdir -p "$out" && out=$(cd "$out" && pwd) || refuse "$out cannot be made"
else
  out=$(mktemp -d "${TMPDIR:-/tmp}/agconflo-run.XXXXXX") || refuse "no run folder can be made"
fi
# The steps' containers write the run folder, so the Docker daemon must see it as this shell does.
docker run --rm --pull never --network none --user "$(id -u):$(id -g)" -v "$out:/o" --entrypoint sh "$IMAGE" \
  -c 'echo seen > /o/.daemon-probe' > /dev/null 2>&1
if [ "$(cat "$out/.daemon-probe" 2> /dev/null)" != seen ]; then
  rm -f "$out/.daemon-probe"
  rmdir "$out" 2> /dev/null
  refuse "the Docker daemon cannot write $out as this shell sees it; leave --out out for a new folder under ${TMPDIR:-/tmp}, or name one the daemon shares"
fi
rm -f "$out/.daemon-probe"
mkdir -p "$out/work" "$out/rules" "$out/workflow"

# The clone the work is done in, with refs/agconflo/base where it starts (DEC_NEED_NODES_GUARD_WHAT_STOOD).
clone=$out/work/project
git clone -q --no-hardlinks "$project" "$clone" || refuse "$project cannot be cloned"
[ -n "$base" ] || base=$(git -C "$project" rev-parse HEAD)
git -C "$clone" -c core.hooksPath=/dev/null checkout -q -b agconflo/work "$base" || refuse "there is no commit $base"
base=$(git -C "$clone" rev-parse HEAD)
git -C "$clone" update-ref refs/agconflo/base "$base"
[ -z "$ORIGIN" ] || git -C "$clone" remote set-url origin "$ORIGIN"
for file in $COPY; do
  mkdir -p "$clone/$(dirname "$file")" && cp -p "$project/$file" "$clone/$file" ||
    refuse "the profile's file $file cannot be copied from $project"
done

laid_out
cache_of_its_own

searched=""
if [ "$gate_only" = false ]; then
  [ "$SEARCH" = false ] || searched=$(sh "$here/search/start.sh") || refuse "the search service could not be started"
  # shellcheck disable=SC1091
  . "$ACCOUNT/app.env"
fi
branch="workflow/issue-$issue"

grants > "$out/work/grants.toml"
printf 'issue=%s\ntracker=%s\nrepository=%s\nbase_branch=%s\nbranch=%s\ngithub_client=%s\ngithub_installation=%s\n' \
  "$issue" "$TRACKER" "$REPOSITORY" "$BASE_BRANCH" "$branch" "${CLIENT_ID:-}" "${INSTALLATION_ID:-}" > "$out/github.env"
printf "agconflo='%s'\nIMAGE='%s'\nCACHE='%s'\nACCOUNT='%s'\nSEARCHED='%s'\nproxy='%s'\nissue='%s'\n" \
  "$agconflo" "$IMAGE" "$CACHE" "$ACCOUNT" "$searched" "$proxy" "$issue" > "$out/run.env"

say "a run on issue ${issue:-(none)}, base $base, in $out"
shown="-v $clone:/work/project -v $out/profile:/work/profile:ro -v $out/workflow/commands:/work/workflow:ro"
if [ "$gate_only" = true ]; then
  in_image "$shown -v $out/cache:/work/cache -e gate" 'sh workflow/gate.sh' > "$out/gate.txt" 2>&1
  status=$?
  [ "$status" = 0 ] || finish 4 "the project's checks do not pass (exit status $status); see $out/gate.txt"
  finish 0 "the project's checks pass"
fi

in_image "-v $out/workflow/commands:/work/workflow:ro -v $ACCOUNT/app.pem:/run/secrets/github:ro" 'sh workflow/issue-free.sh' > "$out/free.txt" 2>&1 ||
  refuse "$(tail -n 1 "$out/free.txt")"

# The rules each step is given, by its activity, as they stand in the clone.
for activity in $ACTIVITIES; do
  in_image "$shown" "$RULES" "ACT_$(printf %s "$activity" | tr 'a-z' 'A-Z')" > "$out/rules/rules_$activity.txt" 2>> "$out/rules.err" &
done
wait
for activity in $ACTIVITIES; do
  [ -s "$out/rules/rules_$activity.txt" ] || refuse "the rules of $activity could not be read: $(tail -n 2 "$out/rules.err")"
done
rm -f "$out/rules.err"

"$agconflo" check "$out/workflow/manifest.toml" --models "$out/models.toml" --grants "$out/work/grants.toml" > "$out/check.txt" 2>&1 ||
  refuse "the workflow would be refused: $(tail -n 5 "$out/check.txt")"
go_on run

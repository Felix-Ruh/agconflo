#!/bin/sh
# Work one task through the stages of this workflow in a clone of the project, or with --gate only its checks.
# Usage: sh run.sh (--task FILE | --issue N) --project DIR --profile FILE [--out DIR] [--base REV] [--models FILE]
#                  [--agconflo BINARY] [--privileged-engine] [--gate]; WORKFLOW_ISSUE says the rest.

set -u

here=$(cd "$(dirname "$0")" && pwd)
task="" issue="" project="" profile="" out="" base="" models="" agconflo="" privileged=false gate_only=false
while [ $# -gt 0 ]; do
  case $1 in
    --privileged-engine) privileged=true; shift; continue ;;
    --gate) gate_only=true; shift; continue ;;
  esac
  case $1 in
    --task) task=$2 ;;
    --issue) issue=$2 ;;
    --project) project=$2 ;;
    --profile) profile=$2 ;;
    --out) out=$2 ;;
    --base) base=$2 ;;
    --models) models=$2 ;;
    --agconflo) agconflo=$2 ;;
    *) echo "run.sh: unknown argument: $1" >&2; exit 2 ;;
  esac
  [ $# -ge 2 ] || { echo "run.sh: $1 needs a value" >&2; exit 2; }
  shift 2
done
for needed in project profile; do
  eval "value=\$$needed"
  [ -n "$value" ] || { echo "run.sh: --$needed is required" >&2; exit 2; }
done
[ -z "$task" ] || [ -z "$issue" ] || { echo "run.sh: --task and --issue both name the task; give one" >&2; exit 2; }
case $issue in *[!0-9]*) echo "run.sh: --issue takes an issue's number, not $issue" >&2; exit 2 ;; esac
[ "$gate_only" = true ] || [ -n "$task$issue" ] || { echo "run.sh: --task or --issue is required" >&2; exit 2; }
[ "${AGCONFLO_DAEMON_CONFINED:-}" = true ] && privileged=true
[ "$gate_only" = true ] || [ -n "$issue" ] || [ -f "$task" ] || { echo "run.sh: no such task file: $task" >&2; exit 2; }
[ -f "$profile" ] || { echo "run.sh: no such profile: $profile" >&2; exit 2; }
[ -n "$out" ] && [ -e "$out" ] && { echo "run.sh: $out exists already; a run gets a folder of its own" >&2; exit 2; }
git -C "$project" rev-parse --git-dir >/dev/null 2>&1 || { echo "run.sh: $project is not a git repository" >&2; exit 2; }

models=${models:-$here/models.toml}
agconflo=${agconflo:-$here/../../target/debug/agconflo}
[ -x "$agconflo" ] || { echo "run.sh: no agconflo binary at $agconflo (cargo build, or --agconflo)" >&2; exit 2; }

# The profile says how this project is built and checked; WORKFLOW_ISSUE names what it sets.
IMAGE="" BUILD="" GATE="" NOTES="" CACHE="" STEP_SECONDS=600
NETWORK=false HOSTS="" COPY="" ORIGIN="" ENGINE="" ENGINE_IMAGES="" GRAPH="" GRAPH_FILES="" GRAPH_CHECK=""
GRAPH_KEPT="" GRAPH_STATUS="" IMPACT="" RECORD="" TRACKER=""
PULL_REQUESTS="" PULL_REQUEST_BASE="" ACCOUNT="" CLOSES="" PULL_REQUEST_NEED="" DECIDED=""
TRACKER_SEARCH="" ISSUE_FORM="" FILE_ISSUE=""
profile_dir=$(cd "$(dirname "$profile")" && pwd)
# shellcheck disable=SC1090
. "$profile"
for needed in IMAGE BUILD GATE NOTES; do
  eval "value=\$$needed"
  [ -n "$value" ] || { echo "run.sh: the profile does not set $needed" >&2; exit 2; }
done
[ -z "$issue" ] || [ -n "$TRACKER" ] || { echo "run.sh: the profile names no TRACKER to read issue $issue from" >&2; exit 2; }
if [ -n "$issue" ] && [ "$gate_only" = false ]; then
  for needed in PULL_REQUESTS PULL_REQUEST_BASE CLOSES; do
    eval "value=\$$needed"
    [ -n "$value" ] || { echo "run.sh: a run on an issue opens a pull request, and the profile does not set $needed" >&2; exit 2; }
  done
  command -v jq > /dev/null || { echo "run.sh: a run on an issue pushes through GitHub's API, which needs jq on this host" >&2; exit 2; }
fi
notes=$profile_dir/$NOTES
[ -f "$notes" ] || { echo "run.sh: no such notes file: $notes" >&2; exit 2; }
case $NETWORK in true | false) ;; *) echo "run.sh: the profile sets NETWORK to $NETWORK, not true or false" >&2; exit 2 ;; esac

# The graph's keys, handed to the stages' tools as the grants' settings (DEC_TOOL_SETTINGS_IN_THE_GRANTS).
if [ -n "$IMPACT" ] && [ -z "$GRAPH_FILES" ]; then
  echo "run.sh: the profile names an impact command without the graph's folder" >&2; exit 2
fi
if [ -n "$GRAPH_FILES" ]; then
  [ -n "$GRAPH" ] || { echo "run.sh: the graph's folder $GRAPH_FILES is named without a command asking the graph" >&2; exit 2; }
  [ -n "$GRAPH_CHECK" ] || { echo "run.sh: the graph's folder $GRAPH_FILES is named without a command checking the graph" >&2; exit 2; }
  case $GRAPH_FILES in
    . | .. | *[!A-Za-z0-9._-]*) echo "run.sh: the graph's folder is one folder at the project's top, not $GRAPH_FILES" >&2; exit 2 ;;
  esac
  case "$GRAPH_KEPT $GRAPH_STATUS" in
    *[!a-z_\ ]*) echo "run.sh: the kept types and status fields are words of a-z and _, not $GRAPH_KEPT / $GRAPH_STATUS" >&2; exit 2 ;;
  esac
fi
for key in GRAPH GRAPH_FILES GRAPH_CHECK GRAPH_KEPT GRAPH_STATUS IMPACT; do
  eval "value=\$$key"
  case $value in
    *"'''"*) echo "run.sh: the profile's $key holds three single quotes, which a setting of the grants cannot hold" >&2; exit 2 ;;
  esac
  case $value in
    "
"*) echo "run.sh: the profile's $key begins with a line end, which a setting of the grants drops" >&2; exit 2 ;;
  esac
done

# How tool steps reach out where the network is granted: the caller's proxy, and each of HOSTS as it resolves.
proxy="" hosts=""
if [ "$NETWORK" = true ]; then
  proxy=${HTTPS_PROXY:-${https_proxy:-${HTTP_PROXY:-${http_proxy:-}}}}
  for name in $HOSTS; do
    address=$(getent hosts "$name" | awk '{ print $1; exit }')
    [ -n "$address" ] || { echo "run.sh: the profile's host $name cannot be resolved here" >&2; exit 2; }
    hosts="$hosts $name=$address"
  done
fi

# What confines the tool steps' Docker engine: sysbox-runc where the daemon has it, else the caller's word.
confinement=""
if [ -n "$ENGINE" ]; then
  if docker info --format ' {{range $name, $_ := .Runtimes}}{{$name}} {{end}}' 2>/dev/null | grep -q ' sysbox-runc '; then
    confinement='runtime = "sysbox-runc"'
  elif [ "$privileged" = true ]; then
    confinement='privileged = true'
  else
    echo "run.sh: the profile gives tool steps a Docker engine, and this Docker daemon has no sysbox-runc to confine it; where the daemon is itself confined, as dsh's is, say so with --privileged-engine or AGCONFLO_DAEMON_CONFINED=true" >&2
    exit 2
  fi
fi

if [ -n "$out" ]; then
  mkdir -p "$out" && out=$(cd "$out" && pwd)
else
  out=$(mktemp -d "${TMPDIR:-/tmp}/issue-run.XXXXXX")
fi
# The tool steps' containers write the run folder, so the Docker daemon must see it as this shell does.
docker run --rm --pull never --network none --user "$(id -u):$(id -g)" -v "$out:/o" --entrypoint sh "$IMAGE" \
  -c 'echo seen > /o/.daemon-probe' >/dev/null 2>&1
if [ "$(cat "$out/.daemon-probe" 2>/dev/null)" != seen ]; then
  rm -f "$out/.daemon-probe"
  rmdir "$out" 2>/dev/null
  echo "run.sh: the Docker daemon cannot write $out as this shell sees it; leave --out out for a new folder under ${TMPDIR:-/tmp}, or name one the daemon shares" >&2
  exit 2
fi
rm -f "$out/.daemon-probe"
mkdir -p "$out/out" "$out/records" "$out/args" "$out/work"
started=$(date +%s)

# as_account COMMAND...: COMMAND with a new token of the profile's GitHub App as GH_TOKEN, or as it is where the
# profile names none (DEC_ISSUE_WORKFLOW_ACTS_AS_ITS_ACCOUNT); status 1 if no token can be made.
as_account() {
  [ -n "$ACCOUNT" ] || { "$@"; return; }
  a_token=$(sh "$here/app-token.sh" "$ACCOUNT") || return 1
  GH_TOKEN=$a_token "$@"
  a_status=$?
  a_token=""
  return "$a_status"
}

# The issue's text from the project's tracker, read on the host, is the task (DEC_ISSUE_WORKFLOW_STARTED_ON_AN_ISSUE).
if [ -n "$issue" ] && [ "$gate_only" = false ]; then
  task=$out/args/issue.txt
  if ! as_account sh -c "$TRACKER" sh "$issue" > "$task" 2> "$out/args/issue.err" || ! grep -q '[^[:space:]]' "$task"; then
    why=$(tail -n 3 "$out/args/issue.err")
    echo "run.sh: issue $issue could not be read from the tracker: ${why:-it printed no text}" >&2
    exit 2
  fi
fi

say() {
  printf '%s +%4ss  %s\n' "$(date +%H:%M:%S)" "$(($(date +%s) - started))" "$*" | tee -a "$out/journal.txt" >&2
}

# write_grants FILE: what the tool steps of every stage may touch, at most (DEC_TOOL_NAMES_ITS_FOLDERS).
write_grants() {
  {
    echo "image = \"$IMAGE\""
    echo 'actions = ["run"]'
    echo "network = $NETWORK"
    [ -z "$proxy" ] || echo "proxy = \"$proxy\""
    echo
    echo '[folders.project]'
    echo 'path = "project"'
    echo 'writable = true'
    if [ -n "$CACHE" ]; then
      echo
      echo '[folders.cache]'
      echo "path = \"$CACHE\""
      echo 'writable = true'
    fi
    if [ -n "$hosts" ]; then
      echo
      echo '[hosts]'
      for pair in $hosts; do
        echo "\"${pair%%=*}\" = \"${pair#*=}\""
      done
    fi
    echo
    echo '[settings]'
    for key in GRAPH GRAPH_FILES GRAPH_CHECK GRAPH_KEPT GRAPH_STATUS IMPACT; do
      eval "value=\$$key"
      setting=$(printf '%s' "$key" | tr 'A-Z' 'a-z')
      if [ -n "$value" ]; then
        printf "%s = '''%s'''\n" "$setting" "$value"
      else
        echo "$setting = \"\""
      fi
    done
    echo
    echo '[limits]'
    echo "seconds = $STEP_SECONDS"
    echo 'output = 12000'
    if [ -n "$ENGINE" ]; then
      echo
      echo '[docker]'
      echo "image = \"$ENGINE\""
      echo "$confinement"
      printf 'images = ['
      sep=""
      for loaded in $ENGINE_IMAGES; do
        printf '%s"%s"' "$sep" "$loaded"
        sep=", "
      done
      echo ']'
    fi
  } > "$1"
}

# stage LABEL NAME GRANTS [INSTANCE FILE]...: run one stage, each FILE handed to INSTANCE.
# Its result goes to out/LABEL.txt, its record to records/LABEL.toml.
stage() {
  s_label=$1 s_name=$2 s_grants=$3
  shift 3
  s_left=$#
  while [ "$s_left" -gt 0 ]; do
    set -- "$@" --arg-file "$1" text "$2"
    shift 2
    s_left=$((s_left - 2))
  done
  s_from=$(date +%s)
  "$agconflo" run "$wf/stages/$s_name/manifest.toml" --record "$out/records/$s_label.toml" \
    --models "$models" --grants "$s_grants" "$@" > "$out/out/$s_label.txt" 2> "$out/out/$s_label.err"
  s_code=$?
  say "stage $s_name as $s_label: exit $s_code after $(($(date +%s) - s_from)) s"
  return "$s_code"
}

# field FILE KEY: the text after "KEY: " on the first line that starts so.
field() {
  sed -n "s/^$2: //p" "$1" | head -n 1
}

# items FILE LABEL: the "- " lines under the line "LABEL:", without the dash.
items() {
  awk -v want="$2:" '
    $0 == want { on = 1; next }
    /^[A-Z]+:/ { on = 0 }
    on && /^- / { sub(/^- /, ""); if ($0 != "(none)") print }
  ' "$1"
}

work=$out/work/project
git_w() {
  git -C "$work" -c user.name="agconflo workflow" -c user.email="workflow@agconflo.invalid" \
    -c commit.gpgsign=false -c core.hooksPath=/dev/null "$@"
}

# Throwaway files a step made for an experiment do not belong to the change.
sweep() {
  find "$1" -name 'probe_*' -not -path '*/.git/*' -prune -exec rm -rf {} + 2>/dev/null
}

# check_claim LABEL CLAIM_FILE ABOUT_FILE [GRANTS]: check one claim by experiment; the stage's tool works
# on a copy of the project as it stands, or of the one GRANTS names, thrown away with its run.
check_claim() {
  stage "$1" check "${4:-$grants}" claim "$2" about "$3"
}

# run_command LABEL COMMAND: run a command in a copy of the project; prints its exit status.
run_command() {
  printf '%s\n' "$2" > "$out/args/$1.command.txt"
  stage "$1" run "$grants" command "$out/args/$1.command.txt" || { echo stage-failed; return; }
  sed -n '1s/^exit status //p' "$out/out/$1.txt"
}

# make_edit LABEL KIND CHANGE ABOUT_FILE VERIFY: one change as one edit, kept as a commit of its
# own in the clone if it was applied and its check passed, and taken out again if not.
made=0
make_edit() {
  printf '%s\n' "$3" > "$out/args/$1.change.txt"
  printf '%s\n' "$5" > "$out/args/$1.verify.txt"
  stage "$1" edit "$grants" change "$out/args/$1.change.txt" about "$4" verify "$out/args/$1.verify.txt"
  e_code=$?
  sweep "$work"
  if [ "$e_code" -eq 0 ] && [ "$(field "$out/out/$1.txt" STATUS)" = done ]; then
    git_w add -A
    if git_w diff --cached --quiet; then
      say "edit $1: reported done but changed nothing"
      echo "$1|$2|unchanged|$3" >> "$out/edits.txt"
      return 1
    fi
    git_w commit -q -m "wip $2: $1"
    echo "$2 $(git_w rev-parse HEAD) $1" >> "$out/commits.txt"
    echo "$1|$2|done|$3" >> "$out/edits.txt"
    made=$((made + 1))
    return 0
  fi
  git_w reset -q --hard HEAD
  git_w clean -fdq
  echo "$1|$2|failed|$3" >> "$out/edits.txt"
  return 1
}

# --- the pull request of a run on an issue (DEC_ISSUE_WORKFLOW_OPENS_ITS_PULL_REQUEST) -----------
pr_number="" pr_url="" plan_commit=""
branch=workflow/issue-$issue
closes=$(printf '%s' "$CLOSES" | sed "s/@ISSUE@/$issue/g")

# api METHOD PATH [FILE]: one call of GitHub's REST API on the pull requests' repository as the run's account,
# FILE the JSON it sends; prints GitHub's answer.
api() {
  if [ $# -ge 3 ]; then
    as_account gh api -X "$1" "repos/$PULL_REQUESTS/$2" --input "$3"
  else
    as_account gh api -X "$1" "repos/$PULL_REQUESTS/$2"
  fi
}

# The blobs a "git diff-tree -r -z" adds, and the tree request making its new tree on its old one.
blobs_jq='split("\u0000") as $f | [range(0; ($f | length) - 1; 2) | $f[.] | split(" ")
  | select(.[4] != "D" and .[1] != "160000") | .[3]] | unique | .[]'
tree_jq='split("\u0000") as $f | {base_tree: $base, tree: [range(0; ($f | length) - 1; 2)
  | ($f[.] | split(" ")) as $m | $f[. + 1] as $path
  | (if $m[4] == "D" then ($m[0] | ltrimstr(":")) else $m[1] end) as $mode
  | {path: $path, mode: $mode, type: (if $mode == "160000" then "commit" else "blob" end),
     sha: (if $m[4] == "D" then null else $m[3] end)}]}'

# push_branch LABEL: the clone's HEAD as one new commit on the run's branch, made through GitHub's API so that GitHub
# signs it (DEC_WORKFLOW_RUN_COMMITS_AS_ITS_ACCOUNT); the first makes the branch, the others only fast-forward it
# (DEC_ISSUE_WORKFLOW_PUSHES_ONLY_ITS_BRANCH). What went wrong is in out/push-LABEL.txt.
push_branch() {
  p_dir=$out/args/push-$1 p_head=$(git_w rev-parse HEAD)
  [ "$p_head" != "$pushed_head" ] || { say "pushed $1: nothing new"; return 0; }
  mkdir -p "$p_dir" || return 1
  {
    p_tree=$(git_w rev-parse "HEAD^{tree}") &&
      git_w diff-tree -r --no-renames -z "$pushed_tree" "$p_tree" > "$p_dir/changes" &&
      jq -rRs "$blobs_jq" "$p_dir/changes" > "$p_dir/blobs" || return 1
    while read -r p_blob <&3; do
      { printf '{"encoding":"base64","content":"'; git_w cat-file blob "$p_blob" | base64 | tr -d '\n'; printf '"}'; } > "$p_dir/blob.json"
      p_got=$(api POST git/blobs "$p_dir/blob.json" | jq -r '.sha // empty')
      [ "$p_got" = "$p_blob" ] || { echo "the blob $p_blob came back as ${p_got:-nothing}"; return 1; }
    done 3< "$p_dir/blobs"
    if [ "$p_tree" != "$pushed_tree" ]; then
      jq -Rs --arg base "$pushed_tree" "$tree_jq" "$p_dir/changes" > "$p_dir/tree.json" || return 1
      p_got=$(api POST git/trees "$p_dir/tree.json" | jq -r '.sha // empty')
      [ "$p_got" = "$p_tree" ] || { echo "the tree came back as ${p_got:-nothing}, not the clone's $p_tree"; return 1; }
    fi
    git_w log -1 --format=%B | jq -Rs --arg tree "$p_tree" --arg parent "$pushed" \
      '{message: sub("\\s+$"; ""), tree: $tree, parents: [$parent]}' > "$p_dir/commit.json" || return 1
    p_new=$(api POST git/commits "$p_dir/commit.json" | tee "$p_dir/commit-answer.json" | jq -r '.sha // empty')
    [ -n "$p_new" ] || { echo "no commit was made"; return 1; }
    if [ "$branch_made" = false ]; then
      jq -n --arg ref "refs/heads/$branch" --arg sha "$p_new" '{ref: $ref, sha: $sha}' > "$p_dir/ref.json" &&
        api POST git/refs "$p_dir/ref.json" > /dev/null || return 1
    else
      jq -n --arg sha "$p_new" '{sha: $sha, force: false}' > "$p_dir/ref.json" &&
        api PATCH "git/refs/heads/$branch" "$p_dir/ref.json" > /dev/null || return 1
    fi
  } > "$out/out/push-$1.txt" 2>&1
  pushed=$p_new pushed_tree=$p_tree pushed_head=$p_head branch_made=true
  say "pushed $1 as $p_new, signed: $(jq -r '.verification.verified | tostring' "$p_dir/commit-answer.json")"
}

# pr_need TITLE: the pull request recorded as a need with the plan in the clone, as the profile says
# (DEC_ISSUE_WORKFLOW_PLAN_IN_ITS_PULL_REQUEST); run in the tool image with no network.
pr_need() {
  [ -n "$PULL_REQUEST_NEED" ] || return 0
  docker run --rm --pull never --network none --user "$(id -u):$(id -g)" -v "$work:/work/project" -w /work \
    --entrypoint sh "$IMAGE" -c "$PULL_REQUEST_NEED" sh "$pr_number" "$1" "$issue" "$(cat "$out/out/plan.txt")" \
    > "$out/out/pr-need.txt" 2>&1
}

# pr_open: the opening commit pushed and the draft pull request opened; sets pr_number and pr_url.
pr_open() {
  git_w commit -q --allow-empty -m "Open the issue workflow's work on issue $issue" || return 1
  push_branch open || return 1
  printf '%s\n\n%s\n' "$closes" "A run of the issue workflow opened this pull request. It pushes its plan and its work here, and merges nothing." \
    > "$out/args/pr-body.txt"
  pr_url=$(as_account gh pr create -R "$PULL_REQUESTS" --draft --base "$PULL_REQUEST_BASE" --head "$branch" \
    --title "The issue workflow's work on issue $issue" --body-file "$out/args/pr-body.txt" 2> "$out/out/pr-create.err" | tail -n 1)
  pr_number=${pr_url##*/}
  case $pr_number in '' | *[!0-9]*) pr_number=""; return 1 ;; esac
  say "pull request opened: $pr_url"
}

# pr_told STATUS RESULT: a run that ends without its work says so on its draft (DEC_ISSUE_WORKFLOW_LEAVES_A_FAILED_DRAFT).
pr_told() {
  {
    printf 'The run stopped before marking this ready for review: %s (exit status %s).\n' "$2" "$1"
    [ "$1" != 7 ] || printf '\nWhether the requirement changes is the maintainer'"'"'s to decide.\n'
    printf '\nIts report stays on the machine that ran it.\n'
  } > "$out/args/pr-comment.txt"
  as_account gh pr comment "$pr_number" -R "$PULL_REQUESTS" --body-file "$out/args/pr-comment.txt" > "$out/out/pr-comment.txt" 2>&1 ||
    say "the pull request could not be told: $(tail -n 1 "$out/out/pr-comment.txt")"
}

finish() {
  say "finished: $2"
  [ -z "$pr_number" ] || [ "$1" = 0 ] || pr_told "$1" "$2"
  {
    echo "# Run report"
    echo
    echo "Result: $2 (exit status $1)"
    [ -z "$pr_url" ] || echo "Pull request: $pr_url"
    echo
    echo "## Journal"
    echo
    sed 's/^/    /' "$out/journal.txt"
    for part in understand repro decide plan suspect; do
      if [ -s "$out/out/$part.txt" ]; then
        echo
        echo "## $part"
        echo
        sed 's/^/    /' "$out/out/$part.txt"
      fi
    done
    for part in edits review findings issues proof; do
      if [ -s "$out/$part.txt" ]; then
        echo
        echo "## $part"
        echo
        sed 's/^/    /' "$out/$part.txt"
      fi
    done
    if [ -s "$out/message.txt" ]; then
      echo
      echo "## commit message"
      echo
      sed 's/^/    /' "$out/message.txt"
    fi
  } > "$out/report.md"
  exit "$1"
}

# --- the clone the change is made in -------------------------------------------------------

git clone -q --no-hardlinks "$project" "$work" || exit 1
[ -n "$base" ] || base=$(git -C "$project" rev-parse HEAD)
git_w checkout -q -b issue/work "$base" || exit 1
base=$(git_w rev-parse HEAD)
git_w update-ref refs/issue/base "$base" || exit 1
[ -z "$ORIGIN" ] || git_w remote set-url origin "$ORIGIN" || exit 1
for file in $COPY; do
  mkdir -p "$work/$(dirname "$file")" && cp -p "$project/$file" "$work/$file" ||
    { echo "run.sh: the profile's file $file cannot be copied from $project" >&2; exit 2; }
done
grants=$out/work/grants.toml
write_grants "$grants"

# make_base: a clone of the code before the change, made once, for checking a finding on it with
# base_grants (DEC_ISSUE_WORKFLOW_FINDINGS_CHECKED_ON_THE_BASE).
base_grants=$out/base/grants.toml
make_base() {
  [ -f "$base_grants" ] && return 0
  git clone -q --no-hardlinks "$work" "$out/base/project" && git -C "$out/base/project" checkout -q "$base" || return 1
  [ -z "$ORIGIN" ] || git -C "$out/base/project" remote set-url origin "$ORIGIN" || return 1
  for file in $COPY; do
    mkdir -p "$out/base/project/$(dirname "$file")" && cp -p "$work/$file" "$out/base/project/$file" || return 1
  done
  write_grants "$base_grants"
}

# The stages as this run runs them, copied unchanged, each checked under the run's grants first; the graph's
# tools are offered where its settings are set (DEC_TOOL_PROVIDED_WHEN_ITS_SETTING_IS_SET).
wf=$out/workflow
mkdir -p "$wf" && cp -R "$here/stages" "$here/lib" "$wf/" || { echo "run.sh: the stages could not be copied into $wf" >&2; exit 2; }
for checked in understand run check decide plan edit suspect scope seek match section message; do
  "$agconflo" check "$wf/stages/$checked/manifest.toml" --grants "$grants" > "$out/out/check-$checked.txt" 2>&1 ||
    { echo "run.sh: the $checked stage would be refused: $(cat "$out/out/check-$checked.txt")" >&2; exit 2; }
done
cp "$notes" "$out/args/notes.txt"
: > "$out/edits.txt"
: > "$out/commits.txt"

# A run on an issue finds its base on GitHub and no branch or pull request of its own before any stage.
pushed=$base pushed_tree=$(git_w rev-parse "$base^{tree}") pushed_head=$base branch_made=false
if [ -n "$issue" ] && [ "$gate_only" = false ]; then
  found=$(api GET "git/commits/$base" 2> "$out/out/base.err" | jq -r '.tree.sha // empty')
  [ "$found" = "$pushed_tree" ] ||
    { echo "run.sh: the base $base is not on $PULL_REQUESTS for the run's branch to start from: $(tail -n 2 "$out/out/base.err")" >&2; exit 2; }
  api GET "git/matching-refs/heads/$branch" > "$out/out/branch.json" 2> "$out/out/branch.err" ||
    { echo "run.sh: the branches of $PULL_REQUESTS could not be listed: $(tail -n 2 "$out/out/branch.err")" >&2; exit 2; }
  mine=$(jq -r --arg ref "refs/heads/$branch" '.[] | select(.ref == $ref) | .ref' "$out/out/branch.json") ||
    { echo "run.sh: the branches of $PULL_REQUESTS could not be read" >&2; exit 2; }
  [ -z "$mine" ] || { echo "run.sh: the branch $branch exists already; a run on issue $issue may have one" >&2; exit 2; }
  open=$(as_account gh pr list -R "$PULL_REQUESTS" --state open --limit 200 --json number,body \
    --jq ".[] | select(.body | split(\"\\n\") | map(rtrimstr(\"\\r\")) | index(\"$closes\")) | .number" 2> "$out/out/pr-list.err") ||
    { echo "run.sh: the open pull requests could not be listed: $(tail -n 2 "$out/out/pr-list.err")" >&2; exit 2; }
  [ -z "$open" ] || { echo "run.sh: pull request $open is open for issue $issue already" >&2; exit 2; }
fi

if [ "$gate_only" = true ]; then
  say "checks only: base $base, in $out"
  status=$(run_command baseline "$GATE")
  [ "$status" = 0 ] || finish 4 "the project's checks do not pass (exit status $status)"
  finish 0 "the project's checks pass"
fi

cp "$task" "$out/args/task.txt"
say "run starts: base $base, in $out, task $(head -n 1 "$task")"

# --- stage 1: understand, show today's behaviour, plan; nothing is changed -----------------

stage understand understand "$grants" task "$out/args/task.txt" notes "$out/args/notes.txt" \
  || finish 1 "the understanding stage failed"
kind=$(field "$out/out/understand.txt" KIND)
field "$out/out/understand.txt" CLAIM > "$out/args/claim.txt"

status=$(run_command baseline "$GATE")
[ "$status" = 0 ] || finish 4 "the project's checks do not pass before any change (exit status $status)"

check_claim repro "$out/args/claim.txt" "$out/args/task.txt" || finish 1 "the reproduction stage failed"
verdict=$(field "$out/out/repro.txt" VERDICT)
say "today's behaviour as the task describes it: $verdict"
if [ "$kind" = defect ] && [ "$verdict" != confirmed ]; then
  finish 3 "the defect could not be shown by an experiment ($verdict)"
fi

# Whether the run changes the project at all; if not, it ends here (DEC_ISSUE_WORKFLOW_DECIDES_TO_CHANGE).
stage decide decide "$grants" task "$out/args/task.txt" facts "$out/out/understand.txt" \
  shown "$out/out/repro.txt" || finish 1 "the decision stage failed"
if [ "$(field "$out/out/decide.txt" DECISION)" != CHANGE ]; then
  finish 8 "nothing to change: $(field "$out/out/decide.txt" WHY)"
fi
if [ -n "$issue" ]; then
  pr_open || finish 1 "the pull request could not be opened: $(cat "$out/out/push-open.txt" "$out/out/pr-create.err" 2>/dev/null | tail -n 2)"
fi

stage plan plan "$grants" task "$out/args/task.txt" facts "$out/out/understand.txt" \
  shown "$out/out/repro.txt" notes "$out/args/notes.txt" || finish 1 "the planning stage failed"

# The plan in the pull request's need, committed and pushed (DEC_ISSUE_WORKFLOW_PLAN_IN_ITS_PULL_REQUEST).
if [ -n "$pr_number" ]; then
  pr_need "The issue workflow's work on issue $issue" ||
    finish 1 "the plan could not be recorded in the pull request's need: $(tail -n 3 "$out/out/pr-need.txt")"
  git_w add -A
  git_w diff --cached --quiet || git_w commit -q -m "Plan the issue workflow's work on issue $issue" ||
    finish 1 "the plan could not be committed"
  push_branch plan || finish 1 "the plan could not be pushed: $(tail -n 2 "$out/out/push-plan.txt")"
fi
plan_commit=$(git_w rev-parse HEAD)

# A requirement changed for neither reason the project allows, or for none named, is the maintainer's
# to decide (DEC_ISSUE_WORKFLOW_CHANGE_PROCEDURE); the reason is its last word (DEC_ISSUE_WORKFLOW_REASON_AS_LAST_WORD).
items "$out/out/plan.txt" REQUIREMENTS > "$out/args/requirements.txt"
unallowed=$(awk 'NF && $NF != "PARENT" && $NF != "WRONG"' "$out/args/requirements.txt" | head -n 1)
[ -z "$unallowed" ] || finish 7 "a requirement would change for neither reason the project allows: $unallowed"

# --- stage 2: build; the code first, then the tests ----------------------------------------

# How a decision this run records names its pull request, where the profile says (DEC_ISSUE_WORKFLOW_DECISIONS_IN_ITS_PULL_REQUEST).
decided=""
[ -z "$pr_number" ] || [ -z "$DECIDED" ] ||
  decided=$(printf '%s' "$DECIDED" | sed "s/@PULL_REQUEST@/$pr_number/g; s/@DATE@/$(date +%F)/g")
{
  cat "$out/args/task.txt"
  echo
  echo "The approach chosen for it: $(field "$out/out/plan.txt" APPROACH)"
  echo
  echo "How this project is worked on:"
  cat "$out/args/notes.txt"
  [ -z "$decided" ] || printf '\n%s\n' "$decided"
} > "$out/args/about-build.txt"

# A code edit's check: the build, then the graph's own where the profile names one (DEC_ISSUE_WORKFLOW_NEED_NODES).
build_check=$BUILD
[ -z "$GRAPH_FILES" ] || build_check="( $BUILD ) && ( $GRAPH_CHECK )"

# Each requirement the plan changes is recorded before it is changed (DEC_ISSUE_WORKFLOW_CHANGE_PROCEDURE).
n=0
while IFS= read -r requirement <&3; do
  n=$((n + 1))
  make_edit "record-$n" record "Record, through the need nodes and before the requirement itself is changed, the change of this requirement as the project's change procedure asks, running impact on it first: $requirement. $RECORD" \
    "$out/args/about-build.txt" "$build_check"
done 3< "$out/args/requirements.txt"

# Only a change to the code counts as made: records alone change nothing the task asks.
n=0 made=0
items "$out/out/plan.txt" CHANGES > "$out/args/changes.txt"
while IFS= read -r change <&3; do
  n=$((n + 1))
  make_edit "change-$n" code "$change" "$out/args/about-build.txt" "$build_check"
done 3< "$out/args/changes.txt"
[ "$made" -gt 0 ] || finish 5 "none of the planned edits could be made"

n=0
for group in CATCHING POSITIVE NEGATIVE; do
  items "$out/out/plan.txt" "$group" > "$out/args/tests-$group.txt"
  case $group in
    CATCHING) purpose="It must fail without the change that was just made and pass with it." ;;
    POSITIVE) purpose="It shows that what the task wants works now." ;;
    NEGATIVE) purpose="It shows what must stay as it is: it passes with the change, and would have passed before it." ;;
  esac
  while IFS= read -r wanted <&3; do
    n=$((n + 1))
    make_edit "test-$n" test "Add this test, and only this test: $wanted. $purpose The code under test is already changed; do not change it." \
      "$out/args/about-build.txt" "$GATE"
  done 3< "$out/args/tests-$group.txt"
done

# --- review: suspicions from the diff, each checked in a run of its own --------------------

git_w diff "$plan_commit" HEAD > "$out/args/diff.txt"
[ -s "$out/args/diff.txt" ] || finish 5 "no change was made"
{
  cat "$out/args/task.txt"
  echo
  echo "The change under review, as a diff against the state before it:"
  cat "$out/args/diff.txt"
  [ -z "$decided" ] || printf '\n%s\n' "$decided"
} > "$out/args/about-review.txt"

stage suspect suspect "$grants" task "$out/args/task.txt" facts "$out/out/understand.txt" \
  diff "$out/args/diff.txt" || finish 1 "the review stage failed"
{
  cat "$out/out/suspect.txt"
  echo
  items "$out/out/plan.txt" ASSUMED
} | sed '/^$/d' > "$out/args/suspicions.txt"

{
  cat "$out/args/task.txt"
  echo
  echo "The project here is the code before the change below was made, and the claim is checked on it as it stands."
  echo "The change, as a diff:"
  cat "$out/args/diff.txt"
} > "$out/args/about-base.txt"

# Each confirmed suspicion checked again on the code before the change: one older than it, which the
# task does not ask for, is kept to be filed rather than put right, as is one past the cap of five fixes.
: > "$out/review.txt"
: > "$out/findings.txt"
n=0 fixes=0
while IFS= read -r suspicion <&3; do
  n=$((n + 1))
  printf '%s\n' "$suspicion" > "$out/args/suspicion-$n.txt"
  if check_claim "review-$n" "$out/args/suspicion-$n.txt" "$out/args/about-review.txt"; then
    verdict=$(field "$out/out/review-$n.txt" VERDICT)
  else
    verdict=untested
  fi
  echo "$verdict|$suspicion" >> "$out/review.txt"
  [ "$verdict" = confirmed ] || continue
  seen=$(field "$out/out/review-$n.txt" OBSERVED)
  older=no
  if ! make_base; then
    echo "  the code before the change could not be set up; taken as the change's" >> "$out/review.txt"
  elif check_claim "base-$n" "$out/args/suspicion-$n.txt" "$out/args/about-base.txt" "$base_grants" &&
    [ "$(field "$out/out/base-$n.txt" VERDICT)" = confirmed ]; then
    printf '%s\n\nAn experiment showed: %s\n' "$suspicion" "$seen" > "$out/args/finding-$n.txt"
    if stage "scope-$n" scope "$grants" task "$out/args/task.txt" finding "$out/args/finding-$n.txt" &&
      [ "$(field "$out/out/scope-$n.txt" ASKED)" = no ]; then
      older=yes
    fi
  fi
  if [ "$older" = yes ]; then
    echo "  older than the change and not asked for by the task: to be filed" >> "$out/review.txt"
    printf 'older|%s|%s An experiment showed: %s\n' "$n" "$suspicion" "$seen" >> "$out/findings.txt"
    continue
  fi
  if [ "$fixes" -ge 5 ]; then
    echo "  past the cap of five fixes: to be filed" >> "$out/review.txt"
    printf 'past-cap|%s|%s An experiment showed: %s\n' "$n" "$suspicion" "$seen" >> "$out/findings.txt"
    continue
  fi
  fixes=$((fixes + 1))
  if make_edit "fix-$n" fix "Put right this defect, which a review of the change found: $suspicion An experiment showed: $seen" \
    "$out/args/about-review.txt" "$GATE"; then
    make_edit "fix-$n-test" test "Add a test that fails while this defect is there and passes now that it is put right: $suspicion" \
      "$out/args/about-build.txt" "$GATE"
    if check_claim "recheck-$n" "$out/args/suspicion-$n.txt" "$out/args/about-review.txt"; then
      echo "  after the fix: $(field "$out/out/recheck-$n.txt" VERDICT)" >> "$out/review.txt"
    fi
  else
    echo "  no fix could be made" >> "$out/review.txt"
  fi
done 3< "$out/args/suspicions.txt"

# --- findings: each searched for in the tracker and, where new, written as an issue ----------

# write_issue KIND N TEXT: a title and search words, the tracker searched on the host, a match judged
# (DEC_ISSUE_WORKFLOW_SEARCHES_BEFORE_FILING), and if new a section for each part of ISSUE_FORM
# (DEC_ISSUE_WORKFLOW_ISSUE_FORM_FROM_THE_PROFILE); the outcome is a line of issues.txt.
write_issue() {
  w_finding=$out/args/finding-$2.txt w_found=$out/args/found-$2.txt w_body=$out/args/issue-$2.md
  printf '%s\n' "$3" > "$w_finding"
  stage "seek-$2" seek "$grants" finding "$w_finding" || { echo "untried|$2|the seek stage failed" >> "$out/issues.txt"; return; }
  w_title=$(field "$out/out/seek-$2.txt" TITLE)
  printf '%s\n' "$w_title" > "$out/args/title-$2.txt"
  as_account sh -c "$TRACKER_SEARCH" sh "$(field "$out/out/seek-$2.txt" WORDS)" > "$w_found" 2> "$out/out/found-$2.err" ||
    { echo "untried|$2|the tracker could not be searched: $(tail -n 1 "$out/out/found-$2.err")" >> "$out/issues.txt"; return; }
  [ -s "$w_found" ] || echo "(no issue was found)" > "$w_found"
  stage "match-$2" match "$grants" finding "$w_finding" found "$w_found" ||
    { echo "untried|$2|the match stage failed" >> "$out/issues.txt"; return; }
  w_same=$(field "$out/out/match-$2.txt" SAME | tr -d '# ')
  case $w_same in
    '' | *[!0-9]*) ;;
    *) if grep -q "^#$w_same " "$w_found"; then echo "found|$2|#$w_same|$w_title" >> "$out/issues.txt"; return; fi ;;
  esac
  : > "$w_body"
  printf '%s\n' "$ISSUE_FORM" | tr '|' '\n' > "$out/args/form.txt"
  w_i=0
  while IFS= read -r w_part <&4; do
    w_i=$((w_i + 1))
    printf '%s\n' "${w_part#*=}" > "$out/args/question-$2-$w_i.txt"
    stage "section-$2-$w_i" section "$grants" finding "$w_finding" title "$out/args/title-$2.txt" \
      question "$out/args/question-$2-$w_i.txt" || { echo "untried|$2|a section could not be written" >> "$out/issues.txt"; return; }
    printf '**%s** %s\n\n' "${w_part%%=*}" "$(cat "$out/out/section-$2-$w_i.txt")" >> "$w_body"
  done 4< "$out/args/form.txt"
  {
    printf '**Shown by an experiment.**\n\n'
    printf '    $ %s\n    expected: %s\n    observed: %s\n' "$(field "$out/out/review-$2.txt" COMMAND)" \
      "$(field "$out/out/review-$2.txt" EXPECTED)" "$(field "$out/out/review-$2.txt" OBSERVED)"
    [ "$1" != older ] || printf '    on the code before the change: %s\n' "$(field "$out/out/base-$2.txt" OBSERVED)"
    printf '\n**Where it was met.** A run of the issue workflow on issue %s%s found it in the review of its change: ' \
      "$issue" "${pr_url:+, in $pr_url,}"
    case $1 in
      older) printf 'the code had it before that change as well.\n' ;;
      *) printf 'the change'"'"'s own, past the five such defects a run puts right.\n' ;;
    esac
  } >> "$w_body"
  echo "written|$2|$w_body|$w_title" >> "$out/issues.txt"
}

# file_issue N: the written issue filed by the profile's FILE_ISSUE on the host as the run's account
# (DEC_ISSUE_WORKFLOW_ACTS_AS_ITS_ACCOUNT); its number, or why it was refused, takes the place of its written line.
file_issue() {
  f_url=$(as_account sh -c "$FILE_ISSUE" sh "$(cat "$out/args/title-$1.txt")" "$out/args/issue-$1.md" 2> "$out/out/file-$1.err" | tail -n 1)
  f_number=${f_url##*/}
  sed -i '$d' "$out/issues.txt"
  case $f_number in
    '' | *[!0-9]*) echo "refused|$1|$(tail -n 1 "$out/out/file-$1.err")" >> "$out/issues.txt"; return 1 ;;
  esac
  echo "filed|$1|$f_number|$f_url" >> "$out/issues.txt"
}

# Each kept finding searched for and written, and filed where new, three at most a run
# (DEC_ISSUE_WORKFLOW_FILES_WHAT_IT_LEAVES, DEC_ISSUE_WORKFLOW_THREE_ISSUES_A_RUN).
: > "$out/issues.txt"
if [ -n "$issue" ] && [ -n "$TRACKER_SEARCH" ] && [ -n "$ISSUE_FORM" ]; then
  filed=0
  while IFS='|' read -r f_kind f_n f_text <&3; do
    if [ "$filed" -ge 3 ]; then
      echo "kept|$f_n|the cap of three issues a run" >> "$out/issues.txt"
      continue
    fi
    write_issue "$f_kind" "$f_n" "$f_text"
    case $(tail -n 1 "$out/issues.txt") in
      "written|$f_n|"*) [ -z "$FILE_ISSUE" ] || ! file_issue "$f_n" || filed=$((filed + 1)) ;;
    esac
  done 3< "$out/findings.txt"
fi

# --- proof: each change to the code taken out again; a test must then fail -----------------

: > "$out/proof.txt"
uncaught=0
sed -n '1!G;h;$p' "$out/commits.txt" > "$out/args/commits-newest-first.txt"
while read -r c_kind c_hash c_label <&3; do
  case $c_kind in test | record) continue ;; esac
  # An edit of the requirements graph alone is no change to the code, and no test runs the graph.
  if [ -n "$GRAPH_FILES" ] && [ -z "$(git_w diff --name-only "$c_hash~1" "$c_hash" -- . ":(exclude)$GRAPH_FILES")" ]; then
    echo "left in: $c_label changes only the requirements graph, which no test runs" >> "$out/proof.txt"
    continue
  fi
  git_w diff "$c_hash~1" "$c_hash" > "$out/args/$c_label.patch"
  if git_w apply -R "$out/args/$c_label.patch" 2>/dev/null; then
    status=$(run_command "revert-$c_label" "$GATE")
    git_w reset -q --hard HEAD
    git_w clean -fdq
    if [ "$status" = 0 ]; then
      uncaught=$((uncaught + 1))
      echo "NOT CAUGHT: with $c_label taken out, every test still passes" >> "$out/proof.txt"
    else
      echo "caught: with $c_label taken out, the checks fail (exit status $status)" >> "$out/proof.txt"
    fi
  else
    echo "not shown: $c_label cannot be taken out by itself any more (a later edit changed the same lines)" >> "$out/proof.txt"
  fi
done 3< "$out/args/commits-newest-first.txt"
[ -z "$(git_w status --porcelain)" ] || finish 1 "the clone was not clean after the revert proofs"

# --- the project's checks on the final state, then one commit ------------------------------

status=$(run_command gate "$GATE")
[ "$status" = 0 ] || finish 6 "the project's checks fail on the final state (exit status $status)"

git_w diff "$plan_commit" HEAD > "$out/args/diff.txt"
stage message message "$grants" task "$out/args/task.txt" shown "$out/out/repro.txt" \
  plan "$out/out/plan.txt" diff "$out/args/diff.txt" || finish 1 "the message stage failed"

count() {
  grep -c "$1" "$2" 2>/dev/null || true
}
{
  cat "$out/out/message.txt"
  echo
  if [ -n "$(items "$out/out/plan.txt" REJECTED)" ]; then
    echo
    echo "Rejected:"
    items "$out/out/plan.txt" REJECTED | sed 's/^/- /'
  fi
  echo
  echo "Measured by the workflow run that made this change:"
  echo "- before the change: $(field "$out/out/repro.txt" OBSERVED)"
  echo "- tests added: $(count '|test|done|' "$out/edits.txt")"
  echo "- review: $(count '^[a-z]*|' "$out/review.txt") suspicions checked by experiment," \
    "$(count '^confirmed|' "$out/review.txt") confirmed, $(count '^untested|' "$out/review.txt") could not be tested"
  if [ -s "$out/findings.txt" ]; then
    echo "- defects found besides the task, not put right in this change: $(count '' "$out/findings.txt")"
    [ -s "$out/issues.txt" ] || echo "  - kept in the run's report"
    while IFS='|' read -r i_kind i_n i_what i_more; do
      case $i_kind in
        filed) echo "  - filed as $i_more" ;;
        found) echo "  - already reported in the tracker as issue ${i_what#\#}" ;;
        written) echo "  - written, not filed: in the run's report" ;;
        refused) echo "  - not filed, the tracker refused it: $i_what" ;;
        *) echo "  - not filed: $i_what" ;;
      esac
    done < "$out/issues.txt"
  fi
  echo "- each change to the code taken out again: $(count '^caught' "$out/proof.txt") made the checks fail," \
    "$(count '^NOT CAUGHT' "$out/proof.txt") did not, $(count '^not shown' "$out/proof.txt") could not be taken out alone"
  echo "- the project's checks pass on the final state: $(tail -n 1 "$out/out/gate.txt")"
} > "$out/message.txt"

# The work as one commit on the plan's, so nothing pushed is rewritten (DEC_ISSUE_WORKFLOW_PUSHES_THREE_TIMES);
# the pull request's need takes the message's subject as its title in it.
subject=$(head -n 1 "$out/message.txt")
git_w reset -q --soft "$plan_commit"
if [ -n "$pr_number" ]; then
  pr_need "$subject" || finish 1 "the pull request's need could not take its title: $(tail -n 3 "$out/out/pr-need.txt")"
  git_w add -A
fi
git_w commit -q -F "$out/message.txt" || finish 1 "the commit failed"
say "committed $(git_w rev-parse --short HEAD) on issue/work in $work"
result=committed
[ "$uncaught" = 0 ] || result="committed, but $uncaught change(s) are not caught by any test (see proof)"

# The work pushed, the pull request given the message and marked ready; merging is the maintainer's.
if [ -n "$pr_number" ]; then
  push_branch work || finish 1 "the work could not be pushed: $(tail -n 2 "$out/out/push-work.txt")"
  printf '%s\n\n%s\n' "$closes" "$(cat "$out/message.txt")" > "$out/args/pr-body.txt"
  as_account gh pr edit "$pr_number" -R "$PULL_REQUESTS" --title "$subject" --body-file "$out/args/pr-body.txt" \
    > "$out/out/pr-edit.txt" 2>&1 || finish 1 "the pull request could not take the message: $(tail -n 2 "$out/out/pr-edit.txt")"
  as_account gh pr ready "$pr_number" -R "$PULL_REQUESTS" > "$out/out/pr-ready.txt" 2>&1 ||
    finish 1 "the pull request could not be marked ready: $(tail -n 2 "$out/out/pr-ready.txt")"
  say "pull request ready for review: $pr_url"
fi
finish 0 "$result"

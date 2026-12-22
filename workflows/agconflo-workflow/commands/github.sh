# What the GitHub commands share: a token of the workflow's app and one call of GitHub's API
# (DEC_GITHUB_REACHED_FROM_A_CONTAINER). Each command reads it with "."; it runs nothing by itself.
# Exit status of each command: 0 done; 1 not done, saying why; 2 called without what it needs.

command=$(basename "$0" .sh)
api=https://api.github.com
key=/run/secrets/github

stop() { echo "$command: $1" >&2; exit 1; }
misused() { echo "$command: $1" >&2; exit 2; }

# settings NAME...: ends the command where one of these settings has no text, or an id or a name holds more than such do.
settings() {
  for name in "$@"; do
    eval "value=\${$name:-}"
    [ -n "$value" ] || misused "the setting $name has no text"
    case $value in *[!A-Za-z0-9._/-]* | -* | *..*) misused "the setting $name is no name of GitHub's: $value" ;; esac
    case $name:$value in issue:*[!0-9]* | github_installation:*[!0-9]*) misused "the setting $name is no number: $value" ;; esac
  done
}

dir=$(mktemp -d) || stop "there is no room for its files in /tmp"
trap 'rm -rf "$dir"' EXIT

# as_app REPOSITORY PERMISSIONS: a new token of the app for this repository and these permissions, the bearer of each
# call after it (DEC_APP_TOKEN_NARROWED_TO_ITS_COMMAND).
as_app() {
  settings github_client github_installation
  [ -r "$key" ] || misused "the app's key is not at $key"
  as_now=$(date +%s)
  as_head=$(printf '{"alg":"RS256","typ":"JWT"}' | b64)
  as_claims=$(jq -ncj --arg iss "$github_client" --argjson now "$as_now" '{iat: ($now - 60), exp: ($now + 540), iss: $iss}' | b64)
  as_signature=$(printf '%s.%s' "$as_head" "$as_claims" | openssl dgst -sha256 -sign "$key" 2> /dev/null | b64)
  [ -n "$as_signature" ] || stop "the file at $key is no key that signs"
  bearer=$as_head.$as_claims.$as_signature
  jq -nc --arg name "${1#*/}" --argjson permissions "$2" '{repositories: [$name], permissions: $permissions}' > "$dir/asked.json"
  call POST "app/installations/$github_installation/access_tokens" "$dir/asked.json"
  [ "$status" = 201 ] || stop "GitHub gives the app no token for $1: $(why)"
  bearer=$(field '.token // empty')
  answer=""
  [ -n "$bearer" ] || stop "GitHub's answer holds no token for $1"
}
b64() { openssl base64 -A | tr '+/' '-_' | tr -d '='; }

# issue_free: stops the command where the issue has a branch of a run's, or an open pull request closing it.
issue_free() {
  call GET "repos/$repository/git/matching-refs/heads/$branch"
  [ "$status" = 200 ] || stop "the branches of $repository could not be listed: $(why)"
  [ "$(printf '%s' "$answer" | jq --arg ref "refs/heads/$branch" 'map(select(.ref == $ref)) | length')" = 0 ] ||
    stop "$repository has a branch $branch already: issue $issue has one run at a time"

  page=1
  while :; do
    call GET "repos/$repository/pulls?state=open&per_page=100&page=$page"
    [ "$status" = 200 ] || stop "the open pull requests of $repository could not be listed: $(why)"
    open=$(printf '%s' "$answer" | jq -r --arg closes "Closes $tracker#$issue" \
      'map(select((.body // "") | split("\n") | map(rtrimstr("\r")) | index($closes))) | .[0].number // empty')
    [ -z "$open" ] || stop "pull request $open of $repository is open for issue $issue already"
    [ "$(field length)" = 100 ] || break
    page=$((page + 1))
  done
}

# call METHOD PATH [FILE]: one call of GitHub's API, FILE the JSON it sends; $status and $answer are what came back,
# $status 000 and $trouble where nothing usable did. It is made again where it failed for the moment
# (DEC_GITHUB_CALL_MADE_AGAIN); call_once is for what must not be done twice.
call() { again=yes; attempts "$@"; }
call_once() { again=no; attempts "$@"; }

attempts() {
  method=$1 path=$2 tries=1
  shift 2
  [ $# -eq 0 ] || set -- -H 'Content-Type: application/json' --data-binary "@$1"
  while :; do
    : > "$dir/came"
    answer=$(printf 'Authorization: Bearer %s\n' "$bearer" |
      curl -q -sS --proto '=https' -X "$method" -H @- -H 'Accept: application/vnd.github+json' \
        -H 'X-GitHub-Api-Version: 2022-11-28' --connect-timeout 10 --speed-limit 1 --speed-time 20 --max-time 300 \
        -w "%output{$dir/came}%{http_code}\n%{exitcode}\n%{time_appconnect}\n%header{retry-after}\n%header{x-ratelimit-remaining}\n" \
        "$@" "$api/$path" 2> "$dir/trouble")
    { read -r status; read -r code; read -r connected; read -r after; read -r left; } < "$dir/came"
    trouble="" unsure=no moment=no taken=yes
    if [ "${code:-1}" != 0 ]; then
      status=000 answer=""
      trouble=$(sed 's/^curl: ([0-9]*) //' "$dir/trouble" | tr '\n' ' ')
      [ "$code" = 60 ] || moment=yes
      case $connected in *[1-9]* | '') ;; *) taken=no ;; esac
    elif [ "$status" = 429 ] || { [ "$status" = 403 ] && [ -n "$after$(echo "$left" | grep -x 0)" ]; }; then
      moment=yes taken=no
    else
      case $status in
        500 | 502 | 503 | 504) moment=yes ;;
        2??) printf '%s' "$answer" | jq -e 'type == "object" or type == "array"' > /dev/null 2>&1 ||
          { status=000 trouble="GitHub's answer is no JSON"; } ;;
        *) taken=no ;;
      esac
    fi
    [ "$again" = yes ] || [ "$taken" = no ] || { moment=no; case $status in 2??) ;; *) unsure=yes ;; esac; }
    [ "$moment" = yes ] && [ "$tries" -lt 3 ] || return 0
    wait=$((tries * 2))
    case $after in '' | *[!0-9]*) [ "$left" != 0 ] || return 0 ;; *) wait=$after ;; esac
    [ "$wait" -le 60 ] || return 0
    sleep "$wait"
    tries=$((tries + 1))
  done
}

# field FILTER: what jq's FILTER gives of the last answer, as text.
field() { printf '%s' "$answer" | jq -r "$1" 2> /dev/null; }

# why: what went wrong with the last call, on one line.
why() {
  if [ "$status" = 000 ]; then
    printf '%s' "${trouble:-GitHub did not answer}"
  else
    said=$(field '[.message, (.errors // [] | if type == "array" then .[] else . end | if type == "object" then .message // .code else . end)]
      | map(select(. != null) | tostring) | join("; ")' | tr '\n' ' ' | sed 's/ *$//' | cut -c 1-500)
    printf 'GitHub answered %s%s' "$status" "${said:+: $said}"
    [ -z "$after" ] || printf ' (it asks to wait %s s)' "$after"
  fi
  [ "$unsure" = no ] || printf '; it may have been done all the same, so look before doing it again'
}

# within CHARACTERS: standard input, cut where it is longer than a text of GitHub's may be, saying so.
within() {
  jq -Rsj --argjson most "$1" 'if length <= $most then . else .[:$most - 100] + "\n\n(Cut here: " + (length - $most + 100 | tostring) + " more characters.)" end'
}

# --- the run's branch and its pull request --------------------------------------------------

# plain_clone: ends the command where the clone's own git settings hold more than a plain clone's do; one may name a
# program, which git would run beside the app's key (DEC_NO_PROGRAM_OF_THE_CLONE_BESIDE_THE_KEY).
plain_clone() {
  settings_of=$(git -C project config --local --name-only --list 2> /dev/null) || misused "there is no clone at project"
  odd=$(printf '%s\n' "$settings_of" | grep -vixE \
    'core\.(repositoryformatversion|filemode|bare|logallrefupdates|symlinks|ignorecase|precomposeunicode)|user\.(name|email)|remote\.[^.]+\.(url|fetch)|branch\..+\.(remote|merge)' |
    sort -u | tr '\n' ' ')
  [ -z "$odd" ] || stop "the clone has git settings that could run a program beside the app's key, so nothing was done: $odd"
}

project() {
  git -C project -c user.name="agconflo workflow" -c user.email="workflow@agconflo.invalid" \
    -c commit.gpgsign=false -c core.hooksPath=/dev/null "$@"
}

# pull_request: the one open pull request of the run's branch, its number in $number and itself in $dir/pull.json.
pull_request() {
  call GET "repos/$repository/pulls?state=open&per_page=100&head=${repository%%/*}:$branch"
  [ "$status" = 200 ] || stop "the pull requests of $repository could not be listed: $(why)"
  printf '%s' "$answer" | jq --arg branch "$branch" '[.[] | select(.head.ref == $branch)]' > "$dir/pulls.json"
  case $(jq length "$dir/pulls.json") in
    1) jq '.[0]' "$dir/pulls.json" > "$dir/pull.json" ;;
    0) stop "the branch $branch of $repository has no open pull request" ;;
    *) stop "the branch $branch of $repository has several open pull requests: $(jq -r 'map("#\(.number)") | join(", ")' "$dir/pulls.json")" ;;
  esac
  number=$(jq -r .number "$dir/pull.json")
}

# The blobs a "git diff-tree -r -z" adds, and the request making its new tree on its old one.
blobs_of='split("\u0000") as $f | [range(0; ($f | length) - 1; 2) | $f[.] | split(" ")
  | select(.[4] != "D" and .[1] != "160000") | .[3]] | unique | .[]'
tree_of='split("\u0000") as $f | {base_tree: $base, tree: [range(0; ($f | length) - 1; 2)
  | ($f[.] | split(" ")) as $m | $f[. + 1] as $path
  | (if $m[4] == "D" then ($m[0] | ltrimstr(":")) else $m[1] end) as $mode
  | {path: $path, mode: $mode, type: (if $mode == "160000" then "commit" else "blob" end),
     sha: (if $m[4] == "D" then null else $m[3] end)}]}'

# push_commit COMMIT: the clone's COMMIT as one new commit on the branch's, made and signed by GitHub; its id is then
# in $pushed, the count of files in $files (DEC_WORKFLOW_RUN_COMMITS_AS_ITS_ACCOUNT, DEC_BRANCH_STATE_ASKED_OF_GITHUB).
push_commit() {
  tree=$(project rev-parse --verify --quiet "$1^{tree}") || stop "the clone holds no commit $1"
  project log -1 --format=%B "$1" | jq -Rsj 'sub("\\s+$"; "")' > "$dir/message"
  call GET "repos/$repository/git/ref/heads/$branch"
  [ "$status" = 200 ] || stop "the branch $branch of $repository could not be read: $(why)"
  parent=$(field .object.sha)
  call GET "repos/$repository/git/commits/$parent"
  [ "$status" = 200 ] || stop "the commit $parent of $repository could not be read: $(why)"
  base=$(field .tree.sha)
  project cat-file -e "$base^{tree}" 2> /dev/null ||
    stop "the branch $branch is at $parent, whose files this clone does not hold: somebody else pushed to it, and nothing was pushed"
  if [ "$tree" = "$base" ]; then
    printf '%s' "$answer" | jq -e --rawfile message "$dir/message" '.message == $message' > /dev/null ||
      stop "there is nothing to push: the branch $branch holds these files already"
    pushed=$parent files=0 signed=$(field .verification.verified)
    return 0
  fi
  project diff-tree -r --no-renames -z "$base" "$tree" > "$dir/changes" || stop "the clone's changes could not be listed"
  files=$(jq -Rs 'split("\u0000") | (length - 1) / 2' "$dir/changes")
  jq -rRs "$blobs_of" "$dir/changes" > "$dir/blobs"
  while read -r blob <&3; do
    { printf '{"encoding":"base64","content":"'; project cat-file blob "$blob" | base64 -w 0; printf '"}'; } > "$dir/blob.json"
    call POST "repos/$repository/git/blobs" "$dir/blob.json"
    [ "$status" = 201 ] || stop "a file could not be sent, and nothing was pushed: $(why)"
    [ "$(field .sha)" = "$blob" ] || stop "GitHub holds the file $blob as $(field .sha), and nothing was pushed"
  done 3< "$dir/blobs"
  jq -Rs --arg base "$base" "$tree_of" "$dir/changes" > "$dir/tree.json"
  call POST "repos/$repository/git/trees" "$dir/tree.json"
  [ "$status" = 201 ] || stop "the files could not be put together, and nothing was pushed: $(why)"
  [ "$(field .sha)" = "$tree" ] || stop "GitHub puts the files together as $(field .sha), not as the clone's $tree, and nothing was pushed"
  make_commit "$tree" "$parent"
  jq -n --arg sha "$pushed" '{sha: $sha, force: false}' > "$dir/ref.json"
  call PATCH "repos/$repository/git/refs/heads/$branch" "$dir/ref.json"
  [ "$status" = 200 ] || stop "the branch $branch could not be moved to the new commit $pushed: $(why)"
}

# make_commit TREE PARENT: a commit of the text in $dir/message, its id in $pushed; no branch holds it yet.
make_commit() {
  jq -n --rawfile message "$dir/message" --arg tree "$1" --arg parent "$2" \
    '{message: $message, tree: $tree, parents: [$parent]}' > "$dir/commit.json"
  call POST "repos/$repository/git/commits" "$dir/commit.json"
  [ "$status" = 201 ] || stop "the commit could not be made, and nothing was pushed: $(why)"
  pushed=$(field .sha) signed=$(field .verification.verified)
}

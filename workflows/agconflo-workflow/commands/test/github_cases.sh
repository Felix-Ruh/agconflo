# The cases of the GitHub commands, read by test.sh. Each starts with an issue number of its own, no fault and an empty
# log of requests.

# --- reading an issue

case_read_issue() {
  run read-issue 101
  is 0
  same "the text" "$out" 'A wall "falls" down

It falls.

- `once`


A comment of 2026-12-01:

The first.
Two lines.

A comment of 2026-12-01:

The second.'
  same "the token's reach" "$(body 'POST /app' '.sent | tojson')" '{"permissions":{"issues":"read"},"repositories":["tracker"]}'
}
case_read_issue_of_the_setting() { issue=103; run read-issue; is 0 "No text"; }
case_read_issue_with_a_line_end() { run read-issue "103
"; is 0 "No text"; }
case_read_issue_many_comments() {
  run read-issue 102
  is 0 "comment number 1." "comment number 100." "comment number 101." "comment number 230."
  same "comments" "$(printf '%s\n' "$out" | grep -c '^comment number')" 230
  same "pages asked for" "$(sent 'GET .*/comments')" 3
}
case_read_issue_without_text() {
  run read-issue 103; is 0 "No text" "(The issue has no text but its title.)"
  run read-issue 104; is 0 "(The issue has no text but its title.)" "One." "(GitHub counts 3 comments and gave 1 of them.)"
}
case_read_issue_not_there() {
  run read-issue 999; is 1 "owner/tracker has no issue 999 that the app may read"
  run read-issue 105; is 1 "issue 105 of owner/tracker could not be read: GitHub answered 410: This issue was deleted"
  run read-issue 106; is 1 "106 of owner/tracker is a pull request"
  faults '[{"on": "GET issues/101$", "status": 301, "body": {"message": "Moved Permanently"}}]'
  run read-issue 101; is 1 "issue 101 of owner/tracker was moved to another repository"
}
case_read_issue_called_wrongly() {
  issue=""; run read-issue; is 2 "an issue is named by its number, not ''"
  run read-issue "../pulls"; is 2 "not '../pulls'"
  tracker=""; run read-issue 101; is 2 "the setting tracker has no text"
  tracker='owner/tracker?x=$(id)'; run read-issue 101; is 2 "the setting tracker is no name of GitHub's"
  same "requests" "$(sent '')" 0
}
case_read_issue_comments_lost() {
  faults '[{"on": "GET issues/102/comments", "status": 403, "body": {"message": "Resource not accessible by integration"}}]'
  run read-issue 102
  is 1 "the comments of issue 102 of owner/tracker could not be read: GitHub answered 403: Resource not accessible"
  lacks "Many words"
}

# --- what may come back from GitHub

case_failed_for_the_moment() {
  for came in 429 500 502 503 504 403; do
    faults '[{"on": "GET issues/103$", "times": 2, "status": '$came', "text": "<html>", "headers": {"Retry-After": "0"}}]'
    : > "$top/stub/requests.log"
    run read-issue 103
    is 0 "No text"
    same "tries at $came" "$(sent 'GET .*issues/103"')" 3
  done
}
case_failed_three_times() {
  faults '[{"on": "GET issues/103$", "times": 9, "status": 502, "text": "<html>oh</html>"}]'
  before='date +%s > /tmp/from; '
  run read-issue 103
  is 1 "issue 103 of owner/tracker could not be read: GitHub answered 502"
  same "tries" "$(sent 'GET .*issues/103"')" 3
  waited=$(tool sh -c 'echo $(($(date +%s) - $(cat /tmp/from)))')
  [ "$waited" -ge 6 ] || wrong "it waited $waited s, not 2 and 4"
}
case_rate_limit_spent() {
  faults '[{"on": "GET issues/103$", "times": 9, "status": 403, "body": {"message": "API rate limit exceeded"}, "headers": {"X-RateLimit-Remaining": "0"}}]'
  run read-issue 103
  is 1 "GitHub answered 403: API rate limit exceeded"
  same "tries" "$(sent 'GET .*issues/103"')" 1
  faults '[{"on": "GET issues/103$", "times": 9, "status": 429, "body": {"message": "Slow down"}, "headers": {"Retry-After": "3600"}}]'
  run read-issue 103
  is 1 "GitHub answered 429: Slow down (it asks to wait 3600 s)"
}
case_answer_no_json() {
  faults '[{"on": "GET issues/103$", "status": 200, "text": "<html>a proxy</html>"}]'
  run read-issue 103; is 1 "GitHub's answer is no JSON"
  faults '[{"on": "GET issues/103$", "status": 200, "text": ""}]'
  run read-issue 103; is 1 "GitHub's answer is no JSON"
}
case_answer_lost() {
  faults '[{"on": "GET issues/103$", "drop": true}]'
  run read-issue 103
  is 0 "No text"
}
case_answer_late_slow() { run read-issue 107; is 0 "It came."; }
case_nobody_there_slow() {
  out=$(docker run --rm --init --pull never --network "$run-public" --read-only --tmpfs /tmp --cap-drop ALL -u "$user" -w /work \
    --add-host "api.github.com=$subnet.99" -v "$here:/work/workflow:ro" -v "$top/keys:/run/secrets:ro" -e tracker=owner/tracker \
    -e github_client=Iv1.stub -e github_installation=77 "$image" sh workflow/read-issue.sh 101 2>&1)
  status=$?
  is 1 "GitHub gives the app no token for owner/tracker: "
}
case_another_certificate() {
  ca=""
  run read-issue 101
  is 1 "GitHub gives the app no token for owner/tracker: SSL certificate"
  same "requests" "$(sent '')" 0
}

# --- the app's token

case_token_refused() {
  github_client=Iv1.other; run read-issue 101; is 1 "no token for owner/tracker: GitHub answered 401: Integration not found"
  unset github_client
  repository=owner/elsewhere tracker=owner/elsewhere; run read-issue 101; is 1 "GitHub answered 422: There is at least one repository"
}
case_token_of_another_key() {
  mv "$top/keys/github" "$top/keys/away"
  cp "$top/keys/other" "$top/keys/github"; run read-issue 101; is 1 "GitHub answered 401: A JSON web token could not be decoded"
  cp "$top/keys/broken" "$top/keys/github"; run read-issue 101; is 1 "the file at /run/secrets/github is no key that signs"
  mv "$top/keys/github" "$top/keys/used"; run read-issue 101; is 2 "the app's key is not at /run/secrets/github"
  mv "$top/keys/away" "$top/keys/github"
  lacks PRIVATE
}
case_token_missing_in_the_answer() {
  faults '[{"on": "POST access_tokens", "status": 201, "body": {"tokens": "ghs_STUBodd"}}]'
  run read-issue 101
  is 1 "GitHub's answer holds no token for owner/tracker"
  lacks ghs_STUBodd
}
case_token_seen_nowhere() {
  # Looks at every process and file of the container while the command waits for two answers; planted ones it must see.
  watch='i=0; while [ $i -lt 60 ]; do cat /proc/[0-9]*/cmdline /proc/[0-9]*/environ 2>/dev/null | tr "\0" "\n"
    find /tmp -type f -size -400 ! -name watched -exec cat {} + 2>/dev/null; i=$((i + 1)); sleep 0.05; done > /tmp/watched'
  faults '[{"on": "GET issues/103$", "sleep": 1, "after": true}, {"on": "POST access_tokens", "sleep": 1, "after": true}]'
  docker exec -d -u "$user" "$run-tools" sh -c "$watch"
  docker exec -d -u "$user" -e planted=ghs_IN_VARIABLE "$run-tools" sh -c 'echo ghs_IN_FILE > /tmp/planted; sleep 2; : ghs_IN_ARGUMENT'
  run read-issue 103
  is 0 "No text"
  lacks ghs_ eyJ
  sleep 2.5
  seen=$(tool sh -c 'grep -aoE "ghs_[A-Z_]+|eyJ[A-Za-z]{6}" /tmp/watched | sort -u | tr "\n" " "')
  same "what was seen" "$seen" "ghs_IN_ARGUMENT ghs_IN_FILE ghs_IN_VARIABLE "
}

# --- opening the pull request

# opened: opens the run's pull request and keeps its number in $number.
opened() { run open-pull-request; is 0; number=$out; }
# begun: a clone as it was at the start of the run.
begun() { git_p checkout -q -f -B main "$(git_p rev-list --max-parents=0 HEAD)" && git_p clean -ffdqx && git_p update-ref -d refs/agconflo/plan; }

case_open() {
  begun
  opened
  case $number in '' | *[!0-9]*) wrong "it prints '$number', not a number" ;; esac
  head=".heads[\"refs/heads/workflow/issue-$issue\"]"
  same "the pull request" "$(state ".pulls[\"$number\"] | [.draft, .state, .head, .base, .title] | tojson")" \
    "[true,\"open\",\"workflow/issue-$issue\",\"main\",\"The Agconflo workflow's work on issue $issue\"]"
  same "its first line" "$(state ".pulls[\"$number\"].body | split(\"\n\")[0]")" "Closes owner/tracker#$issue"
  same "the commit" "$(state "$head | [.message, .parents, .tree] | tojson")" \
    "[\"Open the Agconflo workflow's work on issue $issue\",[\"$(git_p rev-parse HEAD)\"],\"$(git_p rev-parse 'HEAD^{tree}')\"]"
  same "the clone" "$(git_p status --porcelain)$(git_p rev-list --count HEAD)" 1
  same "the token's reach" "$(body 'POST /app' '.sent | tojson')" '{"permissions":{"contents":"write","pull_requests":"write"},"repositories":["project"]}'
}
case_open_twice() {
  begun
  opened
  run open-pull-request
  is 1 "owner/project has a branch workflow/issue-$issue already"
  same "pull requests" "$(state "[.pulls[] | select(.head == \"workflow/issue-$issue\")] | length")" 1
}
case_open_beside_another() {
  begun
  issue=9007
  run open-pull-request
  is 1 "pull request 7 of owner/project is open for issue 9007 already"
  same "changes made" "$(sent 'POST /repos')" 0
  same "pages asked for" "$(sent 'GET .*/pulls')" 2
}
case_issue_free() {
  begun
  run issue-free
  is 0
  same "what it prints" "$out" ""
  same "the token's reach" "$(body 'POST /app' '.sent | tojson')" '{"permissions":{"contents":"read","pull_requests":"read"},"repositories":["project"]}'
  opened
  run issue-free
  is 1 "owner/project has a branch workflow/issue-$issue already"
  issue=9007
  run issue-free
  is 1 "pull request 7 of owner/project is open for issue 9007 already"
  issue=""; run issue-free; is 2 "the setting issue has no text"
}
case_open_on_a_base_not_there() {
  begun
  git_p commit -q --allow-empty -m "Known here alone"
  run open-pull-request
  is 1 "is not on owner/project, so no branch can start from it"
  same "changes made" "$(sent 'POST /repos')" 0
  begun
}
case_open_refused() {
  begun
  base_branch=absent
  run open-pull-request
  is 1 "the pull request could not be opened: GitHub answered 422: Validation Failed; invalid" "delete it before the next run"
}
case_open_answer_lost() {
  begun
  faults '[{"on": "POST /repos/owner/project/pulls$", "after": true, "drop": true, "times": 9}]'
  run open-pull-request
  is 1 "it may have been done all the same, so look before doing it again"
  same "pull requests" "$(state "[.pulls[] | select(.head == \"workflow/issue-$issue\")] | length")" 1
  same "tries" "$(sent 'POST /repos/owner/project/pulls"')" 1
}
case_open_called_wrongly() {
  base_branch=""; run open-pull-request; is 2 "the setting base_branch has no text"
  unset base_branch
  branch="a..b"; run open-pull-request; is 2 "the setting branch is no name of GitHub's"
  branch="-x"; run open-pull-request; is 2 "the setting branch is no name of GitHub's"
  issue="5b" branch="x"; run open-pull-request; is 2 "the setting issue is no number: 5b"
}

# --- pushing the plan

plan='Approach	one

- a `tick` and "quotes"

	- nested'

case_push_plan() {
  begun
  opened
  mkdir -p "$top/project/docs/evidence"
  echo found > "$top/project/docs/evidence/new.rst"
  echo stray > "$top/project/stray.txt"
  run push-plan "$plan"
  is 0 "pushed the plan in PR_$number to workflow/issue-$issue as " "files changed: 2, signed: true" "changed in the clone and not pushed:" "?? stray.txt"
  head=".heads[\"refs/heads/workflow/issue-$issue\"]"
  same "the files pushed" "$(state "$head.tree")" "$(git_p rev-parse 'HEAD^{tree}')"
  same "the message" "$(state "$head.message")" "Plan the Agconflo workflow's work on issue $issue"
  same "the evidence" "$(state "$head.files[\"docs/evidence/new.rst\"][0]")" 100644
  same "the stray file" "$(state "$head.files[\"stray.txt\"]")" null
  same "the need" "$(git_p show HEAD:docs/pull-requests.rst | sed -n '9,$p')" ".. pull_request:: The Agconflo workflow's work on issue $issue
   :id: PR_$number
   :issues: owner/tracker#$issue

   The plan its run made, as its steps wrote it::

     Approach        one

     - a \`tick\` and \"quotes\"

             - nested"
  same "whose commit the clone's is" "$(git_p log -1 --format='%an <%ae>')" "agconflo workflow <workflow@agconflo.invalid>"

  commits=$(state .commits)
  run push-plan "$plan"
  is 0 "files changed: 0"
  same "commits after the same again" "$(state .commits)" "$commits"
  marked=$(git_p rev-parse refs/agconflo/plan)
  same "the commit marked as the plan's" "$marked" "$(git_p rev-parse HEAD)"
  run push-plan "Another approach"
  is 0 "files changed: 1"
  same "the commit marked after another plan" "$(git_p rev-parse refs/agconflo/plan)" "$(git_p rev-parse HEAD)"
  same "what it stands on" "$(git_p rev-parse refs/agconflo/plan~1)" "$marked"
  same "the need's plan" "$(git_p show HEAD:docs/pull-requests.rst | tail -n 1)" "     Another approach"

  # A plan made after work reaches GitHub without that work.
  echo worked > "$top/project/worked.txt"
  git_p add worked.txt && git_p commit -q -m "wip change: worked"
  marked=$(git_p rev-parse refs/agconflo/plan) worked=$(git_p rev-parse HEAD)
  run push-plan "A second attempt's approach"
  is 0 "files changed: 1"
  same "the files pushed" "$(state "$head.tree")" "$(git_p rev-parse 'refs/agconflo/plan^{tree}')"
  same "the work among them" "$(state "$head.files[\"worked.txt\"]")" null
  same "what the plan stands on" "$(git_p rev-parse refs/agconflo/plan~1)" "$marked"
  same "where the work stands" "$(git_p rev-parse HEAD~1)" "$worked"
  begun
}
case_push_plan_after_a_failure() {
  begun
  opened
  faults '[{"on": "PATCH /git/refs/", "times": 9, "status": 500, "body": {"message": "Server Error"}, "headers": {"Retry-After": "0"}}]'
  run push-plan "$plan"
  is 1 "the branch workflow/issue-$issue could not be moved to the new commit" "GitHub answered 500: Server Error"
  faults '[]'
  run push-plan "$plan"
  is 0 "files changed: 1"
  same "the files pushed" "$(state ".heads[\"refs/heads/workflow/issue-$issue\"].tree")" "$(git_p rev-parse 'HEAD^{tree}')"
  begun
}
case_push_plan_over_anothers() {
  begun
  opened
  faults '[{"on": "GET /git/ref/", "status": 200, "body": {"object": {"sha": "'"$(cat "$top/stub/foreign")"'"}}}]'
  run push-plan "$plan"
  is 1 "somebody else pushed to it, and nothing was pushed"
  same "blobs sent" "$(sent 'POST .*/git/blobs')" 0

  # The branch moves between the look at it and the push.
  faults '[]'
  was=$(state ".heads[\"refs/heads/workflow/issue-$issue\"].sha")
  run push-plan "$plan"
  is 0
  now=$(state ".heads[\"refs/heads/workflow/issue-$issue\"].sha")
  echo later > "$top/project/docs/later.rst"
  faults '[{"on": "GET /git/ref/", "status": 200, "body": {"object": {"sha": "'"$was"'"}}}]'
  run push-plan "$plan"
  is 1 "could not be moved to the new commit" "GitHub answered 422: Update is not a fast forward"
  same "the branch" "$(state ".heads[\"refs/heads/workflow/issue-$issue\"].sha")" "$now"
  begun
}
case_push_plan_called_wrongly() {
  run push-plan ""; is 2 "there is no plan to push"
  run push-plan "
  "; is 2 "there is no plan to push"
  begun
  run push-plan "$plan"; is 1 "the branch workflow/issue-$issue of owner/project has no open pull request"
  same "the clone" "$(git_p status --porcelain)" ""
}

# --- pushing the work

message='Say "it" plainly, $HOME and `all`

A line with a \ backslash, 100 % and é.

- before: "x"
- after:  '"'y'"'

Co-Authored-By: nobody'

# worked: a commit of every kind of change on the clone's HEAD.
worked() {
  tool sh -c 'cd project && printf "#!/bin/sh\necho \"\\\\n\"\n" > src/run.sh && chmod 755 src/run.sh && chmod 755 src/script.sh &&
    rm src/deep/gone.txt && printf "\377\376\000\r\n" > src/data.bin && ln -sfn data.bin src/link && : > src/empty &&
    mkdir -p "a \"b\"" && printf "é\n" > "a \"b\"/ünï code.txt" && mv src/kept.txt src/moved.txt'
  git_p add -A
  git_p update-index --add --cacheinfo 160000,1111111111111111111111111111111111111111,module
  git_p commit -q -m "$message"
  tool mkdir -p project/module
}
case_push_work() {
  begun
  opened
  run push-plan "$plan"
  planned=$(state ".heads[\"refs/heads/workflow/issue-$issue\"].sha")
  worked
  : > "$top/stub/requests.log"
  run push-work "$(git_p rev-parse HEAD)
"
  is 0 "pushed the work to workflow/issue-$issue as " "files changed: 10, signed: true" \
    "pull request $number is ready for review: https://github.com/owner/project/pull/$number"
  lacks "in no commit pushed"
  head=".heads[\"refs/heads/workflow/issue-$issue\"]"
  same "the files pushed" "$(state "$head.tree")" "$(git_p rev-parse 'HEAD^{tree}')"
  same "their modes" "$(state "$head.files | [.[\"src/run.sh\", \"src/script.sh\", \"src/link\", \"module\", \"src/data.bin\"][0], .[\"src/deep/gone.txt\"]] | tojson")" \
    '["100755","100755","120000","160000","100644",null]'
  same "what it stands on" "$(state "$head.parents | tojson")" "[\"$planned\"]"
  same "the message" "$(state "$head.message")" "$message"
  same "the pull request" "$(state ".pulls[\"$number\"] | [.draft, .state, .title] | tojson")" '[false,"open","Say \"it\" plainly, $HOME and `all`"]'
  same "its description" "$(state ".pulls[\"$number\"].body")" "Closes owner/tracker#$issue

$(printf '%s' "$message" | sed '1,2d')"
  same "merges" "$(sent '.*merge')" 0
  begun
}
case_push_work_with_nothing_new() {
  begun
  opened
  git_p commit -q --allow-empty -m "Nothing"
  run push-work
  is 1 "there is nothing to push: the branch workflow/issue-$issue holds these files already"
  same "still a draft" "$(state ".pulls[\"$number\"].draft")" true
  begun
}
case_push_work_after_a_failure() {
  begun
  opened
  worked
  faults '[{"on": "POST /graphql", "status": 502, "text": "<html>"}]'
  run push-work
  is 1 "is pushed, but pull request $number could not be marked ready: GitHub answered 502; it may have been done"
  commits=$(state .commits)
  faults '[{"on": "POST /graphql", "status": 200, "body": {"data": null, "errors": [{"message": "Resource not accessible by integration"}]}}]'
  run push-work
  is 1 "could not be marked ready: GitHub answered 200: Resource not accessible by integration"
  run push-work
  is 0 "files changed: 0, signed: true" "is ready for review"
  run push-work
  is 0 "is ready for review"
  same "times it was asked to be made ready" "$(sent 'POST /graphql')" 3
  same "commits" "$(state .commits)" "$commits"
  same "draft" "$(state ".pulls[\"$number\"].draft")" false
  begun
}
case_push_work_not_taken() {
  begun
  opened
  worked
  was=$(state ".heads[\"refs/heads/workflow/issue-$issue\"].sha")
  faults '[{"on": "POST /git/blobs", "status": 422, "body": {"message": "Input is too large"}}]'
  run push-work; is 1 "a file could not be sent, and nothing was pushed: GitHub answered 422: Input is too large"
  faults '[{"on": "POST /git/blobs", "status": 201, "body": {"sha": "0000"}}]'
  run push-work; is 1 "as 0000, and nothing was pushed"
  faults '[{"on": "POST /git/trees", "status": 201, "body": {"sha": "0001"}}]'
  run push-work; is 1 "GitHub puts the files together as 0001, not as the clone's" "nothing was pushed"
  faults '[{"on": "POST /git/commits", "status": 404, "body": {"message": "Not Found"}}]'
  run push-work; is 1 "the commit could not be made, and nothing was pushed: GitHub answered 404: Not Found"
  same "the branch" "$(state ".heads[\"refs/heads/workflow/issue-$issue\"].sha")" "$was"
  same "still a draft" "$(state ".pulls[\"$number\"] | [.draft, .title] | tojson")" "[true,\"The Agconflo workflow's work on issue $issue\"]"
  begun
}
case_push_work_too_long() {
  begun
  opened
  echo more >> "$top/project/src/kept.txt"
  { printf '%0300d\n\n' 7; head -c 70000 /dev/zero | tr '\0' z; echo; } > "$top/message"
  git_p commit -q -a -F "$top/message"
  run push-work
  is 0
  same "the title's length" "$(state ".pulls[\"$number\"].title | length")" 256
  same "the description's end" "$(state ".pulls[\"$number\"].body[-40:]" | tail -n 1 | grep -c 'more characters.)')" 1
  same "the commit's message" "$(state ".heads[\"refs/heads/workflow/issue-$issue\"].message | length")" 70302
  begun
}
case_push_work_called_wrongly() {
  begun
  opened
  run push-work "$(printf '%040d' 5)"; is 1 "the clone holds no commit 0000000000000000000000000000000000000005"
  run push-work "--all"; is 2 "'--all' names no commit"
  run push-work 'HEAD;id'; is 2 "names no commit"
  issue=8888; run push-work; is 1 "the branch workflow/issue-8888 of owner/project has no open pull request"
}

case_clone_that_runs_a_program() {
  begun
  opened
  worked
  for named in core.fsmonitor core.hookspath filter.x.clean diff.external include.path core.sshcommand; do
    cp "$top/project/.git/config" "$top/config"
    git_p config "$named" 'touch /tmp/ran; false'
    : > "$top/stub/requests.log"
    run push-work; is 1 "git settings that could run a program beside the app's key, so nothing was done: $named"
    run push-plan "$plan"; is 1 "nothing was done: $named"
    run open-pull-request; is 1 "nothing was done: $named"
    same "requests with $named" "$(sent '')" 0
    cp "$top/config" "$top/project/.git/config"
  done
  tool test -e /tmp/ran && wrong "the program was run"
  git_p remote add origin https://github.com/owner/project.git
  git_p config branch.issue/work.remote origin
  run push-work; is 0
  git_p config --unset branch.issue/work.remote
  git_p remote remove origin
  begun
}

case_submodule_that_runs_a_program() {
  begun
  opened
  worked
  below="$top/project/module"
  git_p init -q "$below"
  (cd "$below" && GIT_CONFIG_GLOBAL=/dev/null git -c user.name=t -c user.email=t@t.invalid commit -q --allow-empty -m Below &&
    GIT_CONFIG_GLOBAL=/dev/null git config core.fsmonitor 'touch /tmp/ran-below; false')
  run push-plan "$plan"; is 0
  run push-work; is 0
  tool test -e /tmp/ran-below && wrong "the program was run"
  tool git -C project status --porcelain > /dev/null 2>&1
  tool test -e /tmp/ran-below || wrong "a plain git status does not run it either, so this shows nothing"
  begun
}

# --- searching the tracker

case_search_issues() {
  run search-issues "zebra hippopotamus"
  is 0
  same "the list" "$out" "#201 Zebra crossing   lost (closed)

A   in the text.
zebra${rs}#202 Another zebra (open)

$(printf '%4000s' '' | tr ' ' y)
(cut here, 1000 more characters)"
  same "the token's reach" "$(body 'POST /app' '.sent | tojson')" '{"permissions":{"issues":"read"},"repositories":["tracker"]}'
}
case_search_issues_eight() {
  run search-issues ostrich
  is 0 "#301 Ostrich 301 (open)"
  same "issues" "$(printf '%s' "$out" | tr "$rs" '\n' | grep -c '^#')" 8
}
case_search_issues_none() { run search-issues "hippopotamus"; is 0; same "the list" "$out" ""; }
case_search_issues_words() {
  run search-issues 'repo:other/place "two words" -wall OR and NOT is:pr DEC_X-1. two é5 seventh'
  is 0
  same "what is asked" "$(body 'GET /search' .query.q)" 'repo:owner/tracker is:issue repo OR other OR place OR two OR words OR wall'
  : > "$top/stub/requests.log"
  run search-issues "DEC_X-1. é5 $(printf '%050d' 0)"
  same "what is asked" "$(body 'GET /search' .query.q)" "repo:owner/tracker is:issue DEC_X-1 OR é5 OR $(printf '%040d' 0)"
  run search-issues ' -- "" OR '; is 2 "there are no words to search for"
}
case_search_issues_failed() {
  faults '[{"on": "GET /search", "status": 422, "body": {"message": "Validation Failed", "errors": [{"message": "The search is longer than 256 characters."}]}}]'
  run search-issues zebra; is 1 "owner/tracker could not be searched: GitHub answered 422: Validation Failed; The search is longer than 256 characters."
  faults '[{"on": "GET /search", "times": 9, "status": 200, "body": {"total_count": 0, "incomplete_results": true, "items": []}}]'
  run search-issues zebra; is 1 "GitHub gave up on searching owner/tracker before its end, three times"
  faults '[{"on": "GET /search", "status": 200, "body": {"total_count": 0, "incomplete_results": true, "items": []}}]'
  run search-issues giraffe; is 0 "#203 Giraffe (open)"
}

# --- filing an issue

case_file_issue() {
  run file-issue '  A "title"
of two lines ' '**What.** One.

```
$ x "y"
```
' '**When.** Two.'
  is 0
  case $out in '' | *[!0-9]*) wrong "it prints '$out', not a number" ;; esac
  same "the issue" "$(state ".issues[\"$out\"] | tojson")" '{"body":"**What.** One.\n\n```\n$ x \"y\"\n```\n\n\n**When.** Two.","title":"A \"title\" of two lines"}'
  same "the token's reach" "$(body 'POST /app' '.sent | tojson')" '{"permissions":{"issues":"write"},"repositories":["tracker"]}'
}
case_file_issue_answer_lost() {
  faults '[{"on": "POST /repos/owner/tracker/issues$", "after": true, "drop": true, "times": 9}]'
  run file-issue "Filed once" "text"
  is 1 "the issue 'Filed once' could not be filed in owner/tracker" "it may have been done all the same"
  same "issues filed" "$(state '[.issues[] | select(.title == "Filed once")] | length')" 1
  faults '[{"on": "POST /repos/owner/tracker/issues$", "after": true, "status": 502, "text": "", "times": 9}]'
  run file-issue "Filed once more" "text"
  is 1 "GitHub answered 502; it may have been done all the same"
  same "issues filed" "$(state '[.issues[] | select(.title == "Filed once more")] | length')" 1
}
case_file_issue_answer_late_slow() { run file-issue "Slow to file" "text"; is 1 "it may have been done all the same"; }
case_file_issue_not_taken() {
  faults '[{"on": "POST /repos/owner/tracker/issues$", "status": 403, "times": 2, "body": {"message": "You have exceeded a secondary rate limit"}, "headers": {"Retry-After": "0"}}]'
  run file-issue "Filed at last" "text"
  is 0
  same "issues filed" "$(state '[.issues[] | select(.title == "Filed at last")] | length')" 1
  faults '[{"on": "POST /repos/owner/tracker/issues$", "status": 410, "body": {"message": "Issues are disabled for this repo"}}]'
  run file-issue "Never filed" "text"
  is 1 "GitHub answered 410: Issues are disabled for this repo"
  lacks "it may have been done"
}
case_file_issue_too_long() {
  run file-issue "$(printf '%0300d' 0)" "$(printf '%070000d' 0)"
  is 0
  same "lengths" "$(state ".issues[\"$out\"] | [(.title | length), (.body | length <= 65536), (.body | test(\"Cut here: [0-9]+ more\"))] | tojson")" '[256,true,true]'
}
case_file_issue_called_wrongly() {
  run file-issue "A title"; is 2 "an issue needs a title and a text"
  run file-issue " " "text"; is 2 "an issue needs a title and a text"
  run file-issue "A title" "
 "; is 2 "the issue 'A title' has no text"
}

# --- commenting on a draft

case_comment() {
  begun
  opened
  : > "$top/stub/requests.log"
  run comment 'It "stopped" here:
`why`'
  is 0
  same "what it prints" "$out" ""
  same "the comment" "$(state ".pulls[\"$number\"].comments | tojson")" '["It \"stopped\" here:\n`why`"]'
  same "the token's reach" "$(body 'POST /app' '.sent | tojson')" '{"permissions":{"pull_requests":"write"},"repositories":["project"]}'
}
case_comment_on_no_draft() {
  begun
  opened
  worked
  run push-work
  run comment "too late"
  is 1 "pull request $number of owner/project is no draft"
  same "comments" "$(state ".pulls[\"$number\"].comments | length")" 0
  run comment " "; is 2 "there is no text to comment with"
  begun
}


# --- recording what went wrong in a pull request of its own

# went_wrong: the run's work on its branch, and beside it, on the code the run started from, the commit saying why it was wrong.
went_wrong() {
  begun
  opened
  start=$(git_p rev-parse HEAD)
  git_p commit -q --allow-empty -m "wip change: the work"
  git_p checkout -q --detach "$start"
  echo "It adds twice." > "$top/project/src/wrong.txt"
  git_p add -A
  GIT_COMMITTER_DATE="2026-12-22T01:02:03Z" git_p commit -q -m "Record why the change for issue $issue was found wrong" -m "It adds twice." -m WRONG_1
  git_p update-ref refs/agconflo/wrong HEAD
  git_p checkout -q main
  own=workflow/issue-$issue-wrong-turn-20261222-010203
  kept_head=".heads[\"refs/heads/$own\"]"
}
# recorded: how many pull requests the record's branch has, their number, whether a draft, their state and base.
recorded() { state "[.pulls | to_entries[] | select(.value.head == \"$own\") | [.key, .value.draft, .value.state, .value.base]] | tojson"; }

case_record_went_wrong() {
  went_wrong
  before='TZ=UTC; export TZ; '
  run record-in-its-own-pr
  is 0 "recorded in pull request "
  its=${out##* }
  same "its pull request" "$(recorded)" "[[\"$its\",false,\"open\",\"main\"]]"
  [ "$its" != "$number" ] || wrong "it is the run's own pull request"
  same "its title" "$(state ".pulls[\"$its\"].title")" "Record why the change for issue $issue was found wrong"
  body=$(state ".pulls[\"$its\"].body")
  case $body in *"on owner/tracker#$issue made a change in #$number and found it wrong."*"It adds twice."*) ;; *) wrong "its description is: $body" ;; esac
  case $body in *Closes*) wrong "it closes the issue" ;; esac
  same "its files" "$(state "$kept_head.tree")" "$(git_p rev-parse 'refs/agconflo/wrong^{tree}')"
  same "what it stands on" "$(state "$kept_head.parents | tojson")" "[\"$start\"]"
  same "the run's branch" "$(state ".heads[\"refs/heads/workflow/issue-$issue\"].tree")" "$(git_p rev-parse "$start^{tree}")"
  same "the run's pull request" "$(state ".pulls[\"$number\"] | [.draft, .state] | tojson")" '[true,"open"]'
  commits=$(state .commits)
  run record-in-its-own-pr
  is 0 "recorded in pull request $its"
  same "done once" "$(recorded | jq length):$(state .commits)" "1:$commits"
  begun
}
case_record_went_wrong_after_a_failure() {
  went_wrong
  before='TZ=UTC; export TZ; '
  faults '[{"on": "POST /git/trees", "status": 502, "text": "<html>"}, {"on": "POST /git/trees", "status": 502, "text": "<html>"}, {"on": "POST /git/trees", "status": 502, "text": "<html>"}]'
  run record-in-its-own-pr
  is 1 "nothing was pushed"
  faults '[{"on": "POST /pulls$", "status": 422, "body": {"message": "Validation Failed"}}]'
  run record-in-its-own-pr
  is 1 "the pull request could not be opened: GitHub answered 422" "The branch $own holds the record"
  run record-in-its-own-pr
  is 0 "recorded in pull request "
  same "its pull requests" "$(recorded | jq length)" 1
  same "its files" "$(state "$kept_head.tree")" "$(git_p rev-parse 'refs/agconflo/wrong^{tree}')"
  begun
}
case_record_went_wrong_called_wrongly() {
  begun
  opened
  git_p update-ref -d refs/agconflo/wrong
  run record-in-its-own-pr; is 2 "the clone holds no refs/agconflo/wrong"
  went_wrong_nowhere=8889
  git_p update-ref refs/agconflo/wrong HEAD
  run record-in-its-own-pr; is 2 "refs/agconflo/wrong starts from no commit"
  git_p commit -q --allow-empty -m x && git_p update-ref refs/agconflo/wrong HEAD
  git_p config core.fsmonitor "touch /tmp/run"
  run record-in-its-own-pr; is 1 "so nothing was done: core.fsmonitor"
  git_p config --unset core.fsmonitor
  issue=$went_wrong_nowhere
  run record-in-its-own-pr; is 1 "has no open pull request"
  git_p update-ref -d refs/agconflo/wrong
  begun
}

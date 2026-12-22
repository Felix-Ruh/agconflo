#!/bin/sh
# Hold that no run has the issue yet: fails naming the branch or the open pull request it has. The launcher asks before a
# run begins (DEC_ISSUE_HAS_ONE_RUN); prints nothing.
# Usage: sh workflow/issue-free.sh; settings issue, tracker, repository, branch and the app's ids.

. "$(dirname "$0")/github.sh"

settings issue tracker repository branch
as_app "$repository" '{"contents":"read","pull_requests":"read"}'
issue_free

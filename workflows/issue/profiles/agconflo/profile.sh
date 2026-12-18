# How Agconflo itself is built and checked (WORKFLOW_ISSUE): its whole commit hook, failing where it skips a gate.
# Read by run.sh, which sets profile_dir to this file's folder; the commands run in /work, the project at project,
# all but TRACKER, which runs on the host.
IMAGE=$(cat "$profile_dir/../../.local/image-$(docker info --format '{{.ID}}' 2>/dev/null)" 2>/dev/null) \
  || { echo "profile: no tool image for this Docker daemon yet; run sh workflows/issue/prepare.sh first" >&2; exit 2; }
BUILD="cd project && cargo build --workspace --all-targets --quiet"
GATE="cd project && git add -A && { sh .githooks/pre-commit > /tmp/gate.txt 2>&1; s=\$?; cat /tmp/gate.txt; [ \$s = 0 ] && ! grep -qE 'skipping the docs gate|skipping ubc format|skipping the Cypher gates|skipping fmt, clippy and tests|using cargo test instead' /tmp/gate.txt; }"
NOTES="../../../../README.md"
CACHE=${AGCONFLO_ISSUE_CACHE:-$HOME/.cache/agconflo-issue}
STEP_SECONDS=1800
NETWORK=true
HOSTS="github.com"
COPY="tools/ubc tools/cargo-nextest"
ORIGIN="https://github.com/Felix-Ruh/agconflo.git"
ENGINE="docker@sha256:4dda1d83098d4c558ba4699e172b396c85b8c1f93e2f7bd8ad58ab266d902b34"
ENGINE_IMAGES="alpine@sha256:294b683cb724975bec92580e1e685676bd4b50bda910ddb8c51d4cabeaec77e6 python@sha256:cea0e6040540fb2b965b6e7fb5ffa00871e632eef63719f0ea54bca189ce14a6 $ENGINE"
GRAPH='cd project && tools/ubc query cypher --project docs --strict --no-cache "$1"'
GRAPH_FILES=docs
GRAPH_CHECK='cd project && tools/ubc format --preview docs > /dev/null 2>&1; cd docs && ../tools/ubc check --deny warning > /tmp/graph-check.txt 2>&1; s=$?; grep -v "^Building index\|^Processing" /tmp/graph-check.txt | tail -n 40; cd .. && sh scripts/cypher-gates.sh > /tmp/graph-gates.txt 2>&1 || s=1; grep -v "^cypher-gates: ok " /tmp/graph-gates.txt | tail -n 10; { git add -A && sh scripts/change-records.sh --staged-since refs/issue/base; } > /tmp/graph-records.txt 2>&1 || s=1; tail -n 5 /tmp/graph-records.txt; exit $s'
GRAPH_KEPT="stkh_req dec evd test_run rule activity pull_request"
GRAPH_STATUS="dec_status"
IMPACT='cd project && sh scripts/impact.sh "$1" > /tmp/impact.txt 2>&1; s=$?; grep -v "^Could not use the project cache" /tmp/impact.txt; exit $s'
TRACKER='gh issue view "$1" -R Felix-Ruh/agconflo-issues --json title,body,comments --jq ".title + \"\n\n\" + .body + ([.comments[] | \"\n\nA comment of \" + .createdAt[0:10] + \":\n\n\" + .body] | join(\"\"))"'
RECORD="A change record is a decision inserted in docs/decisions/changes.rst, its id DEC_CHANGE_ and the requirement's subject, naming the requirement and stating how it is to read and why, resting by supported_by on an evidence inserted in docs/evidence/changes.rst, its id EVD_IMPACT_ and the same subject, whose body holds each row impact printed with a verdict: it holds as it stands, or it changes with the requirement in this run."

# How Agconflo itself is worked on by the workflow (WORKFLOW_AGCONFLO). run.sh reads it with ".", profile_dir set to
# this folder, which a run is granted read-only as /work/profile; the commands run in /work, the project at project.

IMAGE=${AGCONFLO_TOOLS_IMAGE:-$(cat "$profile_dir/../../.local/image-$(docker info --format '{{.ID}}' 2> /dev/null)" 2> /dev/null)}
[ -n "$IMAGE" ] ||
  { echo "profile: no tool image for this Docker daemon yet; run sh workflows/agconflo-workflow/prepare.sh first" >&2; exit 2; }
CACHE=${AGCONFLO_WORKFLOW_CACHE:-$HOME/.cache/agconflo-workflow}
STEP_SECONDS=1800
HOSTS="github.com api.github.com"
COPY="tools/ubc tools/cargo-nextest"
ORIGIN="https://github.com/Felix-Ruh/agconflo.git"
ENGINE="docker@sha256:4dda1d83098d4c558ba4699e172b396c85b8c1f93e2f7bd8ad58ab266d902b34"
ENGINE_IMAGES="alpine@sha256:294b683cb724975bec92580e1e685676bd4b50bda910ddb8c51d4cabeaec77e6 python@sha256:cea0e6040540fb2b965b6e7fb5ffa00871e632eef63719f0ea54bca189ce14a6 $ENGINE"
ENGINE_STORAGE=${AGCONFLO_ENGINE_STORAGE:-}

# On GitHub, and the files of the app a run acts as.
TRACKER="Felix-Ruh/agconflo-issues"
REPOSITORY="Felix-Ruh/agconflo"
BASE_BRANCH="main"
ACCOUNT=${AGCONFLO_WORKFLOW_ACCOUNT:-$HOME/.config/agconflo-workflow}

# The activities whose rules the steps are given, each printed by RULES with its id.
ACTIVITIES="gather plan author_need test implement review record commit"
RULES='sh profile/rules.sh all "$1"'

# What a tool of the workflow is handed under the name in small letters.
BUILD="sh profile/build.sh"
TEST_BUILDS='sh profile/test-builds.sh "$1"'
ALL_TESTS="cd project && tools/cargo-nextest nextest run --workspace --all-targets --no-fail-fast"
GATE="sh profile/gate.sh"
RENEW='cd project && { tools/cargo-nextest nextest run --workspace --all-targets --no-fail-fast > /dev/null 2>&1; sh scripts/import-test-runs.sh; }'
GENERATED="docs/test-runs.json"
GRAPH='sh profile/rows.sh "$1"'
GRAPH_FILES="docs"
GRAPH_CHECK="sh profile/graph-check.sh"
GRAPH_KEPT="stkh_req dec evd wrong_turn test_run rule activity pull_request"
GRAPH_STATUS="dec_status:proposed:superseded"
IMPACT='cd project && sh scripts/impact.sh "$(printf %s "$1" | grep -oE "[A-Z][A-Z0-9]*(_[A-Z0-9]+)+" | head -n 1)"'
MARKERS_IN='sh profile/markers-in.sh "$1"'
REQUIREMENTS_AMONG='sh profile/requirements-among.sh "$1"'
PLACE_OF='sh profile/place-of.sh "$1"'
NEED_TEXT='sh profile/need-text.sh "$1"'
NEEDS_NAMING='sh profile/needs-naming.sh "$1"'
KEPT_OR_TEST='sh profile/kept-or-test.sh "$1"'
SUPERSEDE='sh profile/supersede.sh "$1" "$2" "$3" "$4" "$5" "$6"'
RECORDED_HERE="sh profile/recorded-here.sh"
NEEDS_LACKING='sh profile/needs-lacking.sh "$1"'
RULES_OF_THE_CHANGE="sh profile/rules-of-the-change.sh"
DECISIONS_OF_THE_CHANGE="sh profile/decisions-of-the-change.sh"
UNMARKED="sh profile/unmarked.sh"
RECORD_EVIDENCE='sh profile/record-evidence.sh "$1" "$2" "$3" "$4"'
RECORD_WRONG_TURN='sh profile/record-wrong-turn.sh "$1" "$2"'
RECORD_OF_A_DECISION="It is a need of the type dec, inserted after the decision it is nearest to in subject, so in that one's document. Its id is DEC_ and its subject. Set its statement, one sentence that says what Agconflo or a part of it shall do, with exactly one shall; dec_status proposed; decided_on today's date; decided_in the need of this run's pull request, which is the pull_request whose issues name this issue; and supported_by the evidence named here, where it has an id. Its body says why this was chosen and, of each alternative, the one reason it lost, each thing once, in short plain sentences and at most 1800 characters in all. It names code by the marker that stands at it, an IMPL_ or TRACE_ id, which the graph links to its file and line (its property code_url), and never by a line's number, as lines move. It says nothing of what is still to be done. A decision that stands already, asked of the graph first, one this run recorded among them, is not recorded again."
RECORD_OF_A_SUCCESSOR="That decision stood before this work and keeps its words: another takes its place, a need of the type dec. Its id is DEC_ and what it decides, in capital letters and underscores; its statement one sentence with exactly one shall, its subject the one the old statement has, in at most 240 characters."
RECORD_OF_A_CHANGE="A change record is a decision inserted in docs/decisions/changes.rst, its id DEC_CHANGE_ and the requirement's subject, naming the requirement and stating how it is to read and why, resting by supported_by on an evidence inserted in docs/evidence/changes.rst, its id EVD_IMPACT_ and the same subject, whose body holds each row impact printed with a verdict: it holds as it stands, or it changes with the requirement in this run. The decision has dec_status proposed, decided_on today's date and decided_in the need of this run's pull request."
FORM_OF_AN_ISSUE="What a workflow needs.=What should hold instead, stated so that it holds beyond this one run?
What happens today.=What happens instead: the input, and what the experiment showed?
Done when.=What would show that it is put right?"

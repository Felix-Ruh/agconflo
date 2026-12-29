# How the rotate fixture is worked on: a shell project with a small graph. run.sh reads it with ".", profile_dir set to
# this folder; lay-out.sh puts the stand-ins for GitHub and the web beside it.

IMAGE=${AGCONFLO_TOOLS_IMAGE:-$(cat "$profile_dir/../../../.local/image-$(docker info --format '{{.ID}}' 2> /dev/null)" 2> /dev/null)}
[ -n "$IMAGE" ] ||
  { echo "profile: no tool image for this Docker daemon yet; run sh workflows/agconflo-workflow/prepare.sh first" >&2; exit 2; }
STEP_SECONDS=120
SEARCH=${AGCONFLO_FIXTURE_SEARCH:-false}
TRACKER="example/rotate-issues"
REPOSITORY="example/rotate"
BASE_BRANCH="main"
ACCOUNT=$profile_dir/account
ACTIVITIES="gather plan author_need test implement review record commit"
RULES='sh profile/graph.sh rules "$1"'

BUILD="cd project && sh -n rotate.sh && sh -n tests/run.sh"
TEST_BUILDS='cd project && sh -n rotate.sh && sh -n tests/run.sh &&
  { ! grep -q "# for quotes" tests/run.sh || grep -qF "\"\$dir\"" rotate.sh || { echo "no quotes in rotate.sh"; exit 1; }; }'
ALL_TESTS="cd project && sh tests/run.sh"
GATE="sh profile/gate.sh"
RENEW='cd project && grep -c "^test_" tests/run.sh > tests/count.txt'
GENERATED="tests/count.txt"
GRAPH='sh profile/graph.sh rows "$1"'
GRAPH_FILES="docs"
GRAPH_CHECK="sh profile/graph.sh check"
GRAPH_KEPT="goal dec"
GRAPH_STATUS=""
IMPACT='sh profile/graph.sh impact "$1"'
MARKERS_IN='sh profile/graph.sh markers "$1"'
REQUIREMENTS_AMONG='sh profile/graph.sh requirements "$1"'
PLACE_OF='sh profile/graph.sh places "$1"'
NEED_TEXT='sh profile/graph.sh text "$1"'
NEEDS_NAMING='sh profile/graph.sh naming "$1"'
KEPT_OR_TEST='sh profile/graph.sh sorts "$1"'
SUPERSEDE='sh profile/graph.sh supersede "$1" "$2" "$3" "$4" "$5" "$6"'
RECORDED_HERE="sh profile/graph.sh recorded"
NEEDS_LACKING='sh profile/graph.sh lacking "$1"'
RULES_OF_THE_CHANGE="sh profile/graph.sh rules reviewed"
DECISIONS_OF_THE_CHANGE="sh profile/graph.sh decisions"
UNMARKED="sh profile/graph.sh unmarked"
RECORD_EVIDENCE='sh profile/graph.sh evidence "$1" "$2" "$3"'
RECORD_WRONG_TURN='sh profile/graph.sh wrong "$1" "$2"'
RECORD_OF_A_DECISION="A decision is inserted after DEC_SHELL_ALONE, its id DEC_ and its subject."
RECORD_OF_A_SUCCESSOR="That decision keeps its words, and another takes its place."
RECORD_OF_A_CHANGE="A change record is a decision inserted after DEC_SHELL_ALONE, its id DEC_CHANGE_ and the requirement's subject."
FORM_OF_AN_ISSUE="What happens.=What goes wrong, and with what input?
What should happen.=What should hold instead?"

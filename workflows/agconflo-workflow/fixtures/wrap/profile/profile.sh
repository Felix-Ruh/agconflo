# How the wrap fixture is worked on: a Rust library without a graph. run.sh reads it with ".", profile_dir set to this
# folder; lay-out.sh puts the stand-ins for GitHub beside it.

IMAGE=${AGCONFLO_TOOLS_IMAGE:?the tool image, which fixtures/try.sh and scenarios.sh name}
STEP_SECONDS=300
SEARCH=${AGCONFLO_FIXTURE_SEARCH:-false}
TRACKER="example/wrap-issues"
REPOSITORY="example/wrap"
BASE_BRANCH="main"
ACCOUNT=$profile_dir/account
ACTIVITIES="gather plan author_need test implement review record commit"
RULES='cat profile/rules.txt; : "$1"'

BUILD="cd project && cargo check -q --all-targets"
TEST_BUILDS="cd project && cargo test -q --no-run"
ALL_TESTS="cd project && cargo test -q"
GATE="cd project && cargo test -q"
RECORD_WRONG_TURN='cd project && printf "%s\n\n%s\n" "$1" "$2" >> WRONG-TURNS.md && echo WRONG-TURNS.md'
FORM_OF_AN_ISSUE="What happens.=What goes wrong, and with what input?
What should happen.=What should hold instead?"

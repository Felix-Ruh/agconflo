#!/bin/sh
# The fixture's checks, which fail without a reason on each run of theirs that the file profile/gate-fails names by
# its number, so that a stub run can take the ways after a gate that fails: sh profile/gate.sh

runs=/work/project/.git/gate-runs
echo x >> "$runs"
number=$(wc -l < "$runs")
if grep -qx "$number" profile/gate-fails 2> /dev/null || [ -f /work/project/.git/gate-broken ] || { grep -qx last profile/gate-fails 2> /dev/null && [ -f /work/project/.git/filed ]; }; then
  echo "the gate fails as its scenario says, on run $number"
  exit 1
fi
cd project && sh -n rotate.sh && sh tests/run.sh

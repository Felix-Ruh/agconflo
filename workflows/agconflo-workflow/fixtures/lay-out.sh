#!/bin/sh
# Lay a fixture out for a run (DEC_FIXTURE_LAID_OUT_FOR_BOTH_RUNS): sh fixtures/lay-out.sh FIXTURE FOLDER [--web], its project as
# a repository in FOLDER/source, its profile in FOLDER/profile with the stand-ins for GitHub and, but for --web, for the web.

set -eu

here=$(cd "$(dirname "$0")" && pwd)
fixture=$here/$1 at=$2
[ -d "$fixture/project" ] || { echo "lay-out.sh: there is no fixture $1" >&2; exit 2; }
cp -R "$fixture/project" "$at/source"
cp -R "$fixture/profile" "$at/profile"
mkdir -p "$at/profile/commands" "$at/profile/account"
cp "$here/stand-ins/github/"* "$at/profile/commands/"
[ "${3:-}" = --web ] || cp "$here/stand-ins/web/"* "$at/profile/commands/"
printf 'CLIENT_ID=stub\nINSTALLATION_ID=1\n' > "$at/profile/account/app.env"
echo "no key" > "$at/profile/account/app.pem"
git -C "$at/source" init -q -b main
git -C "$at/source" add -A
git -C "$at/source" -c user.name=t -c user.email=t@t.invalid -c commit.gpgsign=false -c core.hooksPath=/dev/null commit -q -m base

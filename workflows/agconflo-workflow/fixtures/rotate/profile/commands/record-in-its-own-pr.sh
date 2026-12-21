#!/bin/sh
# Stands in for opening a pull request with what went wrong: keeps the commit it would push as text.
. "$(dirname "$0")/github.sh"
git_w rev-parse --verify --quiet refs/agconflo/wrong > /dev/null || { echo "record-in-its-own-pr: the clone holds no refs/agconflo/wrong" >&2; exit 2; }
kept wrong "$(git_w show --format=%B refs/agconflo/wrong)"
echo "recorded in pull request 13"

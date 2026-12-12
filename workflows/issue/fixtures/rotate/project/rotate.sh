#!/bin/sh
# Rotate the log files of one folder: every NAME.log becomes NAME.log.1.
# Usage: sh rotate.sh FOLDER

rotate() {
  dir=$1
  for f in $dir/*.log; do
    [ -e "$f" ] || continue
    mv "$f" "$f.1"
  done
}

if [ $# -ne 1 ]; then
  echo "usage: rotate.sh FOLDER" >&2
  exit 2
fi
if [ ! -d "$1" ]; then
  echo "rotate.sh: no such folder: $1" >&2
  exit 1
fi
rotate "$1"

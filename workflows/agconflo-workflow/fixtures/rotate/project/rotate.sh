#!/bin/sh
# Rotate the log files of one folder: every NAME.log becomes NAME.log.1.
# Usage: sh rotate.sh FOLDER

# @Every log file of a folder renamed,IMPL_ROTATE,impl,[REQ_RENAMES, REQ_KEEPS_THE_REST],[DEC_SHELL_ALONE]
rotate_folder() {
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
rotate_folder "$1"

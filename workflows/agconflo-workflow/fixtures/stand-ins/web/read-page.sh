#!/bin/sh
# Stands in for reading a page; one of the two is not there.
case $1 in
  *posix) echo 'After parameter expansion, field splitting is performed on what stands outside quotes.' ;;
  *) echo "read-page: $1 answers 404" >&2; exit 1 ;;
esac

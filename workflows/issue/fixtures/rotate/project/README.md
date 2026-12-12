# rotate

`sh rotate.sh FOLDER` renames every `NAME.log` in FOLDER to `NAME.log.1`. Other files are left
alone. A folder that does not exist is refused with exit status 1.

Tests: `sh tests/run.sh` from this folder. Each test is a shell function named `test_*` in that
file; the script runs them all and exits with the number that failed.

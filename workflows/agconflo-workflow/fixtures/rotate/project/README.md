# rotate

`sh rotate.sh FOLDER` renames every `NAME.log` in FOLDER to `NAME.log.1`; its function `rotate_folder` does the work.
Other files are left alone. A folder that does not exist is refused with exit status 1.

Tests: `sh tests/run.sh` from this folder, `sh tests/run.sh NAME` for one alone. Each is a shell function named
`test_*` in that file.

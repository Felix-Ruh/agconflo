This project is one POSIX shell script, `rotate.sh`, with its tests in `tests/run.sh`.

- Run the tests with `sh tests/run.sh` from the project folder. Each test is a shell function
  named `test_*` in that file; the runner finds them by name, runs them all and exits with the
  number that failed. A new test is a new function there, written like its neighbours: it makes
  its own folder with `mktemp -d`, uses `check NAME CONDITION...` for what it asserts, and
  removes its folder at the end.
- The script must stay POSIX `sh`: no bash features. `sh -n rotate.sh` checks its syntax.

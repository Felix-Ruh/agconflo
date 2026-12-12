# Rounds

One entry for each round, newest first, as `LEARNING.md` says in step 8. Before the first round
the workflow was tried on its fixtures; those trials are kept here the same way, numbered F1, F2
and so on, and their findings are on the tally sheet like a round's.

## F1: a trial on the fixture `rotate`, 2026-12-12

- **Task:** the fixture's own (`fixtures/rotate/task.md`): the script rotates no log in a folder
  whose name holds a space. Started from the fixture as given, with `run.sh` as it stood.
- **Model:** the local model of `models.toml` on the general preset, about 40 tokens/s while it
  writes; the preset of `models.toml` today writes about 60.
- **How it ended:** exit status 0, committed, with one change that no test was seen to catch. 3 h
  56 min, 617 model calls, 546,000 output tokens; all but about a minute of it in the model.

  | part | runs | time |
  |---|---|---|
  | checks of suspicions | 20 | 104 min |
  | tests for fixes | 4 | 40 min |
  | review questions (`suspect`) | 1, five questions | 39 min |
  | fixes | 5 | 17 min |
  | understand, baseline, reproduction, plan, change | 5 | 17 min |
  | checks again after a fix | 4 | 9 min |
  | planned tests | 8 | 9 min |
  | commit message, revert proofs, final checks | 4 | 1 min |

- **What it did well:** the defect was shown by an experiment with a control case of the model's
  own, in 104 s; the fix was the right one (two quote characters), made at the first try; the
  plan named three rejected approaches with real reasons; ten tests were added and the checks pass
  on the final state; the review found an assertion that can never fail and two that test for a
  file literally named `*.log`; four times a suspicion was confirmed, put right and checked
  again as gone.
- **Findings:** tally entries 1 to 16. The worst is 1: three of the four fixes made in review
  changed behaviour the task never mentioned, and every check passed.
- **Engine needs it gave evidence for:** #11 (the five review questions and the 20 checks are
  independent and ran one after another), #10 (one review question thought for close to ten
  minutes, with nothing able to bound a call), #6 (a step that should only have read wrote files
  that reached the commit), #5 (the reasoning behind a wrong verdict was only in the logger's
  files, not in the run's record), and #1, #2 and #4 (every loop and every "only if" of the run
  is in `run.sh`).
- **Fixed:** nothing. The tally sheet is worked on once the rounds begin (`LEARNING.md`).

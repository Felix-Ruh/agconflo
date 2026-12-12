# Improving this workflow, one round at a time

The workflow is not tuned on a benchmark. It learns from the issues the project really works on:
every issue an agent works by hand is also given to the workflow, the two results are compared,
and the workflow is changed in one place. An issue is used once, when it is new; no old issue is
run again to see whether the workflow has got better at it, because a workflow adjusted until it
passes one old issue has learned that issue.

A **round** is one issue. The agent working the issue by hand runs the round itself and decides
everything in it; nobody is asked.

**The rounds begin once the workflow runs on the engine without the stopgaps its README names.**
That is the maintainer's order of 2026-12-12: first the engine is given what the workflow was
shown to need, then the workflow is rebuilt on it, and only then is the tally sheet worked on.
Until then a change to the workflow is tried on the fixtures, and those trials are kept in
`ROUNDS.md` like rounds. A round on this repository also needs a profile for it
(`profiles/agconflo.sh`), which cannot be written before agconflo's own commit gate can run in a
tool step (`Felix-Ruh/agconflo-issues#7`).

## A round

1. **Start the workflow on the same task, before starting your own work.** The same text, word
   for word, and the same commit to start from:

   ```
   sh workflows/issue/run.sh --task TASK.md --project . --base COMMIT \
      --profile workflows/issue/profiles/agconflo.sh --out RUN_FOLDER
   ```

   It runs in a clone of its own and touches nothing else, so it can run while you work. The
   run folder goes outside the repository. If the model cannot be reached or the machine's
   graphics card is taken, skip the run, say so in `ROUNDS.md`, and work the issue all the same:
   a round that did not happen costs nothing.

2. **Do your own work to the end, and do not look at the run until your change is committed.**
   Not its journal, not its report, not its clone. A result seen early is a result copied.

3. **Read the run.** `report.md` first, then `journal.txt` for where the time went, then the
   clone's commit against your own. Where a step went wrong, read what it was shown and what it
   answered in `records/`, so that the finding names the step and not just the symptom.

4. **Write down every finding as a defect of the workflow**, in words that would hold for
   another issue: "a planned test is written although an existing test already covers its
   case", not "the test for the space in the folder name is a duplicate". What only this issue
   could have shown, and no change to the workflow could have helped, is not a finding. A thing
   the workflow did better than you did is worth a line in `ROUNDS.md` too.

   **A limit of the engine is not a defect of the workflow.** Where the workflow could not be
   written or run the way its work wants, file the need in `Felix-Ruh/agconflo-issues`, in terms
   that hold for any workflow (`AGENTS.md`, "What the work is for"), name it in the round, and
   leave it off the tally sheet: what puts it right is the engine.

5. **Enter each finding in `TALLY.md`.** If the defect is there already, add this round to it;
   if it was marked fixed, it is open again. If it is new, add it. A finding goes on the sheet
   whether or not it will be fixed.

6. **Pick the one worst open defect on the whole sheet, and fix only that one.** Worst is your
   judgement, and you say in `ROUNDS.md` why: how wrong the result gets when it strikes comes
   first, how often it has struck (the sheet's count) weighs in, and a defect seen once that
   ruins a run can outrank one seen three times that costs a minute. It need not be one this
   round found. Everything else stays on the sheet, unfixed: one change at a time is what lets
   the next round show whether that change helped.

7. **Make the fix general, small, and a commit of its own.** It changes the workflow (a
   question's wording, a step added or split, a check `run.sh` makes) and names nothing from
   the issue that showed it. Try it on the fixtures under `fixtures/`, not on the issue: the
   stage alone first, then a whole run. Mark the defect fixed in `TALLY.md`, with the round.

8. **Add the round to `ROUNDS.md`**: the issue, the commit both started from, how the run ended
   and how long it took, the findings, the one fixed and why that one.

## What makes a good fix

- **A smaller step before a longer instruction.** A step that got something wrong was usually
  asked two things at once, or shown more than it needed. Split it, or show it less.
- **Code before a model.** What can be decided by reading an exit status, counting, or comparing
  two texts is moved out of the model's step into `run.sh` or a script.
- **The form before the wording.** If an answer was unusable, give the question a stricter form
  (a word, a sentence, a short list) before rewording it.
- **Nothing for one issue.** A rule that only the issue at hand needs teaches the workflow that
  issue.

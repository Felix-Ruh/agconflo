# The issue workflow

Works one task (an issue: a defect, a change, an addition) from its text to one commit, on a
local model, without a person. It is the way a single issue is handled by hand, as the rules of work
in the requirements graph describe it, cut into steps small enough for a small model.

## The idea

**One step, one question.** A model step is shown only what its question needs, thinks for as
long as it likes, and answers in a form code can read: one word (yes or no, or one of a few
named words), one sentence, a short list, one command, one edit to one file. The thinking is not
passed on; the answer is. An answer in another form is refused with the reason and asked for
again, a few times, and then the step fails. `lib/ask.lua` holds the forms.

**A list is split.** What a step lists (the edits planned, the tests planned, the suspicions
about the finished change) is handled one item at a time, each in a run of its own that knows
nothing of the other items.

**Code does what code can decide.** Applying an edit (only if the text to replace stands in the
file exactly once), running the project's checks, reading an exit status, counting, keeping and
discarding changes, taking a change out again to see that a test fails without it, assembling
the commit message's numbers: none of that is a model's.

**Nothing is believed that was not run.** Today's behaviour is shown by an experiment before
anything is planned. Every suspicion about the change is settled by an experiment, whose
expected result is written down before it runs. A test counts once the checks fail with the
change taken out.

## The stages

Each stage is an agconflo workflow of its own under `stages/`, started by `run.sh`:

| stage | what it does | steps a model takes |
|---|---|---|
| `understand` | what is asked, of what kind, where the code is, how it behaves today, who uses it, which tests and which text describe it, and the task's claim about today as one checkable sentence | 8, five of them reading the project with a shell |
| `check` | one claim, by experiment: find a command, say what it will show, run it, read whether it ran and what it showed; up to three attempts | 5 for each attempt |
| `plan` | the approach, what was rejected, the edits in order, tests of three kinds (catching, positive, negative), pitfalls, and what the plan assumes unmeasured | 8 |
| `edit` | one change as one edit to one file, applied by code, then checked by a command; up to three attempts | 1 for each attempt |
| `suspect` | the finished change read through five lenses, each naming suspected defects as checkable sentences | 5 |
| `message` | the commit's subject, what was wrong, what was changed | 3 |
| `run` | one command in the tool container | none |

`run.sh` runs them in this order, in a clone of the project made for the run:

1. `understand`, on a project that cannot be written to.
2. The project's checks on the untouched code. They have to pass, or the run stops.
3. `check` on the task's claim. A defect that no experiment shows stops the run.
4. `plan`.
5. `edit`, once for each planned edit to the code, each checked by the project's build command
   and kept as a commit of its own in the clone.
6. `edit`, once for each planned test, each checked by the project's checks.
7. `suspect` on the whole diff; the plan's unmeasured assumptions are added to its list.
8. `check`, once for each suspicion, each in a copy of the project that is thrown away. For one
   that is confirmed, up to five in a run: `edit` to put it right, `edit` for a test of it,
   `check` again.
9. Each change to the code is taken out again by itself and the checks are run: they have to
   fail. A change whose removal no test notices is named in the report and counted in the
   commit message.
10. The project's checks on the final state. They have to pass, or nothing is committed.
11. `message`; then the clone's commits become one, whose message ends with what the run
    measured, written by `run.sh`.

## Stopgaps

**`run.sh` is a stopgap, and so is the split into seven workflows it drives.** The workflow
belongs in one graph: its lists split into steps, its choices as branches, its git work and its
checks as tool steps. The engine cannot hold it that way yet. Each gap is an engine need,
filed in `Felix-Ruh/agconflo-issues` (`RULE_ENGINE_LIMIT_IS_A_FINDING`). The workflow is
rebuilt on the engine once the needs below it depends on are built, and `run.sh` goes then.

| what stands in for the graph | the engine need that removes it |
|---|---|
| seven workflows chained by `run.sh`, each a straight chain with at most one loop | #1 a workflow invoked as a node of another (built: README, "A workflow as a node"); #4 a loop inside a loop, and a loop working on what an earlier one made |
| `run.sh` starting one run for each planned edit, planned test, suspicion and change to take out again | #2 a step run once for each item of a list |
| a step that skips itself in code where the graph should branch: `shows.lua` answers "unclear" without asking when the command broke down | #3 two alternative branches meeting again |
| `run.sh` copying the project for each check and throwing the copy away, and a grants file of its own for the stages that only read | #6 a throwaway copy of a granted folder, and a folder read-only for some steps only |
| exit statuses read out of text (`exit status N`) by the scripts and by `run.sh` | #8 a command's exit status as data |
| steps and checks run one after another, though many share their inputs and nothing else | #11 steps that do not depend on each other run side by side |
| a logger in front of the model server, for the model's thinking, tokens and time (`MODEL_LOG_TARGET` tells it where a stage's calls go; the logger is not part of this repository) | #5 a run's record keeps a model's reasoning, token counts and call time |
| no profile for this repository, so the workflow cannot yet work on agconflo itself | #7 agconflo's own commit gate run by a tool step |

## Running it

Once per machine, and again when the pinned toolchain or `Cargo.lock` changes:
`cargo build` (the run uses `target/debug/agconflo`), then `sh workflows/issue/prepare.sh`,
which builds the image the tool steps run in and fetches the crates they build from.

```
sh workflows/issue/run.sh --task TASK.md --project PATH/TO/REPOSITORY \
   --profile PROFILE.sh --out NEW/FOLDER
```

The **task** is the issue's text, its title on the first line. The **profile** says how the
project is built and checked, as shell variables: `IMAGE` (the tool image, by id or digest),
`BUILD` (a quick check after an edit to the code), `GATE` (the project's tests; exit status 0 is
a pass), `NOTES` (a file, beside the profile, saying how the project is worked on: where tests
go and how they are written), and optionally `CACHE` (a folder granted as `/work/cache`) and
`STEP_SECONDS`. `BUILD` and `GATE` run in `/work`, where the project is the folder `project`.

The **run folder** then holds `journal.txt` (one line for each stage, with its time),
`report.md`, `out/` (each stage run's result), `records/` (each stage run's agconflo record:
what every step was shown and answered), `edits.txt`, `review.txt`, `proof.txt`, `message.txt`,
and `work/project`, the clone, whose branch `issue/work` carries the commit.

The exit status says how it ended: 0 committed; 1 a stage failed; 2 a bad command line, or a
machine not yet prepared; 3
today's behaviour could not be shown as the task describes it; 4 the checks fail before any
change; 5 no change was made; 6 the checks fail on the final state.

The commits in the clone are made under the name `agconflo workflow`, unsigned and without the
project's hooks. They are the run's, not anyone's who works on the project, and they are never
pushed (`RULE_WORKFLOW_RUN_NEVER_PUSHED`).

`models.toml` names the model. `fixtures/` holds small projects with a task each, for trying a
change to the workflow; `sh workflows/issue/fixtures/try.sh FIXTURE NEW/FOLDER` makes the
fixture's project a repository of its own in `NEW/FOLDER/source` and runs the workflow on it
into `NEW/FOLDER/run`, passing any further options to `run.sh`.

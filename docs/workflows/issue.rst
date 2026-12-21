==================
The issue workflow
==================

The development workflow that works one issue from its text to one commit on
the local model, its stopgaps, and the flaws its runs have shown.

.. workflow:: The issue workflow
   :id: WORKFLOW_ISSUE
   :path: workflows/issue

   Works one task - an issue: a defect, a change, an addition - from its text
   to one commit, on the local model, without a person: the way a single issue
   is handled by hand, as the rules of work describe it, cut into steps small
   enough for a small model (``STKH_SMALL_STEPS``).

   **One step, one question.** A model step is shown only what its question
   needs, thinks for as long as it likes, and answers in a form code can read:
   one word, one sentence, a short list, one command, one edit to one file. An
   answer in another form is refused with the reason and asked for again, a
   few times, and then the step fails; ``lib/ask.lua`` holds the forms. **A
   list is split**: what a step lists is handled one item at a time, each in a
   run of its own knowing nothing of the others. **Code does what code can
   decide**: applying an edit (only if its text stands in the file exactly
   once), running the checks, reading an exit status, counting, keeping and
   discarding changes, taking a change out to see a test fail, the commit
   message's numbers. **Nothing is believed that was not run**: today's
   behaviour is shown by experiment before anything is planned, each
   suspicion is settled by an experiment whose expected result is written
   first, and a test counts once the checks fail with the change taken out.

   Each stage is an agconflo workflow under ``stages/``, run by ``run.sh`` in
   a clone of the project: ``understand`` (8 model steps, five looking at
   the project) on a project it cannot write to; the project's checks
   on the untouched code, which must pass; ``check`` (5 steps an attempt, up
   to three) on the task's claim, which must show the defect; ``decide``
   (2) on whether the task changes the project's files at all, a ``NONE``
   ending the run (``DEC_ISSUE_WORKFLOW_DECIDES_TO_CHANGE``); ``plan`` (8,
   and a ninth naming the requirements it changes where the profile names
   an impact analysis);
   ``edit`` (1 step an attempt, up to three) for each planned edit, checked by
   the build command and kept as a commit, then for each planned test,
   checked by the project's checks; ``suspect`` (5) on the whole diff, the
   plan's unmeasured assumptions added to its list; ``check`` for each
   suspicion in a throwaway copy, and for each confirmed one ``check`` again
   on a copy of the code before the change: confirmed there too, ``scope``
   (1) asks whether the task asks for it, and if not it is kept in
   ``findings.txt`` rather than put right
   (``DEC_ISSUE_WORKFLOW_FINDINGS_CHECKED_ON_THE_BASE``); for each other
   one, up to five and the rest kept in ``findings.txt`` too, ``edit`` to
   put it right, ``edit`` for its test and ``check`` again; in a run on an
   issue whose profile sets ``TRACKER_SEARCH`` and ``ISSUE_FORM``, for each
   finding kept, ``seek`` (2) for its title and the words to search for,
   the search run on the host, ``match`` (1) on whether an issue found is
   the same defect (``DEC_ISSUE_WORKFLOW_SEARCHES_BEFORE_FILING``), and if
   none is, ``section`` (1) for each part of ``ISSUE_FORM``, the
   experiment's command and output and where the run met it added by the
   run (``DEC_ISSUE_WORKFLOW_ISSUE_FORM_FROM_THE_PROFILE``), each outcome a
   line of ``issues.txt``; each
   change taken out alone with the checks run, which must fail, save one
   changing only the requirements graph, which no test runs; the checks on
   the final state, which must pass; and ``message`` (3), after which the
   clone's commits become one whose message ends with what the run measured.
   A step looking at the project may call ``read``, ``search`` and ``list``,
   commands the stage's manifest fixes, and ``graph`` where the profile
   names a graph (``DEC_ISSUE_WORKFLOW_LOOKING_NODES``,
   ``DEC_ISSUE_WORKFLOW_GRAPH_NODE``); where it names the graph's folder as
   well, its documents are read through ``graph`` alone. Only the
   experiment is offered a
   shell, ``try``, on the check's throwaway copy
   (``DEC_ISSUE_WORKFLOW_EXPERIMENT_TRIES``), and its command and the
   checks run as wired steps. Each stage
   runs from the run folder's copy, ``workflow/``, its documents unchanged,
   which ``agconflo check`` checks under the run's grants before anything
   runs; the profile's graph keys reach the stages' tools as the grants'
   settings, and the tools of a graph are offered only where they are set
   (``DEC_TOOL_SETTINGS_IN_THE_GRANTS``,
   ``DEC_TOOL_PROVIDED_WHEN_ITS_SETTING_IS_SET``). How a stage's tools see the project is its
   manifest's (``DEC_TOOL_NAMES_ITS_FOLDERS``), under one grants file making
   it writable: ``understand`` and ``plan`` read it, ``check`` and the
   checks' runs work on a copy their run throws away, and ``edit`` changes
   it.

   Run once per machine, and again when the pinned toolchain or
   ``Cargo.lock`` changes: ``cargo build``, then ``sh
   workflows/issue/prepare.sh``, which builds the tool image, with the edit
   step's tool ``workflow-edit`` built from ``crates/workflow-edit``
   (``DEC_NEED_NODES_EDIT_BY_A_RUST_TOOL``), and fetches the
   crates; the tool steps have no network unless the profile grants it. The
   session-start hook runs it
   when needed (``DEC_EVERY_SESSION_PROVISIONED``). The crates go to
   ``$AGCONFLO_ISSUE_CACHE``, or ``~/.cache/agconflo-issue``; the image's id
   to ``.local/image-<id of the Docker daemon>``, one per daemon, since a
   checkout can be worked on through two - the machine's and a dsh
   session's - and each has its own images. Then ``sh workflows/issue/run.sh --task TASK.md --project PATH
   --profile PROFILE.sh``, or ``--issue N`` in place of ``--task`` where the
   profile sets ``TRACKER``, a command run on the host printing the issue
   given as ``$1``, which is then the task
   (``DEC_ISSUE_WORKFLOW_STARTED_ON_AN_ISSUE``): Agconflo's prints its title,
   body and dated comments from ``Felix-Ruh/agconflo-issues``, and an issue
   it cannot read, or reads as no text, ends the run with status 2 before
   any stage runs. A run on an issue opens a pull request of its own: the
   profile sets ``PULL_REQUESTS``, the GitHub repository it is opened in,
   ``PULL_REQUEST_BASE``, the branch it is opened against, and ``CLOSES``,
   the line naming the issue it closes with ``@ISSUE@`` for its number; and
   it may set ``ACCOUNT``, the folder of the GitHub App the run acts as,
   holding its private key ``app.pem`` and ``app.env`` setting its
   ``CLIENT_ID`` and ``INSTALLATION_ID``
   (``DEC_WORKFLOW_ACCOUNT_KEPT_OUTSIDE_THE_REPOSITORY``), Agconflo's
   ``~/.config/agconflo-workflow`` or ``$AGCONFLO_WORKFLOW_ACCOUNT``;
   ``PULL_REQUEST_NEED``, a command run in ``/work``
   in the tool image with no network, given the pull request's number, its
   title, the issue's number and the plan, that records the pull request as
   a need and on a second call retitles it
   (``DEC_ISSUE_WORKFLOW_PLAN_IN_ITS_PULL_REQUEST``), and ``DECIDED``, a
   sentence given to every edit with ``@PULL_REQUEST@`` and ``@DATE@``
   filled (``DEC_ISSUE_WORKFLOW_DECISIONS_IN_ITS_PULL_REQUEST``). It may also
   set ``TRACKER_SEARCH``, a command run on the host printing the issues the
   words given as ``$1`` find, each as ``#N`` and its title on a line with
   the start of its text below, ``ISSUE_FORM``, the parts of an issue,
   each a heading, ``=`` and the question it answers, split by ``|``, and
   ``FILE_ISSUE``, a command run on the host filing the issue titled ``$1``
   with the body in the file ``$2`` and printing its address
   (``DEC_ISSUE_WORKFLOW_FILES_WHAT_IT_LEAVES``): three are filed at most
   (``DEC_ISSUE_WORKFLOW_THREE_ISSUES_A_RUN``), and the message names each
   finding's outcome, an issue by its number or address alone, since the
   issues' text is kept private.
   Before any stage the run ends with status 2 where its base is not on
   GitHub, or its branch ``workflow/issue-N`` or an open pull request
   closing the issue exists. Once ``decide`` answers ``CHANGE``, it pushes
   an empty opening commit as that branch's first and opens a draft pull
   request
   (``DEC_ISSUE_WORKFLOW_OPENS_ITS_PULL_REQUEST``); after the plan, the
   plan's commit; at the end, its work as one commit on the plan's, after
   which the pull request takes the message's subject and text and is
   marked ready (``DEC_ISSUE_WORKFLOW_PUSHES_THREE_TIMES``). Each push is a
   commit GitHub makes through its API from the files the clone's commit
   changes, its tree checked against the clone's, and moves the branch
   only forward (``DEC_WORKFLOW_RUN_COMMITS_AS_ITS_ACCOUNT``). A run that
   stops before that leaves its draft with a comment saying why
   (``DEC_ISSUE_WORKFLOW_LEAVES_A_FAILED_DRAFT``). The pushes and the
   ``gh`` calls, and ``TRACKER``, ``TRACKER_SEARCH`` and ``FILE_ISSUE``,
   are ``run.sh``'s on the host
   (``DEC_ISSUE_WORKFLOW_LOGINS_WIRED``), each with a new token of the app
   where ``ACCOUNT`` is set and with ``gh``'s login where not
   (``DEC_ISSUE_WORKFLOW_ACTS_AS_ITS_ACCOUNT``,
   ``DEC_WORKFLOW_APP_TOKEN_FOR_EACH_CALL``); the host needs ``jq``, and
   with ``ACCOUNT`` ``openssl`` and ``curl``.
   ``--out NEW/FOLDER`` names the run folder, by
   default a new one under ``$TMPDIR`` or ``/tmp`` that the journal's first
   line names, and one the Docker daemon cannot write as the caller sees it
   is refused before anything runs (``EVD_RUN_FOLDER_UNSHARED_FAILS_LATE``).
   A run takes hours; a dsh session's shell makes a command that outlasts its
   limit a background job. The task is the issue's text, its
   title on the first line. The profile sets ``IMAGE`` (the tool image),
   ``BUILD`` (a quick check after an edit), ``GATE`` (the tests, exit 0 a
   pass), ``NOTES`` (a file saying how the project is worked on), and
   optionally ``CACHE`` (granted as ``/work/cache``) and ``STEP_SECONDS``;
   ``BUILD`` and ``GATE`` run in ``/work`` with the project at ``project``.
   It may also set ``NETWORK=true``, which grants the network through the
   caller's proxy, if it has one; ``HOSTS``, names the caller resolves and
   the steps are given; ``COPY``, files of the project its git ignores that
   the clone needs; ``ORIGIN``, the clone's origin; and ``ENGINE`` with
   ``ENGINE_IMAGES``, a Docker engine beside each tool container holding
   those images, under ``sysbox-runc`` where the daemon has it and privileged
   only where the caller passes ``--privileged-engine`` or its environment
   sets ``AGCONFLO_DAEMON_CONFINED=true``, as dsh's does
   (``DEC_ENGINE_CONFINED_AS_GRANTED``); and ``GRAPH``, a command run in
   ``/work`` that answers the Cypher query given as ``$1`` from the
   project's requirements graph (``DEC_ISSUE_WORKFLOW_GRAPH_NODE``), with
   ``GRAPH_FILES``, the folder at the project's top holding that graph's
   documents, which ``read``, ``search`` and ``list`` then refuse and leave
   out of the whole project (``DEC_ISSUE_WORKFLOW_GRAPH_FILES_REFUSED``) and
   the edit step changes through ``need_set``, ``need_insert``, ``need_link``
   and ``need_delete`` (``DEC_ISSUE_WORKFLOW_NEED_NODES``), answering
   ``NONE`` when no file changes; with it ``GRAPH_CHECK``, a command run in
   ``/work`` after each of them and after a code edit's ``BUILD``
   (``DEC_NEED_NODES_ANSWER_WITH_THE_CHECK``), and ``GRAPH_KEPT`` and
   ``GRAPH_STATUS``, the types whose needs that stood at the run's start,
   ``refs/issue/base`` in the clone, take only new links and the fields
   still set on them (``DEC_NEED_NODES_GUARD_WHAT_STOOD``); and with those
   ``IMPACT``, a command run in ``/work`` printing the impact analysis of the
   requirement given as ``$1``, which the plan's and the edit's looking
   steps may call as ``impact``, and ``RECORD``, a sentence saying how a
   change of a requirement is recorded. Where ``IMPACT`` is set, the plan
   names each requirement that stands which its edits change and why, each
   ending in its reason as one word in capitals, PARENT, WRONG or NEITHER,
   which the step asks for again where it does not
   (``DEC_ISSUE_WORKFLOW_REASON_AS_LAST_WORD``); a last word other than
   PARENT and WRONG, a change for neither reason the project allows, ends
   the run with status 7, and each such requirement's record is made before
   the other edits, counting as no change made and left out of the revert
   proofs
   (``DEC_ISSUE_WORKFLOW_CHANGE_PROCEDURE``). A
   stage that cannot be checked under the run's grants, or a profile
   naming the graph's folder without ``GRAPH`` and ``GRAPH_CHECK`` or
   ``IMPACT`` without that folder, ends the run with status 2 before
   anything runs. ``--gate`` runs only the checks on
   the untouched clone, exiting 0 or 4, and needs no task.
   ``profiles/agconflo/profile.sh`` is Agconflo's own: its gate is the whole
   commit hook, failing where the hook would skip a gate
   (``EVD_GATE_RUNS_IN_A_TOOL_STEP``).

   The run folder holds ``journal.txt``, ``report.md``, ``workflow/`` (the
   stages as the run ran them), ``out/`` (each stage
   run's result), ``records/`` (what every step was shown, thought and
   answered, with each call's tokens and time),
   ``edits.txt``, ``review.txt``, ``findings.txt``, ``issues.txt``,
   ``proof.txt``, ``message.txt`` and
   ``work/project``, whose branch ``issue/work`` carries the commit. Exit
   status 0 committed; 1 a stage failed; 2 a bad command line or a machine not
   prepared; 3 today's behaviour could not be shown as the task describes it;
   4 the checks fail before any change; 5 no change was made; 6 the checks
   fail on the final state; 7 a requirement would change for neither reason
   the project allows, the maintainer's to decide; 8 the task changes
   nothing, the run's reason given. Its commits in the clone are made as
   ``agconflo workflow``, unsigned and without the project's hooks, and
   those it pushes are made again by GitHub, as the app's and signed where
   ``ACCOUNT`` is set (``DEC_WORKFLOW_RUN_COMMITS_AS_ITS_ACCOUNT``);
   a run given a task file pushes none, and a run on an issue pushes only to
   its own pull request's branch and merges nothing
   (``DEC_ISSUE_WORKFLOW_PUSHES_ONLY_ITS_BRANCH``).

   ``models.toml`` names the one model, the local model as Strata serves it
   at ``127.0.0.1:9932`` with its whole context of 1048576 tokens
   (``DEC_WORKFLOWS_ON_THE_LOCAL_MODEL``, ``DEC_ISSUE_WORKFLOW_AT_NATIVE_CONTEXT``),
   each of its answers ending at 131,072 tokens
   (``DEC_ISSUE_WORKFLOW_CEILING``). The machine starts Strata on the first request, which then waits up to two and a half
   minutes, and stops it after ten idle minutes. A request that gets no
   answer is sent again after 5, 15 and 45 s, one line on the stage's
   standard error each (``DEC_MODEL_REQUEST_TRIED_AGAIN``), so a start that
   drops a call does not fail the stage.
   ``fixtures/`` holds small projects with a task each, for trying a change:
   ``sh workflows/issue/fixtures/try.sh FIXTURE NEW/FOLDER`` makes the
   fixture a repository in ``NEW/FOLDER/source`` and runs the workflow on it
   into ``NEW/FOLDER/run``.

.. stopgap:: Seven workflows chained by a script
   :id: STOPGAP_STAGES_CHAINED_BY_A_SCRIPT
   :concerns: WORKFLOW_ISSUE
   :removed_by: Felix-Ruh/agconflo-issues#4

   The workflow belongs in one graph: its lists split into steps, its choices
   as branches, its git work and checks as tool steps. ``run.sh`` chains seven
   workflows, each a straight chain with at most one loop. A workflow invoked
   as a node of another is built (Felix-Ruh/agconflo-issues#1), and loops
   compose through it: a loop inside a loop and a loop after a loop are each a
   workflow of its own invoked as a node
   (``EVD_LOOPS_COMPOSED_BY_INVOCATION``). The workflow is not yet written so.

.. stopgap:: One run for each item of a list
   :id: STOPGAP_ONE_RUN_PER_ITEM
   :concerns: WORKFLOW_ISSUE
   :removed_by: Felix-Ruh/agconflo-issues#2

   ``run.sh`` starts one run for each planned edit, planned test, suspicion
   and change to take out again.

.. stopgap:: Exit statuses read out of text
   :id: STOPGAP_EXIT_STATUS_FROM_TEXT
   :concerns: WORKFLOW_ISSUE
   :removed_by: Felix-Ruh/agconflo-issues#4

   ``run.sh`` reads ``exit status N`` out of the run stage's printed result,
   for the baseline, each revert proof and the final gate
   (``DEC_DRIVER_STATUS_LEFT_TO_ONE_RUN``). The stages' scripts read a
   command's status from its parts.

.. stopgap:: Steps run one after another
   :id: STOPGAP_STEPS_ONE_AFTER_ANOTHER
   :concerns: WORKFLOW_ISSUE
   :removed_by: Felix-Ruh/agconflo-issues#11

   Many steps and checks share their inputs and nothing else, and still run
   one after another.

.. flaw:: The review puts right what the change did not break
   :id: FLAW_REVIEW_FIXES_WHAT_WAS_NOT_BROKEN
   :flaw_status: open
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   A confirmed suspicion is treated as a defect of the change; nothing asks
   whether it was already so before it. Behaviour the task never mentioned
   gets changed, and the project's checks pass: three of the four fixes of
   the first run did.

.. flaw:: The review's questions are not centred on the change
   :id: FLAW_REVIEW_NOT_CENTRED_ON_THE_CHANGE
   :flaw_status: open
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE
   :refines: FLAW_REVIEW_FIXES_WHAT_WAS_NOT_BROKEN

   Only one of its five asks what the change broke; "unusual inputs" and
   "what a user sees" invite weaknesses that were there before, and those
   became most of the suspicions.

.. flaw:: A fix made in review is not reviewed itself
   :id: FLAW_REVIEW_FIX_NOT_REVIEWED
   :flaw_status: open
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE
   :refines: FLAW_REVIEW_FIXES_WHAT_WAS_NOT_BROKEN

   The list of suspicions is made once, before any fix, so nothing asks what
   a fix changed or broke; three fixes changed behaviour and none was looked
   at again.

.. flaw:: Experiment files end up in the commit
   :id: FLAW_EXPERIMENT_FILES_COMMITTED
   :flaw_status: open
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   A step that writes an edit can also write in the clone, everything is
   staged, and the clean-up goes by a file name.

.. flaw:: No test is shown to fail without the main change
   :id: FLAW_NO_TEST_SHOWN_TO_FAIL_WITHOUT_THE_CHANGE
   :flaw_status: open
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   A change is taken out by applying its patch backwards, which fails once a
   later edit touched the same lines, and the tests meant to catch the defect
   are never run on the unfixed code when they are written.

.. flaw:: No test is asked for a failure mode the change adds or alters
   :id: FLAW_NO_ERROR_PATH_TEST
   :flaw_status: open
   :seen_in: EVD_TEST_KINDS_ON_A_FIXTURE
   :concerns: WORKFLOW_ISSUE

   The plan asks for positive, catching and negative tests, the negative
   being what must stay as it is beside the change. ``RULE_THREE_KINDS_OF_TEST``
   asks for error-path tests as well, which nothing asks of the plan: the
   refusals, limits and odd inputs the change adds or alters go untested
   unless a negative test happens on one. Found on 2026-12-18, answering the
   maintainer's question whether the flow makes sure of revert proofs and
   of tests of the error behaviour; the maintainer's words on recording it:
   "yes, but similar gaps probably exist because the workflow still isn't as
   broken down as it could be. But that's for the rewrite".

.. flaw:: No negative test is shown to pass without the change
   :id: FLAW_NO_NEGATIVE_TEST_SHOWN_TO_PASS_BEFORE
   :flaw_status: open
   :seen_in: EVD_TEST_KINDS_ON_A_FIXTURE
   :concerns: WORKFLOW_ISSUE

   A negative test is to pass before the change as after it, which no step
   runs: it is checked only on the changed code, so a catching test filed as
   negative passes for one, as one did on a fixture. The counterpart of
   ``FLAW_NO_TEST_SHOWN_TO_FAIL_WITHOUT_THE_CHANGE``, and for the rewrite
   with it, in the maintainer's words above.

.. flaw:: A verdict can contradict its own observation
   :id: FLAW_VERDICT_CONTRADICTS_ITS_OBSERVATION
   :flaw_status: open
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   One judgement decides and nothing cross-checks it: 1 of 20 checks.

.. flaw:: A fix that edits only a test is treated as code
   :id: FLAW_TEST_EDIT_TREATED_AS_CODE
   :flaw_status: open
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   It is given a test of its own and a revert proof, neither of which makes
   sense for it.

.. flaw:: Assumptions are checked as suspicions
   :id: FLAW_ASSUMPTIONS_MIXED_WITH_SUSPICIONS
   :flaw_status: open
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   The plan's assumptions, good when true, are checked in one list with the
   review's suspicions, bad when true, and counted and handled alike.

.. flaw:: The same suspicion is checked again in other words
   :id: FLAW_SAME_SUSPICION_CHECKED_TWICE
   :flaw_status: open
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   5 of 20 suspicions repeated another.

.. flaw:: The review is not told what each new test is for
   :id: FLAW_REVIEW_NOT_TOLD_WHAT_TESTS_ARE_FOR
   :flaw_status: open
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   A test that must pass with and without the change is reported as unable
   to detect the defect.

.. flaw:: Some questions are too wide for one step
   :id: FLAW_QUESTION_TOO_WIDE_FOR_ONE_STEP
   :flaw_status: open
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   A review question over the whole change needed up to 21974 tokens of
   thinking, and 18 such calls made 40 per cent of the run's output. The
   thinking was real work (``EVD_A_STEP_THOUGHT_TEN_MINUTES``), so the answer
   is a smaller question, not a limit on thinking (``RULE_NO_CAP_ON_THINKING``).

.. flaw:: The limit of 30 model calls ends steps still working
   :id: FLAW_CALL_LIMIT_ENDS_WORKING_STEPS
   :flaw_status: fixed
   :seen_in: EVD_FIRST_FULL_RUN, EVD_AGCONFLO_RUN_ENDED_AT_THE_CALL_LIMIT
   :concerns: WORKFLOW_ISSUE

   Four steps were ended by it, one after 32 minutes, and their work was
   lost; on Agconflo itself it ended a run in its first stage. No decision
   records why it is 30 (``EVD_CALL_LIMIT_RECORDED_NOWHERE``). Fixed by
   ``DEC_LOCAL_MODEL_PRICED_AT_NOTHING``: the workflow's model is priced at
   nothing, and its stages count no calls.

.. flaw:: A stage's budget ends it while its steps still work
   :id: FLAW_BUDGET_ENDS_WORKING_STAGES
   :flaw_status: fixed
   :seen_in: EVD_AGCONFLO_RUN_ENDED_AT_THE_BUDGET
   :concerns: WORKFLOW_ISSUE

   With its calls no longer counted, the understanding stage on Agconflo was
   ended by its budget of 120 activations, 112 of them shell calls costing
   nothing. No decision records the stages' budgets
   (``EVD_BUDGET_RECORDED_NOWHERE``). Fixed by
   ``DEC_LOCAL_STAGES_GIVE_NO_BUDGET``: under a mapping pricing its one model
   at nothing, its stages give no budget and are held to none.

.. flaw:: An edit with a sentence around its block is refused
   :id: FLAW_EDIT_WITH_A_SENTENCE_REFUSED
   :flaw_status: open
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   After three tries it fails its stage: 1 of 19 edits.

.. flaw:: The commit message counts lines that are no suspicions
   :id: FLAW_MESSAGE_COUNTS_OTHER_LINES
   :flaw_status: fixed
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   Its count of suspicions counts the lines of a file that also holds other
   lines: 25 for 20. Fixed by counting only the lines that hold a verdict,
   once the review wrote more lines of its own beside them
   (``DEC_ISSUE_WORKFLOW_FINDINGS_CHECKED_ON_THE_BASE``).

.. flaw:: Documents are not looked at again after a fix
   :id: FLAW_DOCUMENTS_NOT_RECHECKED_AFTER_A_FIX
   :flaw_status: open
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   After a fix made in review, the documents describing the behaviour are not
   read again; the fixture's README still described the old behaviour.

.. flaw:: The review is out of proportion to the change
   :id: FLAW_REVIEW_OUT_OF_PROPORTION
   :flaw_status: open
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   Twenty suspicions and close to three hours for two characters.

.. flaw:: A stage tells its model the shell has no network whatever the profile grants
   :id: FLAW_STAGES_TOLD_NO_NETWORK
   :flaw_status: fixed
   :seen_in: EVD_STAGES_TOLD_NO_NETWORK
   :concerns: WORKFLOW_ISSUE

   On Agconflo a model was told it could not do what it could, and would not
   try a command that needs the network. Fixed by taking the sentence out of
   the four descriptions: what a tool may reach is the run's grants, which the
   workflow's text cannot know. Saying it was left to depend on the grants
   tells the model nothing it can act on; writing the description from the
   grants would be an engine feature for one sentence.

.. flaw:: A step refused for its answer's form does its work again
   :id: FLAW_RETRY_DOES_THE_WORK_AGAIN
   :flaw_status: fixed
   :seen_in: EVD_RETRY_LOOKED_AGAIN_ON_ISSUE_2, EVD_RETRY_LOOKED_AGAIN_ON_A_FIXTURE
   :concerns: WORKFLOW_ISSUE

   Asked again with its whole question, the instruction to look included,
   and the start of what it answered, the model takes the retry for a new
   task: it looks at the project again, works the answer out again, and
   often writes it too long again. The work it had done is thrown away for
   the answer's length or layout, and an answer cut at 600 characters can
   lose the very part that was to be kept. Fixed by asking it to say the
   same again, shown the whole answer, without its instruction to look
   (``DEC_RETRY_RESTATES_THE_ANSWER``).

.. dec:: The first flaw to fix is the review putting right what was not broken
   :id: DEC_FIRST_TARGET_OF_THE_ISSUE_WORKFLOW
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_95
   :supported_by: EVD_FIRST_FULL_RUN
   :picks: FLAW_REVIEW_FIXES_WHAT_WAS_NOT_BROKEN
   :concerns: WORKFLOW_ISSUE
   :statement: Agconflo's issue workflow shall have its review's habit of putting right what the change did not break fixed first, once its learning rounds begin.

   The other flaws cost time or weaken the evidence; this one changes what the
   software does in ways nobody asked for, under a commit subject that says
   something else, with every check passing. The maintainer's words of
   2026-12-12: "thats the single most problematic thing when using smaller LLM
   models and should be very high, if not at the very top to be an
   improvement target", and of what the review is for: "there should be a
   quite large part of hypothesis be dedicated to find regressions like that.
   That's the main thing it's for. New bugs and regressions."

   So its fix has three parts, two of them the flaws that refine it: most of
   the review's questions ask what the change broke or newly got wrong, each
   as a difference between before and after; a confirmed suspicion is tried on
   the project as it was before the change, and only what is new with it is
   put right, what was there before reported as found on the way; and every
   fix made in review is reviewed the same way. Nothing is fixed before the
   rounds begin (``RULE_ROUNDS_BEGIN_WITHOUT_STOPGAPS``).

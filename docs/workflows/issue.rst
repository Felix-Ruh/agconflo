==================
The issue workflow
==================

The development workflow that works one issue from its text to one commit on
the local model, its stopgaps, and the flaws its runs have shown.

.. workflow:: The issue workflow
   :id: WORKFLOW_ISSUE
   :path: workflows/issue

   Worked one task at a time from its text to one commit, on the local model:
   seven stages, each a workflow of its own, chained by a script.
   ``WORKFLOW_AGCONFLO`` took its place in ``PR_176``
   (``DEC_ONE_WORKFLOW_REPLACES_TWO``) and holds to its decisions
   (``DEC_ISSUE_WORKFLOW_DECISIONS_KEPT``). What its runs showed is what that
   one is measured against, so this need stays for the evidence that names it.
   Its files are in git: ``git show b26dd36:workflows/issue/run.sh``.

.. stopgap:: Steps run one after another
   :id: STOPGAP_STEPS_ONE_AFTER_ANOTHER
   :concerns: WORKFLOW_AGCONFLO
   :removed_by: Felix-Ruh/agconflo-issues#11

   Many steps and checks share their inputs and nothing else, and still run
   one after another.

.. flaw:: The review puts right what the change did not break
   :id: FLAW_REVIEW_FIXES_WHAT_WAS_NOT_BROKEN
   :flaw_status: gone
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   A confirmed suspicion is treated as a defect of the change; nothing asks
   whether it was already so before it. Behaviour the task never mentioned
   gets changed, and the project's checks pass: three of the four fixes of
   the first run did.

.. flaw:: The review's questions are not centred on the change
   :id: FLAW_REVIEW_NOT_CENTRED_ON_THE_CHANGE
   :flaw_status: gone
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE
   :refines: FLAW_REVIEW_FIXES_WHAT_WAS_NOT_BROKEN

   Only one of its five asks what the change broke; "unusual inputs" and
   "what a user sees" invite weaknesses that were there before, and those
   became most of the suspicions.

.. flaw:: A fix made in review is not reviewed itself
   :id: FLAW_REVIEW_FIX_NOT_REVIEWED
   :flaw_status: gone
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE
   :refines: FLAW_REVIEW_FIXES_WHAT_WAS_NOT_BROKEN

   The list of suspicions is made once, before any fix, so nothing asks what
   a fix changed or broke; three fixes changed behaviour and none was looked
   at again.

.. flaw:: Experiment files end up in the commit
   :id: FLAW_EXPERIMENT_FILES_COMMITTED
   :flaw_status: gone
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   A step that writes an edit can also write in the clone, everything is
   staged, and the clean-up goes by a file name.

.. flaw:: No test is shown to fail without the main change
   :id: FLAW_NO_TEST_SHOWN_TO_FAIL_WITHOUT_THE_CHANGE
   :flaw_status: gone
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   A change is taken out by applying its patch backwards, which fails once a
   later edit touched the same lines, and the tests meant to catch the defect
   are never run on the unfixed code when they are written.

.. flaw:: No test is asked for a failure mode the change adds or alters
   :id: FLAW_NO_ERROR_PATH_TEST
   :flaw_status: gone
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
   :flaw_status: gone
   :seen_in: EVD_TEST_KINDS_ON_A_FIXTURE
   :concerns: WORKFLOW_ISSUE

   A negative test is to pass before the change as after it, which no step
   runs: it is checked only on the changed code, so a catching test filed as
   negative passes for one, as one did on a fixture. The counterpart of
   ``FLAW_NO_TEST_SHOWN_TO_FAIL_WITHOUT_THE_CHANGE``, and for the rewrite
   with it, in the maintainer's words above.

.. flaw:: A verdict can contradict its own observation
   :id: FLAW_VERDICT_CONTRADICTS_ITS_OBSERVATION
   :flaw_status: gone
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   One judgement decides and nothing cross-checks it: 1 of 20 checks.

.. flaw:: A fix that edits only a test is treated as code
   :id: FLAW_TEST_EDIT_TREATED_AS_CODE
   :flaw_status: gone
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   It is given a test of its own and a revert proof, neither of which makes
   sense for it.

.. flaw:: Assumptions are checked as suspicions
   :id: FLAW_ASSUMPTIONS_MIXED_WITH_SUSPICIONS
   :flaw_status: gone
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   The plan's assumptions, good when true, are checked in one list with the
   review's suspicions, bad when true, and counted and handled alike.

.. flaw:: The same suspicion is checked again in other words
   :id: FLAW_SAME_SUSPICION_CHECKED_TWICE
   :flaw_status: gone
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   5 of 20 suspicions repeated another.

.. flaw:: The review is not told what each new test is for
   :id: FLAW_REVIEW_NOT_TOLD_WHAT_TESTS_ARE_FOR
   :flaw_status: gone
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   A test that must pass with and without the change is reported as unable
   to detect the defect.

.. flaw:: Some questions are too wide for one step
   :id: FLAW_QUESTION_TOO_WIDE_FOR_ONE_STEP
   :flaw_status: gone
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
   :flaw_status: gone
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
   :flaw_status: gone
   :seen_in: EVD_FIRST_FULL_RUN
   :concerns: WORKFLOW_ISSUE

   After a fix made in review, the documents describing the behaviour are not
   read again; the fixture's README still described the old behaviour.

.. flaw:: The review is out of proportion to the change
   :id: FLAW_REVIEW_OUT_OF_PROPORTION
   :flaw_status: gone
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
   :dec_status: superseded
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

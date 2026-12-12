=========================
Rules of a learning round
=========================

How an agent improves a development workflow from the issue it works by hand,
one round per issue and one fix per round. A round decides everything in it
itself; nobody is asked.

.. rule:: Rounds begin once a workflow runs without its stopgaps
   :id: RULE_ROUNDS_BEGIN_WITHOUT_STOPGAPS
   :during: ACT_ROUND
   :derived_from: STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall begin a workflow's learning rounds only once it runs on the engine without its stopgaps.

   The maintainer's order of 2026-12-12: "I think however I want to do fixes
   1-8 and fix the workflow to be proper and only then begin with the
   tallies". Until then a change to the workflow is tried on its fixtures, and
   each trial is recorded as a round is.

.. rule:: An issue is given to the workflow once, when it is new
   :id: RULE_NO_OLD_ISSUE_AS_A_BENCHMARK
   :during: ACT_ROUND, ACT_WORKFLOW
   :derived_from: STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall give a workflow each issue once, when it is new, and run no old issue again to measure it.

   A workflow adjusted until it passes one old issue has learned that issue.

.. rule:: The workflow is started on the same task first
   :id: RULE_ROUND_STARTS_THE_WORKFLOW_FIRST
   :during: ACT_ROUND
   :derived_from: STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent working an issue by hand shall start the workflow on the same task text and starting commit before it starts its own work.

   The same text, word for word. The run is made in a clone of its own and
   touches nothing else, so it runs while the agent works; its folder is
   outside the repository. If the model cannot be reached or its graphics card
   is taken, the round is skipped and said so, and the issue worked all the
   same.

.. rule:: The run is not looked at before one's own change is committed
   :id: RULE_ROUND_RUN_UNSEEN_UNTIL_COMMITTED
   :during: ACT_ROUND
   :derived_from: STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE
   :after: RULE_ROUND_STARTS_THE_WORKFLOW_FIRST
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: never
   :checked: review
   :statement: An agent shall look at nothing of the workflow's run of a round until its own change is committed.

   Not its journal, its report or its clone. A result seen early is a result
   copied.

.. rule:: The run is read down to the step that went wrong
   :id: RULE_ROUND_READS_THE_RUN
   :during: ACT_ROUND
   :derived_from: STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE
   :after: RULE_ROUND_RUN_UNSEEN_UNTIL_COMMITTED
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent shall read a round's run from its report and journal to its commit, and the records of each step that went wrong.

   What the step was shown and answered, so a finding names the step and not
   only the symptom.

.. rule:: Each finding is a flaw worded for any issue
   :id: RULE_ROUND_FINDINGS_AS_FLAWS
   :during: ACT_ROUND
   :derived_from: STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE
   :after: RULE_ROUND_READS_THE_RUN
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent shall record each finding of a round as a flaw of the workflow, worded so it would hold for another issue.

   "A planned test is written although an existing test already covers its
   case", not "the test for the space in the folder name is a duplicate". What
   no change to the workflow could have helped is no finding; a thing the
   workflow did better is worth recording in the round's evidence. A limit of
   the engine is no flaw of the workflow: it is filed as an engine need
   (``RULE_ENGINE_LIMIT_IS_A_FINDING``).

.. rule:: Every finding is tallied, fixed or not
   :id: RULE_ROUND_TALLIES_EVERY_FINDING
   :during: ACT_ROUND
   :derived_from: STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE
   :after: RULE_ROUND_FINDINGS_AS_FLAWS
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent shall link each flaw a round saw to the round's evidence by seen_in, reopening one marked fixed, whether or not it will be fixed.

   A flaw already there gains a sighting; a new one is added.

.. rule:: A round fixes the one worst open flaw
   :id: RULE_ROUND_FIXES_THE_WORST_ONLY
   :during: ACT_ROUND
   :derived_from: STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE
   :after: RULE_ROUND_TALLIES_EVERY_FINDING
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent shall pick the one worst open flaw of the workflow in a round, record the pick as a decision that picks it with its reasons, and fix that one alone.

   Worst is the agent's judgement: how wrong the result gets when it strikes
   comes first, how often it has struck weighs in, and a flaw seen once that
   ruins a run can outrank one seen three times that costs a minute. It need
   not be one this round found. One change at a time is what lets the next
   round show whether that change helped.

.. rule:: A round's fix is general, small and tried on the fixtures
   :id: RULE_ROUND_FIX_SMALL_AND_GENERAL
   :during: ACT_ROUND
   :derived_from: STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE
   :after: RULE_ROUND_FIXES_THE_WORST_ONLY
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent shall make a round's fix general, small and a commit of its own, try it on the fixtures, and mark the flaw fixed.

   It changes the workflow - a question's wording, a step added or split, a
   check code makes - and names nothing from the issue that showed it; the
   stage alone first, then a whole run.

.. rule:: A round is recorded as evidence
   :id: RULE_ROUND_RECORDED_AS_EVIDENCE
   :during: ACT_ROUND
   :derived_from: STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE
   :after: RULE_ROUND_FIX_SMALL_AND_GENERAL
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent shall record each round as evidence of the issue, the commit both started from, how the run ended, how long it took and what it did well.

   Its flaws name it in ``seen_in``, and its pick is the decision resting on
   it.

.. rule:: A smaller step before a longer instruction
   :id: RULE_FIX_A_SMALLER_STEP
   :during: ACT_ROUND, ACT_WORKFLOW
   :derived_from: STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE
   :refines: RULE_ROUND_FIX_SMALL_AND_GENERAL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall split a workflow's step or show it less before giving it a longer instruction.

   A step that got something wrong was usually asked two things at once, or
   shown more than it needed.

.. rule:: Code before a model
   :id: RULE_FIX_CODE_BEFORE_A_MODEL
   :during: ACT_ROUND, ACT_WORKFLOW
   :derived_from: STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE
   :refines: RULE_ROUND_FIX_SMALL_AND_GENERAL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall move out of a model's step into code what reading an exit status, counting or comparing two texts can decide.

.. rule:: The form before the wording
   :id: RULE_FIX_THE_FORM_BEFORE_THE_WORDING
   :during: ACT_ROUND, ACT_WORKFLOW
   :derived_from: STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE
   :refines: RULE_ROUND_FIX_SMALL_AND_GENERAL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall give an unusable answer's question a stricter form before rewording it.

   A word, a sentence, a short list.

.. rule:: Nothing for one issue
   :id: RULE_FIX_NOTHING_FOR_ONE_ISSUE
   :during: ACT_ROUND, ACT_WORKFLOW
   :derived_from: STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE
   :refines: RULE_ROUND_FIX_SMALL_AND_GENERAL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall add to a workflow no rule that only the issue at hand needs.

   It teaches the workflow that issue.

=============================
The Agconflo workflow's board
=============================

The planning board of ``WORKFLOW_AGCONFLO``, its requirement
(``DEC_PLANNING_BOARD_IS_THE_REQUIREMENT``), recorded element by element
(``DEC_BOARD_ELEMENTS_AS_NEEDS``): each section a part, each block a step, each
text beside them a mark, each arrow a flow, every one naming its element in
``board``. ``docs/board.json`` is the board's snapshot, and
``scripts/board-check.sh`` proves the two map one to one
(``NOTE_BOARD_CHECK_EXPECTED``).

.. part:: 1 · Understand and reproduce: nothing changes yet
   :id: PART_UNDERSTAND
   :board: e113
   :part_kind: phase

   1 · Understand and reproduce: nothing changes yet

.. part:: 2 · Plan: every decision settled by evidence first
   :id: PART_PLAN
   :board: e121
   :part_kind: phase

   2 · Plan: every decision settled by evidence first

.. part:: For each attempt: planned, built, tested, reviewed and finished
   :id: PART_ATTEMPT
   :board: e449
   :part_kind: for_each

   For each attempt: planned, built, tested, reviewed and finished (new)

.. part:: The attempt's plan: written, its claims measured, pushed, what it changes, the work list
   :id: PART_ATTEMPT_PLAN
   :board: e450
   :part_kind: group
   :within: PART_ATTEMPT

   The attempt's plan: written, its claims measured, pushed, what it changes, the work list (new)

.. part:: For each decision
   :id: PART_PLAN_EACH_DECISION
   :board: e123
   :part_kind: for_each
   :within: PART_PLAN

   For each decision

.. part:: For each difference
   :id: PART_PLAN_EACH_DIFFERENCE
   :board: e458
   :part_kind: suggested_for_each
   :within: PART_PLAN

   For each difference

.. part:: For each question
   :id: PART_PLAN_EACH_QUESTION
   :board: e472
   :part_kind: suggested_for_each
   :within: PART_PLAN

   For each question

.. part:: For each of its alternatives
   :id: PART_PLAN_EACH_ALTERNATIVE
   :board: e124
   :part_kind: for_each
   :within: PART_PLAN_EACH_DECISION

   For each of its alternatives

.. part:: 3 · Build: the implementation, then its tests
   :id: PART_BUILD
   :board: e146
   :part_kind: group
   :within: PART_ATTEMPT

   3 · Build: the implementation, then its tests

.. part:: For each changed requirement, each change, then each doc made untrue: the implementation
   :id: PART_BUILD_EACH_ITEM
   :board: e147
   :part_kind: for_each
   :within: PART_BUILD

   For each changed requirement, each change, then each doc made untrue: the implementation

.. part:: 4 · Review: hypotheses, each tested by experiment
   :id: PART_REVIEW
   :board: e159
   :part_kind: group
   :within: PART_ATTEMPT

   4 · Review: hypotheses, each tested by experiment

.. part:: For each hypothesis in the top N
   :id: PART_REVIEW_EACH_HYPOTHESIS
   :board: e161
   :part_kind: for_each
   :within: PART_REVIEW

   For each hypothesis in the top N (new)

.. part:: 5 · Findings: each one kept searched for, then filed; 3 at most
   :id: PART_FINDINGS
   :board: e175
   :part_kind: group
   :within: PART_ATTEMPT

   5 · Findings: each one kept searched for, then filed; 3 at most

.. part:: For each finding kept
   :id: PART_FINDINGS_EACH_FINDING
   :board: e176
   :part_kind: for_each
   :within: PART_FINDINGS

   For each finding kept

.. part:: 6 · Prove and finish
   :id: PART_PROVE
   :board: e188
   :part_kind: group
   :within: PART_ATTEMPT

   6 · Prove and finish

.. part:: For each change
   :id: PART_PROVE_EACH_CHANGE
   :board: e189
   :part_kind: for_each
   :within: PART_PROVE

   For each change

.. part:: Tests: four kinds, each its own branch: its cases listed, then each written alone
   :id: PART_TESTS
   :board: e220
   :part_kind: group
   :within: PART_BUILD

   Tests: four kinds, each its own branch: its cases listed, then each written alone (new)

.. part:: Each failed test
   :id: PART_TESTS_EACH_FAILED_TEST
   :board: e244
   :part_kind: for_each
   :within: PART_TESTS

   Each failed test (new)

.. part:: Hypotheses: eight kinds, each its own branch writing all of its kind
   :id: PART_HYPOTHESES
   :board: e258
   :part_kind: group
   :within: PART_REVIEW

   Hypotheses: eight kinds, each its own branch writing all of its kind (new)

.. part:: Other exit: the change is wrong
   :id: PART_CHANGE_IS_WRONG
   :board: e317
   :part_kind: group
   :within: PART_ATTEMPT

   Other exit: the change is wrong (new)

.. part:: For each item
   :id: PART_UNDERSTAND_EACH_ITEM
   :board: e320
   :part_kind: suggested_for_each
   :within: PART_UNDERSTAND

   For each item

.. part:: For each query and page
   :id: PART_RESEARCH_EACH_QUERY
   :board: e325
   :part_kind: suggested_for_each
   :within: PART_PLAN_EACH_ALTERNATIVE

   For each query and page

.. part:: For each claim
   :id: PART_PLAN_EACH_CLAIM
   :board: e331
   :part_kind: suggested_for_each
   :within: PART_ATTEMPT_PLAN

   For each claim

.. part:: For each such outcome
   :id: PART_PLAN_EACH_OUTCOME
   :board: e463
   :part_kind: suggested_for_each
   :within: PART_ATTEMPT_PLAN

   For each such outcome

.. part:: For each requirement
   :id: PART_PLAN_EACH_REQUIREMENT
   :board: e338
   :part_kind: suggested_for_each
   :within: PART_ATTEMPT_PLAN

   For each requirement

.. part:: For each case
   :id: PART_TESTS_EACH_POSITIVE_CASE
   :board: e345
   :part_kind: suggested_for_each
   :within: PART_TESTS

   For each case

.. part:: For each case
   :id: PART_TESTS_EACH_EDGE_CASE
   :board: e346
   :part_kind: suggested_for_each
   :within: PART_TESTS

   For each case

.. part:: For each case
   :id: PART_TESTS_EACH_NEGATIVE_CASE
   :board: e347
   :part_kind: suggested_for_each
   :within: PART_TESTS

   For each case

.. part:: For each case
   :id: PART_TESTS_EACH_REVERT_PROOF_CASE
   :board: e348
   :part_kind: suggested_for_each
   :within: PART_TESTS

   For each case

.. part:: For each cause
   :id: PART_CHANGE_IS_WRONG_EACH_CAUSE
   :board: e362
   :part_kind: suggested_for_each
   :within: PART_CHANGE_IS_WRONG

   For each cause

.. part:: For each rule or decision
   :id: PART_HYPOTHESES_EACH_RULE
   :board: e366
   :part_kind: suggested_for_each
   :within: PART_HYPOTHESES

   For each rule or decision

.. part:: For each hypothesis
   :id: PART_HYPOTHESES_EACH_TO_SCORE
   :board: e371
   :part_kind: suggested_for_each
   :within: PART_REVIEW

   For each hypothesis

.. part:: For each issue found
   :id: PART_FINDINGS_EACH_ISSUE_FOUND
   :board: e374
   :part_kind: suggested_for_each
   :within: PART_FINDINGS_EACH_FINDING

   For each issue found

.. step:: Read the issue
   :id: STEP_READ_THE_ISSUE
   :board: e114
   :step_kind: github
   :within: PART_UNDERSTAND

   **Read the issue**
   wired, as the app

.. step:: understand
   :id: STEP_UNDERSTAND
   :board: e115
   :step_kind: model
   :within: PART_UNDERSTAND

   **understand**
   model: what is asked, the claim, the files, tests, docs, callers to look at

.. step:: baseline
   :id: STEP_BASELINE
   :board: e116
   :step_kind: tool
   :within: PART_UNDERSTAND

   **baseline**
   GATE on the untouched code; fails: ends 4

.. step:: repro
   :id: STEP_REPRO
   :board: e117
   :step_kind: model
   :within: PART_UNDERSTAND

   **repro**
   experiment: today's behaviour; not shown: ends 3

.. step:: decide
   :id: STEP_DECIDE_TO_CHANGE
   :board: e118
   :step_kind: model_fork
   :within: PART_UNDERSTAND

   **decide**
   change anything?

.. step:: Open the PR
   :id: STEP_OPEN_THE_PR
   :board: e119
   :step_kind: github
   :within: PART_UNDERSTAND

   **Open the PR**
   wired, as the app

.. step:: Decisions to make
   :id: STEP_DECISIONS_TO_MAKE
   :board: e122
   :step_kind: model
   :within: PART_PLAN

   **Decisions to make** (new)
   model: lists the questions, no more

.. step:: Is it on the list already?
   :id: STEP_IS_IT_ON_THE_LIST_ALREADY
   :board: e473
   :step_kind: model
   :within: PART_PLAN_EACH_QUESTION

   **Is it on the list already?** (new)
   model: the question it repeats, or none

.. step:: Which ways could it go?
   :id: STEP_WHICH_WAYS_COULD_IT_GO
   :board: e474
   :step_kind: model
   :within: PART_PLAN

   **Which ways could it go?** (new)
   model: of a question asked twice, once

.. step:: Does the issue settle it?
   :id: STEP_DOES_THE_ISSUE_SETTLE_IT
   :board: e459
   :step_kind: model_fork
   :within: PART_PLAN_EACH_DIFFERENCE

   **Does the issue settle it?** (new)
   model: its words, or no

.. step:: Has its code to be altered?
   :id: STEP_HAS_ITS_CODE_TO_BE_ALTERED
   :board: e469
   :step_kind: model_fork
   :within: PART_PLAN_EACH_DIFFERENCE

   **Has its code to be altered?** (new)
   model: for what the issue asks

.. step:: Research or experiment?
   :id: STEP_RESEARCH_OR_EXPERIMENT
   :board: e125
   :step_kind: model_fork
   :within: PART_PLAN_EACH_ALTERNATIVE

   **Research or experiment?** (new)
   and what exactly

.. step:: Research online
   :id: STEP_RESEARCH_ONLINE
   :board: e126
   :step_kind: model
   :within: PART_PLAN_EACH_ALTERNATIVE

   **Research online** (new)
   **the graph first**, then the queries to search

.. step:: Experiment
   :id: STEP_EXPERIMENT
   :board: e127
   :step_kind: model
   :within: PART_PLAN_EACH_ALTERNATIVE

   **Experiment** (new)
   **the graph first**, then tries what it was given, in its own copy

.. step:: Record it
   :id: STEP_RECORD_THE_EVIDENCE
   :board: e128
   :step_kind: code
   :within: PART_PLAN_EACH_ALTERNATIVE

   **Record it** (new)
   as evidence, in this step

.. step:: Decide
   :id: STEP_DECIDE
   :board: e129
   :step_kind: model
   :within: PART_PLAN_EACH_DECISION

   **Decide** (new)
   from the evidence: one choice, why the others lost

.. step:: Write the plan
   :id: STEP_WRITE_THE_PLAN
   :board: e130
   :step_kind: model
   :within: PART_ATTEMPT_PLAN

   **Write the plan**
   model steps: approach, changes, tests, pitfalls

.. step:: Measure it again
   :id: STEP_MEASURE_IT_AGAIN
   :board: e131
   :step_kind: model
   :within: PART_ATTEMPT_PLAN

   **Measure it again** (new)
   model: the plan's claims and counts, listed

.. step:: What comes out otherwise?
   :id: STEP_WHAT_COMES_OUT_OTHERWISE
   :board: e462
   :step_kind: model
   :within: PART_ATTEMPT_PLAN

   **What comes out otherwise?** (new)
   model: only finds, judges nothing

.. step:: Does the issue ask for it?
   :id: STEP_DOES_THE_ISSUE_ASK_FOR_IT
   :board: e464
   :step_kind: model
   :within: PART_PLAN_EACH_OUTCOME

   **Does the issue ask for it?** (new)
   model: its words or a decision's, or no

.. step:: The plan pushed
   :id: STEP_THE_PLAN_PUSHED
   :board: e132
   :step_kind: github
   :within: PART_ATTEMPT_PLAN

   **The plan pushed**
   into the PR's need, wired

.. step:: PARENT or WRONG?
   :id: STEP_PARENT_OR_WRONG
   :board: e133
   :step_kind: model_fork
   :within: PART_PLAN_EACH_REQUIREMENT

   **PARENT or WRONG?**
   model, from its impact

.. step:: Does the change touch it?
   :id: STEP_DOES_THE_CHANGE_TOUCH_IT
   :board: e483
   :step_kind: model_fork
   :within: PART_BUILD_EACH_ITEM

   **Does the change touch it?** (new)
   model: only a text is asked about

.. step:: Write what takes its place
   :id: STEP_WRITE_WHAT_TAKES_ITS_PLACE
   :board: e486
   :step_kind: model
   :within: PART_BUILD_EACH_ITEM

   **Write what takes its place** (new)
   model, no tools: a decision that stands and is to read otherwise gets another

.. step:: edit
   :id: STEP_EDIT
   :board: e148
   :step_kind: model
   :within: PART_BUILD_EACH_ITEM

   **edit**
   model: each edit the change takes, in every file; on a retry, with the whole history

.. step:: apply
   :id: STEP_APPLY
   :board: e149
   :step_kind: tool
   :within: PART_BUILD_EACH_ITEM

   **apply**
   only if its old text stands once

.. step:: check
   :id: STEP_CHECK
   :board: e150
   :step_kind: tool
   :within: PART_BUILD_EACH_ITEM

   **check**
   BUILD on the edited code

.. step:: passed?
   :id: STEP_PASSED
   :board: e151
   :step_kind: code_fork
   :within: PART_BUILD_EACH_ITEM

   **passed?**
   or again, 3 tries

.. step:: Gut check
   :id: STEP_GUT_CHECK
   :board: e152
   :step_kind: model
   :within: PART_BUILD_EACH_ITEM

   **Gut check** (new)
   the one model, no tools: the edit and the whole history in context

.. step:: Eight branches
   :id: STEP_EIGHT_BRANCHES
   :board: e160
   :step_kind: code
   :within: PART_HYPOTHESES

   **Eight branches**
   each with its own instructions

.. step:: review-n
   :id: STEP_REVIEW_N
   :board: e162
   :step_kind: model
   :within: PART_REVIEW_EACH_HYPOTHESIS

   **review-n**
   experiment: does it hold? the graph first

.. step:: confirmed?
   :id: STEP_CONFIRMED
   :board: e163
   :step_kind: code_fork
   :within: PART_REVIEW_EACH_HYPOTHESIS

   **confirmed?**

.. step:: base-n
   :id: STEP_BASE_N
   :board: e164
   :step_kind: model
   :within: PART_REVIEW_EACH_HYPOTHESIS

   **base-n**
   the same experiment on the code before the change

.. step:: older, and not asked for?
   :id: STEP_OLDER_AND_NOT_ASKED_FOR
   :board: e165
   :step_kind: model_fork
   :within: PART_REVIEW_EACH_HYPOTHESIS

   **older, and not asked for?**

.. step:: seek-n
   :id: STEP_SEEK_N
   :board: e177
   :step_kind: model
   :within: PART_FINDINGS_EACH_FINDING

   **seek-n**
   2 model steps: a title, words to search

.. step:: Search
   :id: STEP_SEARCH
   :board: e178
   :step_kind: github
   :within: PART_FINDINGS_EACH_FINDING

   **Search**
   the tracker, wired, as the app

.. step:: the same defect?
   :id: STEP_THE_SAME_DEFECT
   :board: e179
   :step_kind: model_fork
   :within: PART_FINDINGS_EACH_ISSUE_FOUND

   **the same defect?**
   model, one issue found

.. step:: section-n-i
   :id: STEP_SECTION_N_I
   :board: e180
   :step_kind: model
   :within: PART_FINDINGS_EACH_FINDING

   **section-n-i**
   1 model step for each part of the form

.. step:: File it
   :id: STEP_FILE_IT
   :board: e181
   :step_kind: github
   :within: PART_FINDINGS_EACH_FINDING

   **File it**
   wired, as the app

.. step:: revert-label
   :id: STEP_REVERT_LABEL
   :board: e190
   :step_kind: tool
   :within: PART_PROVE_EACH_CHANGE

   **revert-label**
   GATE with it taken out: must fail

.. step:: gate
   :id: STEP_GATE
   :board: e191
   :step_kind: tool
   :within: PART_PROVE

   **gate**
   GATE on the final state; fails: ends 6

.. step:: message
   :id: STEP_MESSAGE
   :board: e192
   :step_kind: model
   :within: PART_PROVE

   **message**
   3 model steps: subject, problem, change

.. step:: One commit
   :id: STEP_ONE_COMMIT
   :board: e193
   :step_kind: code
   :within: PART_PROVE

   **One commit**
   on the plan's, with what was measured

.. step:: Push the work
   :id: STEP_PUSH_THE_WORK
   :board: e194
   :step_kind: github
   :within: PART_PROVE

   **Push the work**
   the PR retitled, marked ready; wired

.. step:: approved?
   :id: STEP_APPROVED
   :board: e216
   :step_kind: code_fork
   :within: PART_BUILD_EACH_ITEM

   **approved?**
   yes, or after 2 no's: a commit

.. step:: Four branches
   :id: STEP_FOUR_BRANCHES
   :board: e221
   :step_kind: code
   :within: PART_TESTS

   **Four branches**
   all four run, each with its own instructions

.. step:: Positive tests
   :id: STEP_POSITIVE_TESTS
   :board: e222
   :step_kind: model
   :within: PART_TESTS

   **Positive tests**
   model: the cases, valid input and its outcome

.. step:: Edge cases
   :id: STEP_EDGE_CASES
   :board: e223
   :step_kind: model
   :within: PART_TESTS

   **Edge cases**
   model: the cases, the valid extremes

.. step:: Negative tests
   :id: STEP_NEGATIVE_TESTS
   :board: e224
   :step_kind: model
   :within: PART_TESTS

   **Negative tests**
   model: the cases, wrong input failing the right way

.. step:: Revert-proof tests
   :id: STEP_REVERT_PROOF_TESTS
   :board: e225
   :step_kind: model
   :within: PART_TESTS

   **Revert-proof tests**
   model: the cases failing with the change reverted

.. step:: Write the old behaviour back
   :id: STEP_WRITE_THE_OLD_BEHAVIOUR_BACK
   :board: e489
   :step_kind: model
   :within: PART_TESTS

   **Write the old behaviour back** (new)
   model: once, on a copy; every name stays

.. step:: Run it twice
   :id: STEP_RUN_IT_TWICE
   :board: e226
   :step_kind: tool
   :within: PART_TESTS_EACH_REVERT_PROOF_CASE

   **Run it twice**
   with the change: passes; reverted: fails

.. step:: proves it?
   :id: STEP_PROVES_IT
   :board: e228
   :step_kind: code_fork
   :within: PART_TESTS_EACH_REVERT_PROOF_CASE

   **proves it?**
   no: fix it, 2 times

.. step:: All new tests run
   :id: STEP_ALL_NEW_TESTS_RUN
   :board: e229
   :step_kind: tool
   :within: PART_TESTS

   **All new tests run**
   together (GATE)

.. step:: any failed?
   :id: STEP_ANY_FAILED
   :board: e230
   :step_kind: code_fork
   :within: PART_TESTS

   **any failed?**
   none: on to review

.. step:: test or code?
   :id: STEP_TEST_OR_CODE
   :board: e245
   :step_kind: model_fork
   :within: PART_TESTS_EACH_FAILED_TEST

   **test or code?**
   model: which fits the intent

.. step:: Fix the test
   :id: STEP_FIX_THE_TEST
   :board: e246
   :step_kind: model
   :within: PART_TESTS_EACH_FAILED_TEST

   **Fix the test**
   with its kind's instructions, then run again; 3 times, then as code wrong

.. step:: What went wrong?
   :id: STEP_WHAT_WENT_WRONG
   :board: e247
   :step_kind: model
   :within: PART_CHANGE_IS_WRONG

   **What went wrong?** (new)
   model: the candidate causes, and other

.. step:: Record it
   :id: STEP_RECORD_WHAT_WENT_WRONG
   :board: e248
   :step_kind: code
   :within: PART_CHANGE_IS_WRONG

   **Record it**
   a new kind of evidence, in its own PR

.. step:: Regressions
   :id: STEP_REGRESSIONS
   :board: e259
   :step_kind: model
   :within: PART_HYPOTHESES

   **Regressions**
   what worked before and could break now

.. step:: Undone
   :id: STEP_UNDONE
   :board: e260
   :step_kind: model
   :within: PART_HYPOTHESES

   **Undone**
   what an earlier fix or decision ensured

.. step:: New defects
   :id: STEP_NEW_DEFECTS
   :board: e261
   :step_kind: model
   :within: PART_HYPOTHESES

   **New defects**
   cases and inputs the new code mishandles

.. step:: What users see
   :id: STEP_WHAT_USERS_SEE
   :board: e262
   :step_kind: model
   :within: PART_HYPOTHESES

   **What users see**
   messages, statuses, files, docs made untrue

.. step:: Rules broken
   :id: STEP_RULES_BROKEN
   :board: e263
   :step_kind: model
   :within: PART_HYPOTHESES

   **Rules broken**
   the project's rules and decisions, from the graph

.. step:: Hollow tests
   :id: STEP_HOLLOW_TESTS
   :board: e264
   :step_kind: model
   :within: PART_HYPOTHESES

   **Hollow tests**
   passing with the change out, or failing for another reason

.. step:: All hypotheses
   :id: STEP_ALL_HYPOTHESES
   :board: e265
   :step_kind: code
   :within: PART_REVIEW

   **All hypotheses**
   collected, as many as found

.. step:: Score it
   :id: STEP_SCORE_IT
   :board: e266
   :step_kind: model
   :within: PART_HYPOTHESES_EACH_TO_SCORE

   **Score it** (new)
   model: likelihood and harm

.. step:: experiment or code?
   :id: STEP_EXPERIMENT_OR_CODE
   :board: e267
   :step_kind: model_fork
   :within: PART_REVIEW_EACH_HYPOTHESIS

   **experiment or code?**
   model: which fits the intent

.. step:: Fix the experiment
   :id: STEP_FIX_THE_EXPERIMENT
   :board: e268
   :step_kind: model
   :within: PART_REVIEW_EACH_HYPOTHESIS

   **Fix the experiment**
   3 times, then as code wrong

.. step:: Candidates
   :id: STEP_CANDIDATES
   :board: e319
   :step_kind: code
   :within: PART_UNDERSTAND

   **Candidates** (new)
   code: that list, plus a search for the names in it

.. step:: What matters here?
   :id: STEP_WHAT_MATTERS_HERE
   :board: e321
   :step_kind: model
   :within: PART_UNDERSTAND_EACH_ITEM

   **What matters here?** (new)
   model: one file, test, doc or caller

.. step:: Where do text and code differ?
   :id: STEP_WHERE_DO_TEXT_AND_CODE_DIFFER
   :board: e456
   :step_kind: model
   :within: PART_UNDERSTAND

   **Where do text and code differ?** (new)
   model: only finds, judges nothing

.. step:: What does it say?
   :id: STEP_WHAT_DOES_IT_SAY
   :board: e326
   :step_kind: model
   :within: PART_RESEARCH_EACH_QUERY

   **What does it say?** (new)
   model, one page

.. step:: Answer from the facts
   :id: STEP_ANSWER_FROM_THE_FACTS
   :board: e327
   :step_kind: model
   :within: PART_PLAN_EACH_ALTERNATIVE

   **Answer from the facts** (new)
   model, one answer

.. step:: Does the plan depend on it?
   :id: STEP_DOES_THE_PLAN_DEPEND_ON_IT
   :board: e480
   :step_kind: model_fork
   :within: PART_PLAN_EACH_CLAIM

   **Does the plan depend on it?** (new)
   model: on how it comes out

.. step:: Experiment
   :id: STEP_EXPERIMENT_ON_A_CLAIM
   :board: e332
   :step_kind: model
   :within: PART_PLAN_EACH_CLAIM

   **Experiment** (new)
   one claim: does it hold?

.. step:: Record it
   :id: STEP_RECORD_WHAT_A_CLAIM_SHOWED
   :board: e454
   :step_kind: code
   :within: PART_PLAN_EACH_CLAIM

   **Record it** (new)
   as evidence, or why it was not tried

.. step:: Correct the plan
   :id: STEP_CORRECT_THE_PLAN
   :board: e334
   :step_kind: model
   :within: PART_ATTEMPT_PLAN

   **Correct the plan** (new)
   model: set right by what the experiments showed

.. step:: Requirements changed
   :id: STEP_REQUIREMENTS_CHANGED
   :board: e337
   :step_kind: code
   :within: PART_ATTEMPT_PLAN

   **Requirements changed** (new)
   code: the plan's list, plus those named by markers in the code it changes

.. step:: Impact
   :id: STEP_IMPACT
   :board: e339
   :step_kind: tool
   :within: PART_PLAN_EACH_REQUIREMENT

   **Impact**
   the impact analysis of one requirement

.. step:: The work list
   :id: STEP_THE_WORK_LIST
   :board: e343
   :step_kind: code
   :within: PART_ATTEMPT_PLAN

   **The work list** (new)
   code: each requirement and change, then each doc made untrue (understand's list, a search for the changed names)

.. step:: Write the test
   :id: STEP_WRITE_A_POSITIVE_TEST
   :board: e349
   :step_kind: model
   :within: PART_TESTS_EACH_POSITIVE_CASE

   **Write the test**
   model: one case

.. step:: Write the test
   :id: STEP_WRITE_AN_EDGE_CASE_TEST
   :board: e350
   :step_kind: model
   :within: PART_TESTS_EACH_EDGE_CASE

   **Write the test**
   model: one case

.. step:: Write the test
   :id: STEP_WRITE_A_NEGATIVE_TEST
   :board: e351
   :step_kind: model
   :within: PART_TESTS_EACH_NEGATIVE_CASE

   **Write the test**
   model: one case

.. step:: Write the test
   :id: STEP_WRITE_A_REVERT_PROOF_TEST
   :board: e352
   :step_kind: model
   :within: PART_TESTS_EACH_REVERT_PROOF_CASE

   **Write the test**
   model: one case

.. step:: Does the evidence support it?
   :id: STEP_DOES_THE_EVIDENCE_SUPPORT_IT
   :board: e363
   :step_kind: model
   :within: PART_CHANGE_IS_WRONG_EACH_CAUSE

   **Does the evidence support it?** (new)
   model: one cause, against the run's history

.. step:: Rules and decisions of the change
   :id: STEP_RULES_AND_DECISIONS_OF_THE_CHANGE
   :board: e365
   :step_kind: code
   :within: PART_HYPOTHESES

   **Rules and decisions of the change** (new)
   code, from the graph: the rules of its activities, the decisions its nearest markers name

.. step:: breaks it?
   :id: STEP_BREAKS_IT
   :board: e367
   :step_kind: model_fork
   :within: PART_HYPOTHESES_EACH_RULE

   **breaks it?**
   model: yes or no

.. step:: Sort
   :id: STEP_SORT
   :board: e372
   :step_kind: code
   :within: PART_REVIEW

   **Sort** (new)
   code: by the scores; a generous top N go on

.. step:: Ask
   :id: STEP_ASK_THE_GATE_FAILS
   :board: e387
   :step_kind: ask
   :within: PART_UNDERSTAND

   **Ask** (new)
   the gate fails: again?

.. step:: Ask
   :id: STEP_ASK_NOT_SHOWN
   :board: e391
   :step_kind: ask
   :within: PART_UNDERSTAND

   **Ask** (new)
   not shown: a hint?

.. step:: The hint
   :id: STEP_THE_HINT_FOR_REPRO
   :board: e393
   :step_kind: person
   :within: PART_UNDERSTAND

   **The hint** (new)
   the caller's: how to show it

.. step:: Ask
   :id: STEP_ASK_CHANGE_NOTHING
   :board: e397
   :step_kind: ask
   :within: PART_UNDERSTAND

   **Ask** (new)
   change nothing?

.. step:: What to change
   :id: STEP_WHAT_TO_CHANGE
   :board: e399
   :step_kind: person
   :within: PART_UNDERSTAND

   **What to change** (new)
   the caller's words

.. step:: Ask
   :id: STEP_ASK_CHANGE_IT_ANYWAY
   :board: e403
   :step_kind: ask
   :within: PART_PLAN_EACH_REQUIREMENT

   **Ask** (new)
   change it anyway?

.. step:: What to keep
   :id: STEP_WHAT_TO_KEEP
   :board: e406
   :step_kind: person
   :within: PART_PLAN_EACH_REQUIREMENT

   **What to keep** (new)
   the caller's words: plan around it

.. step:: Why
   :id: STEP_WHY_THE_REQUIREMENT_MAY_CHANGE
   :board: e409
   :step_kind: person
   :within: PART_ATTEMPT_PLAN

   **Why** (new)
   the caller's reason, kept as their ruling

.. step:: Corrected already?
   :id: STEP_CORRECTED_ALREADY
   :board: e451
   :step_kind: code_fork
   :within: PART_CHANGE_IS_WRONG

   **Corrected already?** (new)
   code: 1 time, from the plan on

.. step:: Ask
   :id: STEP_ASK_NO_EDIT_PASSED
   :board: e412
   :step_kind: ask
   :within: PART_BUILD_EACH_ITEM

   **Ask** (new)
   no edit passed: a hint?

.. step:: The hint
   :id: STEP_THE_HINT_FOR_THE_EDIT
   :board: e413
   :step_kind: person
   :within: PART_BUILD_EACH_ITEM

   **The hint** (new)
   the caller's: what to try

.. step:: Ask
   :id: STEP_ASK_A_TEST_SAYS_THE_CHANGE_IS_WRONG
   :board: e414
   :step_kind: ask
   :within: PART_TESTS_EACH_FAILED_TEST

   **Ask** (new)
   the change is wrong?

.. step:: Why
   :id: STEP_WHY_THE_TEST_IS_WRONG
   :board: e416
   :step_kind: person
   :within: PART_TESTS_EACH_FAILED_TEST

   **Why** (new)
   the caller's words: the test is wrong

.. step:: Ask
   :id: STEP_ASK_THE_REVIEW_SAYS_THE_CHANGE_IS_WRONG
   :board: e422
   :step_kind: ask
   :within: PART_REVIEW_EACH_HYPOTHESIS

   **Ask** (new)
   the change is wrong?

.. step:: Why
   :id: STEP_WHY_THE_EXPERIMENT_IS_WRONG
   :board: e424
   :step_kind: person
   :within: PART_REVIEW_EACH_HYPOTHESIS

   **Why** (new)
   the caller's words: the experiment is wrong

.. step:: Cost
   :id: STEP_COST
   :board: e446
   :step_kind: model
   :within: PART_HYPOTHESES

   **Cost** (new)
   what the change could make slower where code runs often

.. step:: Done quickly
   :id: STEP_DONE_QUICKLY
   :board: e477
   :step_kind: model
   :within: PART_HYPOTHESES

   **Done quickly** (new)
   worked around, doubled or left for later

.. mark:: PARENT or WRONG: next; neither: ends 7
   :id: MARK_PARENT_OR_WRONG_NEXT_NEITHER_ENDS_7
   :board: e134
   :within: PART_PLAN_EACH_REQUIREMENT

   PARENT or WRONG: next; neither: ends 7

.. mark:: stop: ends 5
   :id: MARK_STOP_ENDS_5
   :board: e153
   :within: PART_BUILD_EACH_ITEM

   stop: ends 5

.. mark:: no: next
   :id: MARK_NO_NEXT
   :board: e167
   :within: PART_REVIEW_EACH_HYPOTHESIS

   no: next

.. mark:: yes: kept for filing
   :id: MARK_YES_KEPT_FOR_FILING
   :board: e168
   :within: PART_REVIEW_EACH_HYPOTHESIS

   yes: kept for filing

.. mark:: yes: noted
   :id: MARK_YES_NOTED
   :board: e182
   :within: PART_FINDINGS_EACH_ISSUE_FOUND

   yes: noted

.. mark:: ends 0: committed
   :id: MARK_ENDS_0_COMMITTED
   :board: e195
   :within: PART_PROVE

   ends 0: committed

.. mark:: then: the run fails
   :id: MARK_THEN_THE_RUN_FAILS
   :board: e249
   :within: PART_CHANGE_IS_WRONG

   then: the run fails

.. mark:: Net: the review's hypotheses test what no claim said
   :id: MARK_NET_THE_REVIEW_S_HYPOTHESES_TEST_WHAT
   :board: e333
   :within: PART_ATTEMPT_PLAN

   **Net:** the review's hypotheses test what no claim said

.. mark:: Net: the review's *what users see* branch catches a doc no list held
   :id: MARK_NET_THE_REVIEW_S_WHAT_USERS_SEE
   :board: e344
   :within: PART_ATTEMPT_PLAN

   **Net:** the review's *what users see* branch catches a doc no list held

.. mark:: Net: the review's *hollow tests* branch catches a case no list held
   :id: MARK_NET_THE_REVIEW_S_HOLLOW_TESTS_BRANCH
   :board: e361
   :within: PART_TESTS

   **Net:** the review's *hollow tests* branch catches a case no list held

.. mark:: Net: the review's *regressions* branch catches a caller no list held
   :id: MARK_NET_THE_REVIEW_S_REGRESSIONS_BRANCH_CATCHES
   :board: e379
   :within: PART_UNDERSTAND

   **Net:** the review's *regressions* branch catches a caller no list held

.. mark:: yes: a hypothesis
   :id: MARK_YES_A_HYPOTHESIS
   :board: e380
   :within: PART_HYPOTHESES_EACH_RULE

   yes: a hypothesis

.. mark:: yes: a decision
   :id: MARK_YES_A_DECISION
   :board: e460
   :within: PART_PLAN_EACH_DIFFERENCE

   yes: a decision

.. mark:: no: a hypothesis
   :id: MARK_NO_A_HYPOTHESIS
   :board: e468
   :within: PART_PLAN_EACH_DIFFERENCE

   no: a hypothesis

.. mark:: stop: ends 4
   :id: MARK_STOP_ENDS_4
   :board: e388
   :within: PART_UNDERSTAND

   stop: ends 4

.. mark:: stop: ends 3
   :id: MARK_STOP_ENDS_3
   :board: e392
   :within: PART_UNDERSTAND

   stop: ends 3

.. mark:: agree: ends 8
   :id: MARK_AGREE_ENDS_8
   :board: e398
   :within: PART_UNDERSTAND

   agree: ends 8

.. mark:: stop: ends 7
   :id: MARK_STOP_ENDS_7
   :board: e405
   :within: PART_PLAN_EACH_REQUIREMENT

   stop: ends 7

.. mark:: NONE: ends 8
   :id: MARK_NONE_ENDS_8
   :board: e439
   :within: PART_UNDERSTAND

   NONE: ends 8

.. mark:: none in 3 tries: ends 5
   :id: MARK_NONE_IN_3_TRIES_ENDS_5
   :board: e440
   :within: PART_BUILD_EACH_ITEM

   none in 3 tries: ends 5

.. mark:: no: it stays
   :id: MARK_NO_IT_STAYS
   :board: e485
   :within: PART_BUILD_EACH_ITEM

   no: it stays

.. mark:: agree: as code wrong
   :id: MARK_AGREE_AS_CODE_WRONG
   :board: e441
   :within: PART_TESTS_EACH_FAILED_TEST

   agree: as code wrong

.. mark:: agree: as the change's own
   :id: MARK_AGREE_AS_THE_CHANGE_S_OWN
   :board: e442
   :within: PART_REVIEW_EACH_HYPOTHESIS

   agree: as the change's own

.. flow:: Read the issue to understand
   :id: FLOW_READ_THE_ISSUE_TO_UNDERSTAND
   :board: e135
   :flow_kind: hands_on
   :carries: the issue's text
   :leaves: STEP_READ_THE_ISSUE
   :enters: STEP_UNDERSTAND

.. flow:: For each item to baseline
   :id: FLOW_UNDERSTAND_EACH_ITEM_TO_BASELINE
   :board: e136
   :flow_kind: orders
   :leaves: PART_UNDERSTAND_EACH_ITEM
   :enters: STEP_BASELINE

.. flow:: For each item to Where do text and code differ?
   :id: FLOW_UNDERSTAND_EACH_ITEM_TO_WHERE_DO_TEXT_AND_CODE_DIFFER
   :board: e457
   :flow_kind: hands_on
   :carries: what each holds
   :leaves: PART_UNDERSTAND_EACH_ITEM
   :enters: STEP_WHERE_DO_TEXT_AND_CODE_DIFFER

.. flow:: baseline to repro
   :id: FLOW_BASELINE_TO_REPRO
   :board: e137
   :flow_kind: orders
   :leaves: STEP_BASELINE
   :enters: STEP_REPRO

.. flow:: repro to decide
   :id: FLOW_REPRO_TO_DECIDE_TO_CHANGE
   :board: e138
   :flow_kind: hands_on
   :carries: what repro showed
   :leaves: STEP_REPRO
   :enters: STEP_DECIDE_TO_CHANGE

.. flow:: decide to Open the PR
   :id: FLOW_DECIDE_TO_CHANGE_TO_OPEN_THE_PR
   :board: e139
   :flow_kind: hands_on
   :carries: CHANGE
   :leaves: STEP_DECIDE_TO_CHANGE
   :enters: STEP_OPEN_THE_PR

.. flow:: Decisions to make to Is it on the list already?
   :id: FLOW_DECISIONS_TO_MAKE_TO_IS_IT_ON_THE_LIST_ALREADY
   :board: e475
   :flow_kind: hands_on
   :carries: each question
   :leaves: STEP_DECISIONS_TO_MAKE
   :enters: STEP_IS_IT_ON_THE_LIST_ALREADY

.. flow:: For each question to Which ways could it go?
   :id: FLOW_PLAN_EACH_QUESTION_TO_WHICH_WAYS_COULD_IT_GO
   :board: e476
   :flow_kind: hands_on
   :carries: what each repeats
   :leaves: PART_PLAN_EACH_QUESTION
   :enters: STEP_WHICH_WAYS_COULD_IT_GO

.. flow:: Which ways could it go? to Research or experiment?
   :id: FLOW_WHICH_WAYS_COULD_IT_GO_TO_RESEARCH_OR_EXPERIMENT
   :board: e140
   :flow_kind: hands_on
   :carries: each alternative
   :leaves: STEP_WHICH_WAYS_COULD_IT_GO
   :enters: STEP_RESEARCH_OR_EXPERIMENT

.. flow:: Research or experiment? to Research online
   :id: FLOW_RESEARCH_OR_EXPERIMENT_TO_RESEARCH_ONLINE
   :board: e141
   :flow_kind: hands_on
   :carries: what to find
   :leaves: STEP_RESEARCH_OR_EXPERIMENT
   :enters: STEP_RESEARCH_ONLINE

.. flow:: Research or experiment? to Experiment
   :id: FLOW_RESEARCH_OR_EXPERIMENT_TO_EXPERIMENT
   :board: e142
   :flow_kind: hands_on
   :carries: what to try
   :leaves: STEP_RESEARCH_OR_EXPERIMENT
   :enters: STEP_EXPERIMENT

.. flow:: Answer from the facts to Record it
   :id: FLOW_ANSWER_FROM_THE_FACTS_TO_RECORD_THE_EVIDENCE
   :board: e143
   :flow_kind: hands_on
   :carries: what it found
   :leaves: STEP_ANSWER_FROM_THE_FACTS
   :enters: STEP_RECORD_THE_EVIDENCE

.. flow:: Experiment to Record it
   :id: FLOW_EXPERIMENT_TO_RECORD_THE_EVIDENCE
   :board: e144
   :flow_kind: hands_on
   :carries: what it showed
   :leaves: STEP_EXPERIMENT
   :enters: STEP_RECORD_THE_EVIDENCE

.. flow:: Record it to Decide
   :id: FLOW_RECORD_THE_EVIDENCE_TO_DECIDE
   :board: e145
   :flow_kind: hands_on
   :carries: the evidence
   :leaves: STEP_RECORD_THE_EVIDENCE
   :enters: STEP_DECIDE

.. flow:: edit to apply
   :id: FLOW_EDIT_TO_APPLY
   :board: e154
   :flow_kind: hands_on
   :carries: the edit
   :leaves: STEP_EDIT
   :enters: STEP_APPLY

.. flow:: apply to check
   :id: FLOW_APPLY_TO_CHECK
   :board: e155
   :flow_kind: hands_on
   :carries: applied
   :leaves: STEP_APPLY
   :enters: STEP_CHECK

.. flow:: check to passed?
   :id: FLOW_CHECK_TO_PASSED
   :board: e156
   :flow_kind: hands_on
   :carries: BUILD's status
   :leaves: STEP_CHECK
   :enters: STEP_PASSED

.. flow:: passed? to Gut check
   :id: FLOW_PASSED_TO_GUT_CHECK
   :board: e157
   :flow_kind: hands_on
   :carries: the edit, its diff, the history so far
   :leaves: STEP_PASSED
   :enters: STEP_GUT_CHECK

.. flow:: The work list to Does the change touch it?
   :id: FLOW_THE_WORK_LIST_TO_DOES_THE_CHANGE_TOUCH_IT
   :board: e158
   :flow_kind: hands_on
   :carries: each item, the approach
   :leaves: STEP_THE_WORK_LIST
   :enters: STEP_DOES_THE_CHANGE_TOUCH_IT

.. flow:: Does the change touch it? to edit
   :id: FLOW_DOES_THE_CHANGE_TOUCH_IT_TO_EDIT
   :board: e484
   :flow_kind: hands_on
   :carries: yes: the item
   :leaves: STEP_DOES_THE_CHANGE_TOUCH_IT
   :enters: STEP_EDIT

.. flow:: Does the change touch it? to Write what takes its place
   :id: FLOW_DOES_THE_CHANGE_TOUCH_IT_TO_WRITE_WHAT_TAKES_ITS_PLACE
   :board: e487
   :flow_kind: hands_on
   :carries: a decision that stands
   :leaves: STEP_DOES_THE_CHANGE_TOUCH_IT
   :enters: STEP_WRITE_WHAT_TAKES_ITS_PLACE

.. flow:: Write what takes its place to edit
   :id: FLOW_WRITE_WHAT_TAKES_ITS_PLACE_TO_EDIT
   :board: e488
   :flow_kind: hands_on
   :carries: it is there
   :leaves: STEP_WRITE_WHAT_TAKES_ITS_PLACE
   :enters: STEP_EDIT

.. flow:: All hypotheses to Score it
   :id: FLOW_ALL_HYPOTHESES_TO_SCORE_IT
   :board: e169
   :flow_kind: hands_on
   :carries: each one
   :leaves: STEP_ALL_HYPOTHESES
   :enters: STEP_SCORE_IT

.. flow:: review-n to confirmed?
   :id: FLOW_REVIEW_N_TO_CONFIRMED
   :board: e170
   :flow_kind: hands_on
   :carries: verdict, what was seen
   :leaves: STEP_REVIEW_N
   :enters: STEP_CONFIRMED

.. flow:: confirmed? to experiment or code?
   :id: FLOW_CONFIRMED_TO_EXPERIMENT_OR_CODE
   :board: e171
   :flow_kind: hands_on
   :carries: the hypothesis, what was seen
   :leaves: STEP_CONFIRMED
   :enters: STEP_EXPERIMENT_OR_CODE

.. flow:: experiment or code? to base-n
   :id: FLOW_EXPERIMENT_OR_CODE_TO_BASE_N
   :board: e172
   :flow_kind: hands_on
   :carries: code wrong: why
   :leaves: STEP_EXPERIMENT_OR_CODE
   :enters: STEP_BASE_N

.. flow:: base-n to older, and not asked for?
   :id: FLOW_BASE_N_TO_OLDER_AND_NOT_ASKED_FOR
   :board: e173
   :flow_kind: hands_on
   :carries: verdict on the base
   :leaves: STEP_BASE_N
   :enters: STEP_OLDER_AND_NOT_ASKED_FOR

.. flow:: seek-n to Search
   :id: FLOW_SEEK_N_TO_SEARCH
   :board: e183
   :flow_kind: hands_on
   :carries: title, search words
   :leaves: STEP_SEEK_N
   :enters: STEP_SEARCH

.. flow:: Search to the same defect?
   :id: FLOW_SEARCH_TO_THE_SAME_DEFECT
   :board: e184
   :flow_kind: hands_on
   :carries: each issue
   :leaves: STEP_SEARCH
   :enters: STEP_THE_SAME_DEFECT

.. flow:: For each issue found to section-n-i
   :id: FLOW_FINDINGS_EACH_ISSUE_FOUND_TO_SECTION_N_I
   :board: e185
   :flow_kind: hands_on
   :carries: none the same: the finding
   :leaves: PART_FINDINGS_EACH_ISSUE_FOUND
   :enters: STEP_SECTION_N_I

.. flow:: section-n-i to File it
   :id: FLOW_SECTION_N_I_TO_FILE_IT
   :board: e186
   :flow_kind: hands_on
   :carries: the sections
   :leaves: STEP_SECTION_N_I
   :enters: STEP_FILE_IT

.. flow:: For each hypothesis in the top N to seek-n
   :id: FLOW_REVIEW_EACH_HYPOTHESIS_TO_SEEK_N
   :board: e187
   :flow_kind: orders
   :leaves: PART_REVIEW_EACH_HYPOTHESIS
   :enters: STEP_SEEK_N

.. flow:: revert-label to gate
   :id: FLOW_REVERT_LABEL_TO_GATE
   :board: e196
   :flow_kind: orders
   :leaves: STEP_REVERT_LABEL
   :enters: STEP_GATE

.. flow:: gate to message
   :id: FLOW_GATE_TO_MESSAGE
   :board: e197
   :flow_kind: hands_on
   :carries: the gate's status
   :leaves: STEP_GATE
   :enters: STEP_MESSAGE

.. flow:: message to One commit
   :id: FLOW_MESSAGE_TO_ONE_COMMIT
   :board: e198
   :flow_kind: hands_on
   :carries: the message
   :leaves: STEP_MESSAGE
   :enters: STEP_ONE_COMMIT

.. flow:: One commit to Push the work
   :id: FLOW_ONE_COMMIT_TO_PUSH_THE_WORK
   :board: e199
   :flow_kind: hands_on
   :carries: the commit
   :leaves: STEP_ONE_COMMIT
   :enters: STEP_PUSH_THE_WORK

.. flow:: Push the work to ends 0: committed
   :id: FLOW_PUSH_THE_WORK_TO_ENDS_0_COMMITTED
   :board: e200
   :flow_kind: orders
   :leaves: STEP_PUSH_THE_WORK
   :enters: MARK_ENDS_0_COMMITTED

.. flow:: File it to revert-label
   :id: FLOW_FILE_IT_TO_REVERT_LABEL
   :board: e201
   :flow_kind: orders
   :leaves: STEP_FILE_IT
   :enters: STEP_REVERT_LABEL

.. flow:: 1 · Understand and reproduce: nothing changes yet to 2 · Plan: every decision settled by evidence first
   :id: FLOW_UNDERSTAND_TO_PLAN
   :board: e202
   :flow_kind: from_back
   :carries: the issue, facts, differences, what repro showed
   :leaves: PART_UNDERSTAND
   :enters: PART_PLAN

.. flow:: The attempt's plan: written, its claims measured, pushed, what it changes, the work list to 3 · Build: the implementation, then its tests
   :id: FLOW_ATTEMPT_PLAN_TO_BUILD
   :board: e203
   :flow_kind: from_back
   :carries: the plan's items, its approach
   :leaves: PART_ATTEMPT_PLAN
   :enters: PART_BUILD

.. flow:: 3 · Build: the implementation, then its tests to 4 · Review: hypotheses, each tested by experiment
   :id: FLOW_BUILD_TO_REVIEW
   :board: e204
   :flow_kind: from_back
   :carries: the diff
   :leaves: PART_BUILD
   :enters: PART_REVIEW

.. flow:: 4 · Review: hypotheses, each tested by experiment to 5 · Findings: each one kept searched for, then filed; 3 at most
   :id: FLOW_REVIEW_TO_FINDINGS
   :board: e205
   :flow_kind: from_back
   :carries: the findings kept
   :leaves: PART_REVIEW
   :enters: PART_FINDINGS

.. flow:: 3 · Build: the implementation, then its tests to 6 · Prove and finish
   :id: FLOW_BUILD_TO_PROVE
   :board: e206
   :flow_kind: from_back
   :carries: the commits, the diff
   :leaves: PART_BUILD
   :enters: PART_PROVE

.. flow:: 1 · Understand and reproduce: nothing changes yet to 4 · Review: hypotheses, each tested by experiment
   :id: FLOW_UNDERSTAND_TO_REVIEW
   :board: e207
   :flow_kind: from_back
   :carries: facts
   :leaves: PART_UNDERSTAND
   :enters: PART_REVIEW

.. flow:: 1 · Understand and reproduce: nothing changes yet to 6 · Prove and finish
   :id: FLOW_UNDERSTAND_TO_PROVE
   :board: e208
   :flow_kind: from_back
   :carries: what repro showed
   :leaves: PART_UNDERSTAND
   :enters: PART_PROVE

.. flow:: The attempt's plan: written, its claims measured, pushed, what it changes, the work list to 6 · Prove and finish
   :id: FLOW_ATTEMPT_PLAN_TO_PROVE
   :board: e209
   :flow_kind: from_back
   :carries: the plan
   :leaves: PART_ATTEMPT_PLAN
   :enters: PART_PROVE

.. flow:: Decide to Write the plan
   :id: FLOW_DECIDE_TO_WRITE_THE_PLAN
   :board: e210
   :flow_kind: hands_on
   :carries: the decisions, their evidence
   :leaves: STEP_DECIDE
   :enters: STEP_WRITE_THE_PLAN

.. flow:: Write the plan to Measure it again
   :id: FLOW_WRITE_THE_PLAN_TO_MEASURE_IT_AGAIN
   :board: e211
   :flow_kind: hands_on
   :carries: the plan
   :leaves: STEP_WRITE_THE_PLAN
   :enters: STEP_MEASURE_IT_AGAIN

.. flow:: Write the plan to What comes out otherwise?
   :id: FLOW_WRITE_THE_PLAN_TO_WHAT_COMES_OUT_OTHERWISE
   :board: e465
   :flow_kind: hands_on
   :carries: the plan
   :leaves: STEP_WRITE_THE_PLAN
   :enters: STEP_WHAT_COMES_OUT_OTHERWISE

.. flow:: What comes out otherwise? to Does the issue ask for it?
   :id: FLOW_WHAT_COMES_OUT_OTHERWISE_TO_DOES_THE_ISSUE_ASK_FOR_IT
   :board: e466
   :flow_kind: hands_on
   :carries: each outcome
   :leaves: STEP_WHAT_COMES_OUT_OTHERWISE
   :enters: STEP_DOES_THE_ISSUE_ASK_FOR_IT

.. flow:: For each such outcome to Measure it again
   :id: FLOW_PLAN_EACH_OUTCOME_TO_MEASURE_IT_AGAIN
   :board: e467
   :flow_kind: hands_on
   :carries: each, and if asked for
   :leaves: PART_PLAN_EACH_OUTCOME
   :enters: STEP_MEASURE_IT_AGAIN

.. flow:: Correct the plan to The plan pushed
   :id: FLOW_CORRECT_THE_PLAN_TO_THE_PLAN_PUSHED
   :board: e212
   :flow_kind: hands_on
   :carries: the plan, measured
   :leaves: STEP_CORRECT_THE_PLAN
   :enters: STEP_THE_PLAN_PUSHED

.. flow:: The plan pushed to Requirements changed
   :id: FLOW_THE_PLAN_PUSHED_TO_REQUIREMENTS_CHANGED
   :board: e213
   :flow_kind: hands_on
   :carries: the plan's changed requirements
   :leaves: STEP_THE_PLAN_PUSHED
   :enters: STEP_REQUIREMENTS_CHANGED

.. flow:: Open the PR to Decisions to make
   :id: FLOW_OPEN_THE_PR_TO_DECISIONS_TO_MAKE
   :board: e214
   :flow_kind: hands_on
   :carries: the PR's number
   :leaves: STEP_OPEN_THE_PR
   :enters: STEP_DECISIONS_TO_MAKE

.. flow:: For each difference to Decisions to make
   :id: FLOW_PLAN_EACH_DIFFERENCE_TO_DECISIONS_TO_MAKE
   :board: e461
   :flow_kind: hands_on
   :carries: each yes
   :leaves: PART_PLAN_EACH_DIFFERENCE
   :enters: STEP_DECISIONS_TO_MAKE

.. flow:: Does the issue settle it? to Has its code to be altered?
   :id: FLOW_DOES_THE_ISSUE_SETTLE_IT_TO_HAS_ITS_CODE_TO_BE_ALTERED
   :board: e470
   :flow_kind: hands_on
   :carries: no: the difference
   :leaves: STEP_DOES_THE_ISSUE_SETTLE_IT
   :enters: STEP_HAS_ITS_CODE_TO_BE_ALTERED

.. flow:: For each difference to All hypotheses
   :id: FLOW_PLAN_EACH_DIFFERENCE_TO_ALL_HYPOTHESES
   :board: e471
   :flow_kind: from_back
   :carries: each the change leaves as it is
   :leaves: PART_PLAN_EACH_DIFFERENCE
   :enters: STEP_ALL_HYPOTHESES

.. flow:: understand to repro
   :id: FLOW_UNDERSTAND_TO_REPRO
   :board: e215
   :flow_kind: from_back
   :carries: the claim
   :leaves: STEP_UNDERSTAND
   :enters: STEP_REPRO

.. flow:: Gut check to approved?
   :id: FLOW_GUT_CHECK_TO_APPROVED
   :board: e217
   :flow_kind: hands_on
   :carries: obvious errors, if any
   :leaves: STEP_GUT_CHECK
   :enters: STEP_APPROVED

.. flow:: approved? to edit
   :id: FLOW_APPROVED_TO_EDIT
   :board: e218
   :flow_kind: hands_on
   :carries: the edit, the verdict, the whole history
   :leaves: STEP_APPROVED
   :enters: STEP_EDIT

.. flow:: Four branches to Positive tests
   :id: FLOW_FOUR_BRANCHES_TO_POSITIVE_TESTS
   :board: e231
   :flow_kind: hands_on
   :carries: change, intent
   :leaves: STEP_FOUR_BRANCHES
   :enters: STEP_POSITIVE_TESTS

.. flow:: Four branches to Edge cases
   :id: FLOW_FOUR_BRANCHES_TO_EDGE_CASES
   :board: e232
   :flow_kind: hands_on
   :carries: change, intent
   :leaves: STEP_FOUR_BRANCHES
   :enters: STEP_EDGE_CASES

.. flow:: Four branches to Negative tests
   :id: FLOW_FOUR_BRANCHES_TO_NEGATIVE_TESTS
   :board: e233
   :flow_kind: hands_on
   :carries: change, intent
   :leaves: STEP_FOUR_BRANCHES
   :enters: STEP_NEGATIVE_TESTS

.. flow:: Four branches to Revert-proof tests
   :id: FLOW_FOUR_BRANCHES_TO_REVERT_PROOF_TESTS
   :board: e234
   :flow_kind: hands_on
   :carries: change, intent
   :leaves: STEP_FOUR_BRANCHES
   :enters: STEP_REVERT_PROOF_TESTS

.. flow:: For each case to All new tests run
   :id: FLOW_TESTS_EACH_POSITIVE_CASE_TO_ALL_NEW_TESTS_RUN
   :board: e235
   :flow_kind: hands_on
   :carries: its tests
   :leaves: PART_TESTS_EACH_POSITIVE_CASE
   :enters: STEP_ALL_NEW_TESTS_RUN

.. flow:: For each case to All new tests run
   :id: FLOW_TESTS_EACH_EDGE_CASE_TO_ALL_NEW_TESTS_RUN
   :board: e236
   :flow_kind: hands_on
   :carries: its tests
   :leaves: PART_TESTS_EACH_EDGE_CASE
   :enters: STEP_ALL_NEW_TESTS_RUN

.. flow:: For each case to All new tests run
   :id: FLOW_TESTS_EACH_NEGATIVE_CASE_TO_ALL_NEW_TESTS_RUN
   :board: e237
   :flow_kind: hands_on
   :carries: its tests
   :leaves: PART_TESTS_EACH_NEGATIVE_CASE
   :enters: STEP_ALL_NEW_TESTS_RUN

.. flow:: Revert-proof tests to Write the test
   :id: FLOW_REVERT_PROOF_TESTS_TO_WRITE_A_REVERT_PROOF_TEST
   :board: e238
   :flow_kind: hands_on
   :carries: each case
   :leaves: STEP_REVERT_PROOF_TESTS
   :enters: STEP_WRITE_A_REVERT_PROOF_TEST

.. flow:: Revert-proof tests to Write the old behaviour back
   :id: FLOW_REVERT_PROOF_TESTS_TO_WRITE_THE_OLD_BEHAVIOUR_BACK
   :board: e490
   :flow_kind: hands_on
   :carries: the cases
   :leaves: STEP_REVERT_PROOF_TESTS
   :enters: STEP_WRITE_THE_OLD_BEHAVIOUR_BACK

.. flow:: Write the old behaviour back to Run it twice
   :id: FLOW_WRITE_THE_OLD_BEHAVIOUR_BACK_TO_RUN_IT_TWICE
   :board: e491
   :flow_kind: hands_on
   :carries: what it did before
   :leaves: STEP_WRITE_THE_OLD_BEHAVIOUR_BACK
   :enters: STEP_RUN_IT_TWICE

.. flow:: Write the test to Run it twice
   :id: FLOW_WRITE_A_REVERT_PROOF_TEST_TO_RUN_IT_TWICE
   :board: e239
   :flow_kind: hands_on
   :carries: the test
   :leaves: STEP_WRITE_A_REVERT_PROOF_TEST
   :enters: STEP_RUN_IT_TWICE

.. flow:: Run it twice to proves it?
   :id: FLOW_RUN_IT_TWICE_TO_PROVES_IT
   :board: e240
   :flow_kind: hands_on
   :carries: both results
   :leaves: STEP_RUN_IT_TWICE
   :enters: STEP_PROVES_IT

.. flow:: For each case to All new tests run
   :id: FLOW_TESTS_EACH_REVERT_PROOF_CASE_TO_ALL_NEW_TESTS_RUN
   :board: e241
   :flow_kind: hands_on
   :carries: its proven tests
   :leaves: PART_TESTS_EACH_REVERT_PROOF_CASE
   :enters: STEP_ALL_NEW_TESTS_RUN

.. flow:: All new tests run to any failed?
   :id: FLOW_ALL_NEW_TESTS_RUN_TO_ANY_FAILED
   :board: e242
   :flow_kind: hands_on
   :carries: each result
   :leaves: STEP_ALL_NEW_TESTS_RUN
   :enters: STEP_ANY_FAILED

.. flow:: approved? to Four branches
   :id: FLOW_APPROVED_TO_FOUR_BRANCHES
   :board: e243
   :flow_kind: hands_on
   :carries: the commits, the intent
   :leaves: STEP_APPROVED
   :enters: STEP_FOUR_BRANCHES

.. flow:: any failed? to test or code?
   :id: FLOW_ANY_FAILED_TO_TEST_OR_CODE
   :board: e250
   :flow_kind: hands_on
   :carries: each failed test
   :leaves: STEP_ANY_FAILED
   :enters: STEP_TEST_OR_CODE

.. flow:: test or code? to Fix the test
   :id: FLOW_TEST_OR_CODE_TO_FIX_THE_TEST
   :board: e251
   :flow_kind: hands_on
   :carries: test wrong: why
   :leaves: STEP_TEST_OR_CODE
   :enters: STEP_FIX_THE_TEST

.. flow:: test or code? to Corrected already?
   :id: FLOW_TEST_OR_CODE_TO_CORRECTED_ALREADY
   :board: e252
   :flow_kind: hands_on
   :carries: code wrong: why
   :leaves: STEP_TEST_OR_CODE
   :enters: STEP_CORRECTED_ALREADY

.. flow:: What went wrong? to Does the evidence support it?
   :id: FLOW_WHAT_WENT_WRONG_TO_DOES_THE_EVIDENCE_SUPPORT_IT
   :board: e253
   :flow_kind: hands_on
   :carries: each cause
   :leaves: STEP_WHAT_WENT_WRONG
   :enters: STEP_DOES_THE_EVIDENCE_SUPPORT_IT

.. flow:: Record it to then: the run fails
   :id: FLOW_RECORD_WHAT_WENT_WRONG_TO_THEN_THE_RUN_FAILS
   :board: e254
   :flow_kind: orders
   :leaves: STEP_RECORD_WHAT_WENT_WRONG
   :enters: MARK_THEN_THE_RUN_FAILS

.. flow:: any failed? to Eight branches
   :id: FLOW_ANY_FAILED_TO_EIGHT_BRANCHES
   :board: e255
   :flow_kind: orders
   :leaves: STEP_ANY_FAILED
   :enters: STEP_EIGHT_BRANCHES

.. flow:: For each item to decide
   :id: FLOW_UNDERSTAND_EACH_ITEM_TO_DECIDE_TO_CHANGE
   :board: e256
   :flow_kind: from_back
   :carries: facts
   :leaves: PART_UNDERSTAND_EACH_ITEM
   :enters: STEP_DECIDE_TO_CHANGE

.. flow:: Fix the test to All new tests run
   :id: FLOW_FIX_THE_TEST_TO_ALL_NEW_TESTS_RUN
   :board: e257
   :flow_kind: hands_on
   :carries: the fixed test
   :leaves: STEP_FIX_THE_TEST
   :enters: STEP_ALL_NEW_TESTS_RUN

.. flow:: experiment or code? to Fix the experiment
   :id: FLOW_EXPERIMENT_OR_CODE_TO_FIX_THE_EXPERIMENT
   :board: e269
   :flow_kind: hands_on
   :carries: experiment wrong: why
   :leaves: STEP_EXPERIMENT_OR_CODE
   :enters: STEP_FIX_THE_EXPERIMENT

.. flow:: Fix the experiment to review-n
   :id: FLOW_FIX_THE_EXPERIMENT_TO_REVIEW_N
   :board: e270
   :flow_kind: hands_on
   :carries: the fixed experiment
   :leaves: STEP_FIX_THE_EXPERIMENT
   :enters: STEP_REVIEW_N

.. flow:: older, and not asked for? to Corrected already?
   :id: FLOW_OLDER_AND_NOT_ASKED_FOR_TO_CORRECTED_ALREADY
   :board: e272
   :flow_kind: hands_on
   :carries: the change's own: why
   :leaves: STEP_OLDER_AND_NOT_ASKED_FOR
   :enters: STEP_CORRECTED_ALREADY

.. flow:: Corrected already? to Write the plan
   :id: FLOW_CORRECTED_ALREADY_TO_WRITE_THE_PLAN
   :board: e452
   :flow_kind: hands_on
   :carries: no: what was found wrong
   :leaves: STEP_CORRECTED_ALREADY
   :enters: STEP_WRITE_THE_PLAN

.. flow:: Corrected already? to What went wrong?
   :id: FLOW_CORRECTED_ALREADY_TO_WHAT_WENT_WRONG
   :board: e453
   :flow_kind: hands_on
   :carries: yes: why
   :leaves: STEP_CORRECTED_ALREADY
   :enters: STEP_WHAT_WENT_WRONG

.. flow:: Eight branches to Regressions
   :id: FLOW_EIGHT_BRANCHES_TO_REGRESSIONS
   :board: e273
   :flow_kind: hands_on
   :carries: the diff
   :leaves: STEP_EIGHT_BRANCHES
   :enters: STEP_REGRESSIONS

.. flow:: Eight branches to Undone
   :id: FLOW_EIGHT_BRANCHES_TO_UNDONE
   :board: e274
   :flow_kind: hands_on
   :carries: the diff
   :leaves: STEP_EIGHT_BRANCHES
   :enters: STEP_UNDONE

.. flow:: Eight branches to New defects
   :id: FLOW_EIGHT_BRANCHES_TO_NEW_DEFECTS
   :board: e275
   :flow_kind: hands_on
   :carries: the diff
   :leaves: STEP_EIGHT_BRANCHES
   :enters: STEP_NEW_DEFECTS

.. flow:: Eight branches to What users see
   :id: FLOW_EIGHT_BRANCHES_TO_WHAT_USERS_SEE
   :board: e276
   :flow_kind: hands_on
   :carries: the diff
   :leaves: STEP_EIGHT_BRANCHES
   :enters: STEP_WHAT_USERS_SEE

.. flow:: Eight branches to Rules broken
   :id: FLOW_EIGHT_BRANCHES_TO_RULES_BROKEN
   :board: e277
   :flow_kind: hands_on
   :carries: the diff
   :leaves: STEP_EIGHT_BRANCHES
   :enters: STEP_RULES_BROKEN

.. flow:: Eight branches to Hollow tests
   :id: FLOW_EIGHT_BRANCHES_TO_HOLLOW_TESTS
   :board: e278
   :flow_kind: hands_on
   :carries: the diff
   :leaves: STEP_EIGHT_BRANCHES
   :enters: STEP_HOLLOW_TESTS

.. flow:: Regressions to All hypotheses
   :id: FLOW_REGRESSIONS_TO_ALL_HYPOTHESES
   :board: e279
   :flow_kind: hands_on
   :carries: its list
   :leaves: STEP_REGRESSIONS
   :enters: STEP_ALL_HYPOTHESES

.. flow:: Undone to All hypotheses
   :id: FLOW_UNDONE_TO_ALL_HYPOTHESES
   :board: e280
   :flow_kind: hands_on
   :carries: its list
   :leaves: STEP_UNDONE
   :enters: STEP_ALL_HYPOTHESES

.. flow:: New defects to All hypotheses
   :id: FLOW_NEW_DEFECTS_TO_ALL_HYPOTHESES
   :board: e281
   :flow_kind: hands_on
   :carries: its list
   :leaves: STEP_NEW_DEFECTS
   :enters: STEP_ALL_HYPOTHESES

.. flow:: What users see to All hypotheses
   :id: FLOW_WHAT_USERS_SEE_TO_ALL_HYPOTHESES
   :board: e282
   :flow_kind: hands_on
   :carries: its list
   :leaves: STEP_WHAT_USERS_SEE
   :enters: STEP_ALL_HYPOTHESES

.. flow:: Rules broken to All hypotheses
   :id: FLOW_RULES_BROKEN_TO_ALL_HYPOTHESES
   :board: e283
   :flow_kind: hands_on
   :carries: its list
   :leaves: STEP_RULES_BROKEN
   :enters: STEP_ALL_HYPOTHESES

.. flow:: Hollow tests to All hypotheses
   :id: FLOW_HOLLOW_TESTS_TO_ALL_HYPOTHESES
   :board: e284
   :flow_kind: hands_on
   :carries: its list
   :leaves: STEP_HOLLOW_TESTS
   :enters: STEP_ALL_HYPOTHESES

.. flow:: Sort to review-n
   :id: FLOW_SORT_TO_REVIEW_N
   :board: e285
   :flow_kind: hands_on
   :carries: the top N
   :leaves: STEP_SORT
   :enters: STEP_REVIEW_N

.. flow:: What matters here? to Candidates
   :id: FLOW_WHAT_MATTERS_HERE_TO_CANDIDATES
   :board: e322
   :flow_kind: hands_on
   :carries: new items it saw
   :leaves: STEP_WHAT_MATTERS_HERE
   :enters: STEP_CANDIDATES

.. flow:: Candidates to What matters here?
   :id: FLOW_CANDIDATES_TO_WHAT_MATTERS_HERE
   :board: e323
   :flow_kind: hands_on
   :carries: each item
   :leaves: STEP_CANDIDATES
   :enters: STEP_WHAT_MATTERS_HERE

.. flow:: understand to Candidates
   :id: FLOW_UNDERSTAND_TO_CANDIDATES
   :board: e324
   :flow_kind: hands_on
   :carries: its list
   :leaves: STEP_UNDERSTAND
   :enters: STEP_CANDIDATES

.. flow:: Answer from the facts to Research online
   :id: FLOW_ANSWER_FROM_THE_FACTS_TO_RESEARCH_ONLINE
   :board: e328
   :flow_kind: hands_on
   :carries: one more query
   :leaves: STEP_ANSWER_FROM_THE_FACTS
   :enters: STEP_RESEARCH_ONLINE

.. flow:: Research online to What does it say?
   :id: FLOW_RESEARCH_ONLINE_TO_WHAT_DOES_IT_SAY
   :board: e329
   :flow_kind: hands_on
   :carries: each query
   :leaves: STEP_RESEARCH_ONLINE
   :enters: STEP_WHAT_DOES_IT_SAY

.. flow:: What does it say? to Answer from the facts
   :id: FLOW_WHAT_DOES_IT_SAY_TO_ANSWER_FROM_THE_FACTS
   :board: e330
   :flow_kind: hands_on
   :carries: what it says
   :leaves: STEP_WHAT_DOES_IT_SAY
   :enters: STEP_ANSWER_FROM_THE_FACTS

.. flow:: Measure it again to Does the plan depend on it?
   :id: FLOW_MEASURE_IT_AGAIN_TO_DOES_THE_PLAN_DEPEND_ON_IT
   :board: e335
   :flow_kind: hands_on
   :carries: each claim
   :leaves: STEP_MEASURE_IT_AGAIN
   :enters: STEP_DOES_THE_PLAN_DEPEND_ON_IT

.. flow:: Does the plan depend on it? to Experiment
   :id: FLOW_DOES_THE_PLAN_DEPEND_ON_IT_TO_EXPERIMENT_ON_A_CLAIM
   :board: e481
   :flow_kind: hands_on
   :carries: yes: the claim
   :leaves: STEP_DOES_THE_PLAN_DEPEND_ON_IT
   :enters: STEP_EXPERIMENT_ON_A_CLAIM

.. flow:: Does the plan depend on it? to Record it
   :id: FLOW_DOES_THE_PLAN_DEPEND_ON_IT_TO_RECORD_WHAT_A_CLAIM_SHOWED
   :board: e482
   :flow_kind: hands_on
   :carries: no: why
   :leaves: STEP_DOES_THE_PLAN_DEPEND_ON_IT
   :enters: STEP_RECORD_WHAT_A_CLAIM_SHOWED

.. flow:: Experiment to Record it
   :id: FLOW_EXPERIMENT_ON_A_CLAIM_TO_RECORD_WHAT_A_CLAIM_SHOWED
   :board: e455
   :flow_kind: hands_on
   :carries: what it showed
   :leaves: STEP_EXPERIMENT_ON_A_CLAIM
   :enters: STEP_RECORD_WHAT_A_CLAIM_SHOWED

.. flow:: For each claim to Correct the plan
   :id: FLOW_PLAN_EACH_CLAIM_TO_CORRECT_THE_PLAN
   :board: e336
   :flow_kind: hands_on
   :carries: the results
   :leaves: PART_PLAN_EACH_CLAIM
   :enters: STEP_CORRECT_THE_PLAN

.. flow:: Requirements changed to Impact
   :id: FLOW_REQUIREMENTS_CHANGED_TO_IMPACT
   :board: e340
   :flow_kind: hands_on
   :carries: each requirement
   :leaves: STEP_REQUIREMENTS_CHANGED
   :enters: STEP_IMPACT

.. flow:: Impact to PARENT or WRONG?
   :id: FLOW_IMPACT_TO_PARENT_OR_WRONG
   :board: e341
   :flow_kind: hands_on
   :carries: its impact
   :leaves: STEP_IMPACT
   :enters: STEP_PARENT_OR_WRONG

.. flow:: For each requirement to The work list
   :id: FLOW_PLAN_EACH_REQUIREMENT_TO_THE_WORK_LIST
   :board: e342
   :flow_kind: hands_on
   :carries: their reasons
   :leaves: PART_PLAN_EACH_REQUIREMENT
   :enters: STEP_THE_WORK_LIST

.. flow:: Write the test to Positive tests
   :id: FLOW_WRITE_A_POSITIVE_TEST_TO_POSITIVE_TESTS
   :board: e353
   :flow_kind: hands_on
   :carries: a case it noticed
   :leaves: STEP_WRITE_A_POSITIVE_TEST
   :enters: STEP_POSITIVE_TESTS

.. flow:: Write the test to Edge cases
   :id: FLOW_WRITE_AN_EDGE_CASE_TEST_TO_EDGE_CASES
   :board: e354
   :flow_kind: hands_on
   :carries: a case it noticed
   :leaves: STEP_WRITE_AN_EDGE_CASE_TEST
   :enters: STEP_EDGE_CASES

.. flow:: Write the test to Negative tests
   :id: FLOW_WRITE_A_NEGATIVE_TEST_TO_NEGATIVE_TESTS
   :board: e355
   :flow_kind: hands_on
   :carries: a case it noticed
   :leaves: STEP_WRITE_A_NEGATIVE_TEST
   :enters: STEP_NEGATIVE_TESTS

.. flow:: Write the test to Revert-proof tests
   :id: FLOW_WRITE_A_REVERT_PROOF_TEST_TO_REVERT_PROOF_TESTS
   :board: e356
   :flow_kind: hands_on
   :carries: a case it noticed
   :leaves: STEP_WRITE_A_REVERT_PROOF_TEST
   :enters: STEP_REVERT_PROOF_TESTS

.. flow:: Positive tests to Write the test
   :id: FLOW_POSITIVE_TESTS_TO_WRITE_A_POSITIVE_TEST
   :board: e357
   :flow_kind: hands_on
   :carries: each case
   :leaves: STEP_POSITIVE_TESTS
   :enters: STEP_WRITE_A_POSITIVE_TEST

.. flow:: Edge cases to Write the test
   :id: FLOW_EDGE_CASES_TO_WRITE_AN_EDGE_CASE_TEST
   :board: e358
   :flow_kind: hands_on
   :carries: each case
   :leaves: STEP_EDGE_CASES
   :enters: STEP_WRITE_AN_EDGE_CASE_TEST

.. flow:: Negative tests to Write the test
   :id: FLOW_NEGATIVE_TESTS_TO_WRITE_A_NEGATIVE_TEST
   :board: e359
   :flow_kind: hands_on
   :carries: each case
   :leaves: STEP_NEGATIVE_TESTS
   :enters: STEP_WRITE_A_NEGATIVE_TEST

.. flow:: Eight branches to Rules and decisions of the change
   :id: FLOW_EIGHT_BRANCHES_TO_RULES_AND_DECISIONS_OF_THE_CHANGE
   :board: e368
   :flow_kind: hands_on
   :carries: the diff
   :leaves: STEP_EIGHT_BRANCHES
   :enters: STEP_RULES_AND_DECISIONS_OF_THE_CHANGE

.. flow:: Rules and decisions of the change to breaks it?
   :id: FLOW_RULES_AND_DECISIONS_OF_THE_CHANGE_TO_BREAKS_IT
   :board: e369
   :flow_kind: hands_on
   :carries: each rule or decision
   :leaves: STEP_RULES_AND_DECISIONS_OF_THE_CHANGE
   :enters: STEP_BREAKS_IT

.. flow:: For each rule or decision to All hypotheses
   :id: FLOW_HYPOTHESES_EACH_RULE_TO_ALL_HYPOTHESES
   :board: e370
   :flow_kind: hands_on
   :carries: each yes
   :leaves: PART_HYPOTHESES_EACH_RULE
   :enters: STEP_ALL_HYPOTHESES

.. flow:: For each hypothesis to Sort
   :id: FLOW_HYPOTHESES_EACH_TO_SCORE_TO_SORT
   :board: e373
   :flow_kind: hands_on
   :carries: the scores
   :leaves: PART_HYPOTHESES_EACH_TO_SCORE
   :enters: STEP_SORT

.. flow:: For each cause to Record it
   :id: FLOW_CHANGE_IS_WRONG_EACH_CAUSE_TO_RECORD_WHAT_WENT_WRONG
   :board: e381
   :flow_kind: hands_on
   :carries: the causes it supports
   :leaves: PART_CHANGE_IS_WRONG_EACH_CAUSE
   :enters: STEP_RECORD_WHAT_WENT_WRONG

.. flow:: baseline to Ask
   :id: FLOW_BASELINE_TO_ASK_THE_GATE_FAILS
   :board: e389
   :flow_kind: asks
   :carries: asking: what failed
   :leaves: STEP_BASELINE
   :enters: STEP_ASK_THE_GATE_FAILS

.. flow:: Ask to baseline
   :id: FLOW_ASK_THE_GATE_FAILS_TO_BASELINE
   :board: e390
   :flow_kind: asks
   :carries: fixed outside the run: again
   :leaves: STEP_ASK_THE_GATE_FAILS
   :enters: STEP_BASELINE

.. flow:: repro to Ask
   :id: FLOW_REPRO_TO_ASK_NOT_SHOWN
   :board: e394
   :flow_kind: asks
   :carries: asking: what it tried
   :leaves: STEP_REPRO
   :enters: STEP_ASK_NOT_SHOWN

.. flow:: Ask to The hint
   :id: FLOW_ASK_NOT_SHOWN_TO_THE_HINT_FOR_REPRO
   :board: e395
   :flow_kind: asks
   :carries: a hint
   :leaves: STEP_ASK_NOT_SHOWN
   :enters: STEP_THE_HINT_FOR_REPRO

.. flow:: The hint to repro
   :id: FLOW_THE_HINT_FOR_REPRO_TO_REPRO
   :board: e396
   :flow_kind: asks
   :carries: how to show it
   :leaves: STEP_THE_HINT_FOR_REPRO
   :enters: STEP_REPRO

.. flow:: decide to Ask
   :id: FLOW_DECIDE_TO_CHANGE_TO_ASK_CHANGE_NOTHING
   :board: e400
   :flow_kind: asks
   :carries: asking: why
   :leaves: STEP_DECIDE_TO_CHANGE
   :enters: STEP_ASK_CHANGE_NOTHING

.. flow:: Ask to What to change
   :id: FLOW_ASK_CHANGE_NOTHING_TO_WHAT_TO_CHANGE
   :board: e401
   :flow_kind: asks
   :carries: change it
   :leaves: STEP_ASK_CHANGE_NOTHING
   :enters: STEP_WHAT_TO_CHANGE

.. flow:: What to change to Open the PR
   :id: FLOW_WHAT_TO_CHANGE_TO_OPEN_THE_PR
   :board: e402
   :flow_kind: asks
   :carries: their words
   :leaves: STEP_WHAT_TO_CHANGE
   :enters: STEP_OPEN_THE_PR

.. flow:: PARENT or WRONG? to Ask
   :id: FLOW_PARENT_OR_WRONG_TO_ASK_CHANGE_IT_ANYWAY
   :board: e404
   :flow_kind: asks
   :carries: asking: the change, its impact
   :leaves: STEP_PARENT_OR_WRONG
   :enters: STEP_ASK_CHANGE_IT_ANYWAY

.. flow:: Ask to What to keep
   :id: FLOW_ASK_CHANGE_IT_ANYWAY_TO_WHAT_TO_KEEP
   :board: e407
   :flow_kind: asks
   :carries: plan around it
   :leaves: STEP_ASK_CHANGE_IT_ANYWAY
   :enters: STEP_WHAT_TO_KEEP

.. flow:: What to keep to Write the plan
   :id: FLOW_WHAT_TO_KEEP_TO_WRITE_THE_PLAN
   :board: e408
   :flow_kind: asks
   :carries: what to keep
   :leaves: STEP_WHAT_TO_KEEP
   :enters: STEP_WRITE_THE_PLAN

.. flow:: Ask to Why
   :id: FLOW_ASK_CHANGE_IT_ANYWAY_TO_WHY_THE_REQUIREMENT_MAY_CHANGE
   :board: e410
   :flow_kind: asks
   :carries: allow it
   :leaves: STEP_ASK_CHANGE_IT_ANYWAY
   :enters: STEP_WHY_THE_REQUIREMENT_MAY_CHANGE

.. flow:: Why to The work list
   :id: FLOW_WHY_THE_REQUIREMENT_MAY_CHANGE_TO_THE_WORK_LIST
   :board: e411
   :flow_kind: asks
   :carries: their reason
   :leaves: STEP_WHY_THE_REQUIREMENT_MAY_CHANGE
   :enters: STEP_THE_WORK_LIST

.. flow:: test or code? to Ask
   :id: FLOW_TEST_OR_CODE_TO_ASK_A_TEST_SAYS_THE_CHANGE_IS_WRONG
   :board: e415
   :flow_kind: asks
   :carries: asking: why
   :leaves: STEP_TEST_OR_CODE
   :enters: STEP_ASK_A_TEST_SAYS_THE_CHANGE_IS_WRONG

.. flow:: Ask to Why
   :id: FLOW_ASK_A_TEST_SAYS_THE_CHANGE_IS_WRONG_TO_WHY_THE_TEST_IS_WRONG
   :board: e417
   :flow_kind: asks
   :carries: the test is wrong
   :leaves: STEP_ASK_A_TEST_SAYS_THE_CHANGE_IS_WRONG
   :enters: STEP_WHY_THE_TEST_IS_WRONG

.. flow:: Why to Fix the test
   :id: FLOW_WHY_THE_TEST_IS_WRONG_TO_FIX_THE_TEST
   :board: e418
   :flow_kind: asks
   :carries: their words
   :leaves: STEP_WHY_THE_TEST_IS_WRONG
   :enters: STEP_FIX_THE_TEST

.. flow:: passed? to Ask
   :id: FLOW_PASSED_TO_ASK_NO_EDIT_PASSED
   :board: e419
   :flow_kind: asks
   :carries: asking: each try
   :leaves: STEP_PASSED
   :enters: STEP_ASK_NO_EDIT_PASSED

.. flow:: Ask to The hint
   :id: FLOW_ASK_NO_EDIT_PASSED_TO_THE_HINT_FOR_THE_EDIT
   :board: e420
   :flow_kind: asks
   :carries: a hint
   :leaves: STEP_ASK_NO_EDIT_PASSED
   :enters: STEP_THE_HINT_FOR_THE_EDIT

.. flow:: The hint to edit
   :id: FLOW_THE_HINT_FOR_THE_EDIT_TO_EDIT
   :board: e421
   :flow_kind: asks
   :carries: the hint
   :leaves: STEP_THE_HINT_FOR_THE_EDIT
   :enters: STEP_EDIT

.. flow:: older, and not asked for? to Ask
   :id: FLOW_OLDER_AND_NOT_ASKED_FOR_TO_ASK_THE_REVIEW_SAYS_THE_CHANGE_IS_WRONG
   :board: e423
   :flow_kind: asks
   :carries: asking: why
   :leaves: STEP_OLDER_AND_NOT_ASKED_FOR
   :enters: STEP_ASK_THE_REVIEW_SAYS_THE_CHANGE_IS_WRONG

.. flow:: Ask to Why
   :id: FLOW_ASK_THE_REVIEW_SAYS_THE_CHANGE_IS_WRONG_TO_WHY_THE_EXPERIMENT_IS_WRONG
   :board: e425
   :flow_kind: asks
   :carries: the experiment is wrong
   :leaves: STEP_ASK_THE_REVIEW_SAYS_THE_CHANGE_IS_WRONG
   :enters: STEP_WHY_THE_EXPERIMENT_IS_WRONG

.. flow:: Why to Fix the experiment
   :id: FLOW_WHY_THE_EXPERIMENT_IS_WRONG_TO_FIX_THE_EXPERIMENT
   :board: e426
   :flow_kind: asks
   :carries: their words
   :leaves: STEP_WHY_THE_EXPERIMENT_IS_WRONG
   :enters: STEP_FIX_THE_EXPERIMENT

.. flow:: Eight branches to Cost
   :id: FLOW_EIGHT_BRANCHES_TO_COST
   :board: e447
   :flow_kind: hands_on
   :carries: the diff
   :leaves: STEP_EIGHT_BRANCHES
   :enters: STEP_COST

.. flow:: Cost to All hypotheses
   :id: FLOW_COST_TO_ALL_HYPOTHESES
   :board: e448
   :flow_kind: hands_on
   :carries: its list
   :leaves: STEP_COST
   :enters: STEP_ALL_HYPOTHESES

.. flow:: Eight branches to Done quickly
   :id: FLOW_EIGHT_BRANCHES_TO_DONE_QUICKLY
   :board: e478
   :flow_kind: hands_on
   :carries: the diff
   :leaves: STEP_EIGHT_BRANCHES
   :enters: STEP_DONE_QUICKLY

.. flow:: Done quickly to All hypotheses
   :id: FLOW_DONE_QUICKLY_TO_ALL_HYPOTHESES
   :board: e479
   :flow_kind: hands_on
   :carries: its list
   :leaves: STEP_DONE_QUICKLY
   :enters: STEP_ALL_HYPOTHESES

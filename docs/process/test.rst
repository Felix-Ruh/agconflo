================
Rules of testing
================

How an agent tests a change, and how it shows that a test guards anything.

.. rule:: Three kinds of test, none in place of another
   :id: RULE_THREE_KINDS_OF_TEST
   :during: ACT_TEST, ACT_PLAN
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall give a change positive, defect-catching and error-path tests, none of them in place of another.

   A positive test asserts that valid input gives the right result. A
   defect-catching test asserts the defect is gone, and must fail against the
   code before the change. An error-path test asserts that invalid, hostile or
   degenerate input fails in the documented way, and passes against the final
   code.

.. rule:: A test failing against the old code is not the error-path half
   :id: RULE_DEFECT_CATCHING_IS_NOT_ERROR_PATH
   :during: ACT_TEST
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_THREE_KINDS_OF_TEST
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall count no test failing against the old code as the error-path test of a change.

   Calling it one is how the real kind goes missing.

.. rule:: An error-path test asserts which failure
   :id: RULE_ERROR_PATH_ASSERTS_WHICH_FAILURE
   :during: ACT_TEST
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_THREE_KINDS_OF_TEST
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall assert in an error-path test which failure occurred and how things behave after it.

   Not merely that something failed. The failure modes are those its
   component requirement lists (``RULE_FAILURE_MODES_LISTED``).

.. rule:: A property where an invariant can be stated
   :id: RULE_PROPERTY_BASED_WHERE_POSSIBLE
   :during: ACT_TEST
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall write a property-based test wherever an invariant can be stated in place of a table of cases.

.. rule:: Found seeds are committed
   :id: RULE_PROPTEST_SEEDS_COMMITTED
   :during: ACT_TEST, ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall commit the seeds proptest records in proptest-regressions for a bug it found and never ignore that folder.

   They are the found bugs. A seed recorded while a revert proof ran against
   deliberately broken code is not one, and is removed with the proof.

.. rule:: A test is proved to catch its defect
   :id: RULE_REVERT_PROOF
   :during: ACT_TEST, ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall prove a test catches its defect by reverting only the wired-in part of the change, seeing the test fail with the symptom, restoring it and seeing it pass.

   A green test can guard nothing, and that is the failure to fear most. A
   new helper or fixture stays: deleting it too gives a load error, which
   proves only that the file loads. For a schema rule, see
   ``RULE_PROVE_A_RULE_BY_ITS_SELECT``.

.. rule:: A proof that does not bite is checked before it is believed
   :id: RULE_PROOF_THAT_DOES_NOT_BITE
   :during: ACT_TEST
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_REVERT_PROOF
   :ears_pattern: unwanted
   :audience: all
   :authority: do
   :checked: review
   :statement: If a revert proof does not bite, then An agent shall check that the revert landed and removed the mechanism before concluding anything.

   Renaming a block's keyword can leave everything inside it in force and
   change nothing observable.

.. rule:: The split of a proof is reported
   :id: RULE_REPORT_THE_SPLIT
   :during: ACT_TEST, ACT_REPORT
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_REVERT_PROOF
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall report how many tests failed against the reverted code and what the others are there to control.

   Most tests around a narrowing change pass against the broken code on
   purpose: "4 of 15 fail; the other 11 are controls proving it did not
   over-block" is the sentence that matters.

.. rule:: Every proof is run again at the head
   :id: RULE_PROOFS_AGAIN_AT_THE_HEAD
   :during: ACT_TEST, ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_REVERT_PROOF
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall run every revert proof of a branch again at its head before calling the branch finished.

   A later commit can change a shared fixture and turn a defect-catching test
   into one passing for a new reason. It is a measurement, not a deduction,
   and it costs minutes.

.. rule:: Every test has its test case
   :id: RULE_TEST_CASE_FOR_EVERY_TEST
   :during: ACT_TEST, ACT_AUTHOR_NEED
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_RUNS_COMMITTED
   :concerns: TOOL_NEXTEST
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall write for every test it adds a test case whose id is TEST_ followed by the test's module and name, uppercased.

   Why the test exists and what it catches is that case's body, not a
   comment in the test. The importer matches a run to its case by name
   alone, so a test with no case, or a renamed one, breaks the check as a
   dead link rather than going unrecorded.

.. rule:: The test runs are imported after the tests change
   :id: RULE_IMPORT_THE_TEST_RUNS
   :during: ACT_TEST, ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_RUNS_COMMITTED, DEC_LATEST_RUN_ONLY
   :after: RULE_TEST_CASE_FOR_EVERY_TEST
   :concerns: TOOL_NEXTEST
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall rewrite docs/test-runs.json with sh scripts/import-test-runs.sh after its tests change, and read the diff.

   The commit hook and CI check that the committed runs match a run of the
   tests and never rewrite them.

==================
Rules of reviewing
==================

How an agent reviews its own diff before every commit, and a whole pull
request before handing it over. A green gate is the input to a review, never
its verdict.

.. rule:: The diff is reviewed before every commit, gates green
   :id: RULE_REVIEW_BEFORE_EVERY_COMMIT
   :during: ACT_REVIEW, ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall review its own diff before each commit, with the gates already green.

   Green is what makes the review necessary, not what makes it unnecessary.

.. rule:: The diff is read as a stranger's
   :id: RULE_READ_THE_DIFF_AS_A_STRANGERS
   :during: ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_REVIEW_BEFORE_EVERY_COMMIT
   :concerns: TOOL_GIT
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall read every file of its staged diff and of git status as if auditing a stranger's work.

   ``git diff --cached`` and ``git status --porcelain``, fixtures, expected
   output and tests included.

.. rule:: Hypotheses are written as defects before any is checked
   :id: RULE_HYPOTHESES_AS_DEFECTS
   :during: ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_READ_THE_DIFF_AS_A_STRANGERS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall write at least eight falsifiable hypotheses about its diff, each stated as a defect, and list them all before checking any.

   "The new rule might be wrong" is useless; "the new rule's composite
   keyword sits directly under validate.local, so it is refused and every
   other rule goes with it" is testable. They cover regressions - what
   existing behaviour the change could break - the new code's correctness,
   and anything worse than it could be.

.. rule:: Each hypothesis is checked by running
   :id: RULE_VERIFY_BY_RUNNING
   :during: ACT_REVIEW, ACT_TEST
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_HYPOTHESES_AS_DEFECTS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall check each hypothesis by running an experiment, using reasoning only to choose the experiment.

   For a regression, the parts the change could affect, with a new targeted
   test where none exists.

.. rule:: What is confirmed is fixed, and the fixes reviewed
   :id: RULE_REVIEW_THE_FIXES
   :during: ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_VERIFY_BY_RUNNING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall fix what its review confirmed and review the fixes the same way.

   A fix regresses. A fix to work already committed is a commit of its own.

.. rule:: The change's own defects are fixed before its merge
   :id: RULE_OWN_FINDINGS_FIXED_BEFORE_THE_MERGE
   :during: ACT_REVIEW, ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_REVIEW_THE_FIXES
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: never
   :checked: review
   :statement: An agent working in a chat shall merge no pull request while a defect of the change's own that a review confirmed is unfixed on its branch.

   The maintainer, on 2026-12-18: "and of course fix the errors you find
   before merging from now on." PR #148 was merged before its review by
   hypotheses of every kind, and the defect of its own that review then
   confirmed was filed for later (Felix-Ruh/agconflo-issues#55). A defect
   the code had before the change is filed, not fixed, unless the task asks
   for it.

.. rule:: A review looks for what tests and probes left behind
   :id: RULE_LOOK_FOR_LEFTOVERS
   :during: ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_HYPOTHESES_AS_DEFECTS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall look in its review for anything its tests, probes and runs left on the machine's Docker or in temporary folders once they ended, passed or failed.

   PR #149's tests left two volumes each time one of them passed, and a
   container and a volume each time one failed; its review looked only
   after the merge and found 55 such objects
   (Felix-Ruh/agconflo-issues#58). Listing what carries the
   ``agconflo.record`` label, and the ``/tmp/agconflo-*`` folders, once the
   tests have run finds them. A test killed at its limit leaves its own
   (Felix-Ruh/agconflo-issues#50).

.. rule:: The review's split is reported honestly
   :id: RULE_REPORT_THE_REVIEW
   :during: ACT_REVIEW, ACT_REPORT
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_REVIEW_THE_FIXES
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall report what its review checked, what it confirmed and fixed, and what it could not test, correcting any severity claim the evidence does not bear.

.. rule:: A review looks for claims nothing verifies
   :id: RULE_LOOK_FOR_UNVERIFIED_CLAIMS
   :during: ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_HYPOTHESES_AS_DEFECTS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall look in its review for a claim in a comment, a commit message or a need's body that no rule, fixture, gate or run verifies.

   The richest seam by far. The review of #91 found one in its own first
   commit: CLAUDE.md said to have grown with nothing measured, until it was.

.. rule:: A review looks for gates that cannot fail
   :id: RULE_LOOK_FOR_GATES_THAT_CANNOT_FAIL
   :during: ACT_REVIEW, ACT_CHANGE_METAMODEL
   :derived_from: STKH_SELF_HOSTING
   :supported_by: EVD_SILENT_RULE_DROP, EVD_CYPHER_EMPTY_UNLESS_STRICT, EVD_CHECK_PATH_ONLY_FILTERS
   :refines: RULE_HYPOTHESES_AS_DEFECTS
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall look in its review for a gate that cannot fail.

   A rule of the wrong shape, a Cypher query without ``--strict``, a check
   given a path: each is green and empty for its own reason, and they look
   identical from outside.

.. rule:: A review looks for what the change stopped doing
   :id: RULE_LOOK_FOR_WHAT_STOPPED
   :during: ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :supported_by: EVD_REPORT_HID_A_REQUIREMENT_BEHIND_A_RULE
   :refines: RULE_HYPOTHESES_AS_DEFECTS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall look in its review for a behaviour that something else relied on and the change quietly stopped.

   No test of the change can show it, since its tests assert the new
   behaviour.

.. rule:: A review looks for a requirement changed sideways
   :id: RULE_LOOK_FOR_SIDEWAYS_CHANGES
   :during: ACT_REVIEW, ACT_AUTHOR_NEED
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_REQUIREMENT_ANSWERS_TO_ITS_PARENTS
   :refines: RULE_HYPOTHESES_AS_DEFECTS
   :concerns: TOOL_GIT
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall check that the change record of every existing statement its branch changes argues from the requirement's own parents.

   ``git diff origin/main -- docs | grep '^-   :statement:'`` lists them. The
   gate sees that a record exists; only the review sees whether its argument
   is the new work in disguise.

.. rule:: A review follows the blast radius, not the diff
   :id: RULE_LOOK_AT_THE_BLAST_RADIUS
   :during: ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_HYPOTHESES_AS_DEFECTS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall look in its review at what loads, imports, calls or checks the changed thing beyond its diff.

   Editing ``schemas.json`` reaches every expected output below the rule
   touched; a new link reaches every query and report that follows links of
   that name.

.. rule:: A review looks for mechanical slips
   :id: RULE_LOOK_FOR_MECHANICAL_SLIPS
   :during: ACT_REVIEW, ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :supported_by: EVD_STRAY_CONFIG_KEY_DROPPED
   :refines: RULE_HYPOTHESES_AS_DEFECTS
   :concerns: TOOL_GIT
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall look in its review for line endings other than LF, a TOML key landing in the wrong table and a document left out of the toctree.

   ``git ls-files --eol`` shows the endings; ``.gitattributes`` pins LF. A
   document no toctree reaches fails the check.

.. rule:: A pull request is reviewed whole before it is handed over
   :id: RULE_REVIEW_THE_WHOLE_PULL_REQUEST
   :during: ACT_REVIEW, ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :supported_by: EVD_REVIEWED_COMMITS_MISSED_THE_WHOLE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall review a pull request as a whole before opening it for merging or reporting it ready.

   A commit's review sees one commit; the defects this is for are the ones no
   single commit shows.

.. rule:: The whole is held against the plan
   :id: RULE_WHOLE_AGAINST_THE_PLAN
   :during: ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_REVIEW_THE_WHOLE_PULL_REQUEST
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall find each decision, change, test and follow-up its approved plan promised in the diff or in the pull request's account of why it was dropped.

.. rule:: The whole is held against what it replaced
   :id: RULE_WHOLE_AGAINST_WHAT_IT_REPLACED
   :during: ACT_REVIEW, ACT_QUERY_GRAPH
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_WHOLE_AGAINST_THE_PLAN
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall ask the graph for every need not itself superseded that still names what its pull request superseded, removed or renamed, and search the files for prose describing it.

   A superseded need keeps its history; one still in force says what is true
   now.

.. rule:: The whole is held where a person meets it
   :id: RULE_WHOLE_WHERE_A_PERSON_SEES_IT
   :during: ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_WHOLE_AGAINST_WHAT_IT_REPLACED
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall check each behaviour its pull request claims where a person meets it, through the command line where that is where a person would.

.. rule:: The whole is checked at the head
   :id: RULE_WHOLE_AT_THE_HEAD
   :during: ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_WHOLE_WHERE_A_PERSON_SEES_IT
   :concerns: TOOL_GIT
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall read git diff origin/main...HEAD whole, with the gates green and the proofs run again at the branch's head.

.. rule:: What the whole review finds goes back as commits
   :id: RULE_WHOLE_FINDINGS_GO_BACK
   :during: ACT_REVIEW, ACT_REPORT
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_WHOLE_AT_THE_HEAD
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall take what its whole review finds back to planning or implementing as commits reviewed as any are, and say in the pull request what was checked and found.

   "Nothing found" is said only with what was looked at.

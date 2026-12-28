=======================
Rules of writing a need
=======================

What a requirement commits an agent to when it is written, when an existing
one may change, and the procedure a change follows.

.. rule:: A requirement answers to its parents alone
   :id: RULE_ANSWERS_TO_ITS_PARENTS_ALONE
   :during: ACT_AUTHOR_NEED
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_REQUIREMENT_ANSWERS_TO_ITS_PARENTS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall write a requirement to answer to the needs its derived_from names and to nothing else.

   It may have several parents; it then answers to each and is necessary for
   them. A stakeholder requirement answers to its stakeholder.

.. rule:: A requirement states what its parents need and no more
   :id: RULE_STATES_WHAT_ITS_PARENTS_NEED
   :during: ACT_AUTHOR_NEED, ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_ANSWERS_TO_ITS_PARENTS_ALONE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall write a requirement to state what its parents need of its level and no more.

   Its body answers two questions. Could it be false while its parents hold?
   That is why it exists at all. Could its parents hold while it is false? If
   so it claims more than they need, and the surplus is where a later,
   unrelated feature will collide with it.

.. rule:: A requirement names a property, not a mechanism
   :id: RULE_PROPERTY_NOT_MECHANISM
   :during: ACT_AUTHOR_NEED, ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :supported_by: EVD_AMENDMENTS_CAME_SIDEWAYS
   :refines: RULE_STATES_WHAT_ITS_PARENTS_NEED
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall state in a requirement a property and not the mechanism that delivers it today.

   The mechanism is a decision, which later evidence may supersede; a
   requirement's statement is not meant to move. Words that close the world -
   only, each, every, exactly, no other, a list of the mechanisms that happen
   to exist - are allowed where the parent closes it too, and nowhere else.
   Five of the first six statements ever changed here were changed for
   another goal's feature, each because it named the mechanisms of its day as
   the only ones.

.. rule:: A statement reads the same with no other goal
   :id: RULE_READS_THE_SAME_ALONE
   :during: ACT_AUTHOR_NEED, ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_STATES_WHAT_ITS_PARENTS_NEED
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall ask of every requirement statement before committing it whether it would read the same if no other stakeholder requirement existed.

.. rule:: A requirement is never changed for other work
   :id: RULE_NEVER_CHANGED_FOR_OTHER_WORK
   :during: ACT_AUTHOR_NEED
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_REQUIREMENT_ANSWERS_TO_ITS_PARENTS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall change an existing requirement only because its parent changed or because it is wrong against its own parents.

   Changing its statement, EARS pattern, verification method, stakeholder or
   the links that place it, or removing it, is a change request; rewording
   its body is not. The needs of other work are never a justification.

.. rule:: A collision is settled on the requirement's own terms
   :id: RULE_COLLISION_ON_ITS_OWN_TERMS
   :during: ACT_AUTHOR_NEED, ACT_PLAN
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_NEVER_CHANGED_FOR_OTHER_WORK
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When new work collides with an existing requirement, An agent shall correct the requirement on its parents' terms if it is wrong for them and design the new work around it if it is right.

   The corrected statement is the one its author would have written had the
   new work never been proposed; if the new work shows through in the
   wording, the correction is wrong.

.. rule:: Two goals in conflict are the maintainer's to resolve
   :id: RULE_ASK_WHEN_GOALS_CONFLICT
   :during: ACT_AUTHOR_NEED, ACT_PLAN
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_COLLISION_ON_ITS_OWN_TERMS
   :ears_pattern: unwanted
   :audience: all
   :authority: ask
   :checked: review
   :statement: If an existing requirement right for its own parents cannot hold beside new work, then An agent shall stop and ask the maintainer.

   Two stakeholder requirements conflict. The resolution is recorded at the
   stakeholder level first and flows down through the parent it affects,
   never sideways into another requirement's descendants.

.. rule:: A goal changes only at its stakeholder's word
   :id: RULE_GOAL_CHANGES_AT_ITS_STAKEHOLDERS_WORD
   :during: ACT_AUTHOR_NEED
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: ask
   :checked: review
   :statement: An agent shall change a stakeholder requirement only at its stakeholder's word.

.. rule:: A decision moves by supersession on new evidence
   :id: RULE_DECISION_SUPERSEDED_ON_EVIDENCE
   :during: ACT_AUTHOR_NEED
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall replace a decision with a new one that names it in supersedes and rests on new evidence.

   Decisions differ from requirements on purpose: a decision is where design
   is allowed to move. The old one keeps its history with ``dec_status:
   superseded``, and a superseded decision no successor names fails the check.

.. rule:: No goal is invented to parent a requirement
   :id: RULE_NO_INVENTED_GOAL
   :during: ACT_AUTHOR_NEED
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: unwanted
   :audience: all
   :authority: ask
   :checked: review
   :statement: If a requirement cannot be written without a new stakeholder requirement, then An agent shall stop and ask the maintainer.

.. rule:: A need a workflow showed is a goal already
   :id: RULE_WORKFLOW_NEED_IS_A_GOAL
   :during: ACT_AUTHOR_NEED, ACT_WORKFLOW
   :derived_from: STKH_ENGINE_FROM_WORKFLOW_NEEDS
   :excepts: RULE_NO_INVENTED_GOAL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall write a need a development workflow was shown to have as a stakeholder requirement without asking, naming no workflow.

   The maintainer's word was given for all of them at once
   (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``), so writing one is not the
   stop-and-ask that inventing a goal otherwise is. It is written like any
   other - a property and not a mechanism - and built through the V; an
   existing requirement still changes only by the change procedure.

.. rule:: A decision resting on no workflow's need gives way to one
   :id: RULE_NO_NEED_DECISION_GIVES_WAY
   :during: ACT_AUTHOR_NEED, ACT_WORKFLOW
   :derived_from: STKH_ENGINE_FROM_WORKFLOW_NEEDS
   :refines: RULE_DECISION_SUPERSEDED_ON_EVIDENCE
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When a workflow is shown to need what a decision says no workflow needs, An agent shall supersede that decision with a new one.

   ``DEC_LIST_HANDLED_IN_ONE_NODE`` was one such: a step run once for each item
   of a list was shown to be needed (Felix-Ruh/agconflo-issues#2), and the
   decision gave way to ``DEC_EACH_PART_ON_A_PASS`` when that was built.

.. rule:: No feature requirement about the requirements' metadata
   :id: RULE_NO_METADATA_FEATURE_REQUIREMENT
   :during: ACT_AUTHOR_NEED
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall write no feature requirement about the metadata of the requirements project.

   It has no honest parent, and pointing it at an existing stakeholder
   requirement makes a link true enough to pass and not true. Nothing in the
   toolchain can catch that.

.. rule:: A wording rule refusing a correct statement is asked about
   :id: RULE_ASK_WHEN_A_CORRECT_STATEMENT_IS_REFUSED
   :during: ACT_AUTHOR_NEED, ACT_CHANGE_METAMODEL
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: unwanted
   :audience: all
   :authority: ask
   :checked: review
   :statement: If a wording rule refuses a statement believed correct, then An agent shall stop and ask before changing either.

   Changing a rule is a decision, not a workaround. A rewording that keeps
   the meaning is no refusal of a correct statement: "a faster version",
   refused for its comparative, became "a version made for speed".

.. rule:: A fact is written once and linked
   :id: RULE_ONE_COPY_LINKED
   :during: ACT_AUTHOR_NEED, ACT_RECORD
   :derived_from: STKH_NOTHING_DOCUMENTED_OUTSIDE_THE_GRAPH
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall write each fact once and name it from elsewhere rather than restate it.

   One copy is the only copy that stays true. A count restated in prose goes
   stale the first time the count changes, and nothing checks prose.

.. rule:: A component requirement lists its failure modes
   :id: RULE_FAILURE_MODES_LISTED
   :during: ACT_AUTHOR_NEED, ACT_TEST
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall enumerate a component requirement's failure modes when it writes the requirement.

   A failure mode nobody asserts on is one nobody designed, and the error-path
   tests are written from this list.

.. rule:: A change is named in the plan
   :id: RULE_CHANGE_NAMED_IN_THE_PLAN
   :during: ACT_PLAN, ACT_AUTHOR_NEED
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_REQUIREMENT_CHANGES_RECORDED
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall name in the plan each requirement to be changed, what raised the change and which of the two justifications applies.

   The first step of the change procedure, carried out in one pull request in
   the order of the ``after`` links below.

.. rule:: The impact of a change is analysed
   :id: RULE_CHANGE_IMPACT_ANALYSED
   :during: ACT_AUTHOR_NEED
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_REQUIREMENT_CHANGES_RECORDED
   :after: RULE_CHANGE_NAMED_IN_THE_PLAN
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall run sh scripts/impact.sh on a requirement to be changed and give each row it prints a verdict.

   Up, the chain it answers to; down, everything depending on it by a link;
   sideways, what shares a component or an architecture with it; text, every
   line naming it in prose. Each row is unaffected, and why, or changing, and
   how.

.. rule:: A change is analysed against the parents alone
   :id: RULE_CHANGE_AGAINST_ITS_PARENTS
   :during: ACT_AUTHOR_NEED
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_REQUIREMENT_ANSWERS_TO_ITS_PARENTS
   :after: RULE_CHANGE_IMPACT_ANALYSED
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall analyse a requirement change against the requirement's parents alone, with what triggered it as context and never as the argument.

   In the form of an analysis of a change of behaviour: the parent's
   statement, what the requirement claims beyond or short of it, the options,
   one recommendation, the pitfalls.

.. rule:: A change is recorded with its analysis
   :id: RULE_CHANGE_RECORDED
   :during: ACT_AUTHOR_NEED, ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_REQUIREMENT_CHANGES_RECORDED
   :supported_by: EVD_CHANGE_CHECK_FIRES
   :after: RULE_CHANGE_AGAINST_ITS_PARENTS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall record a requirement change as a decision in docs/decisions/changes.rst supported by evidence of the impact analysis as it was run.

   The decision names the requirement, gives the old and the new statement
   and carries the analysis and every verdict; the evidence holds the date,
   the command and the counts per direction; the changed requirement's body
   names the record. ``scripts/change-records.sh`` refuses a commit changing
   an existing requirement with no record naming it, and one changing its
   statement with none whose own statement names it
   (``DEC_RESTATED_REQUIREMENT_NAMED_BY_A_STATEMENT``). It cannot tell a good
   analysis from a bad one - that is the review's.

.. rule:: A change is carried through in the same pull request
   :id: RULE_CHANGE_CARRIED_THROUGH
   :during: ACT_AUTHOR_NEED, ACT_TEST
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_CHANGE_RECORDED
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall change in the same pull request everything the verdicts said changes and run again the test cases of every row.

   The requirements below it, their test cases and the code, and the revert
   proofs of the tests whose meaning moved.

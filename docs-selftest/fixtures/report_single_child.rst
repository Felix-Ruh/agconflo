============================
Fixture: report_single_child
============================

.. The fixture for the single-child review report in scripts/reports/. Every
   need here is valid by every schema rule, so the golden records nothing.

   The report's own check uses the same convention as a gate's: every need
   whose id contains _BAD_ must appear in it, and no other need may. The
   difference is only what happens on docs/, where a report prints its rows for
   a person instead of failing on them.

   One offender copies its parent's statement outright, so its same_response
   must be true; the other refines its parent into something new, so it must be
   false. The runner checks which needs appear, not that column, so the column
   was checked by hand against this file.

.. stkh_req:: A parent with one child
   :id: STKH_ONE
   :stakeholder: user
   :statement: Agconflo shall give a node exactly the contexts wired to it.

   Has exactly one child, below.

.. feat_req:: The only child, copied from its parent
   :id: FEAT_BAD_COPIED_CHILD
   :derived_from: STKH_ONE
   :ears_pattern: ubiquitous
   :verification_method: test
   :statement: Agconflo shall give a node exactly the contexts wired to it.

   The parent's statement, word for word. Must appear, with same_response true.

.. stkh_req:: A parent with two children
   :id: STKH_TWO
   :stakeholder: user
   :statement: Agconflo shall record which context each byte of a node's input came from.

   Has two children, so neither of them may appear.

.. feat_req:: The first of two children
   :id: FEAT_OK_SIBLING_A
   :derived_from: STKH_TWO
   :ears_pattern: ubiquitous
   :verification_method: test
   :statement: Agconflo shall give every context an identifier unique within its run.

   Has a sibling. Must not appear.

.. feat_req:: The second of two children
   :id: FEAT_OK_SIBLING_B
   :derived_from: STKH_TWO
   :ears_pattern: ubiquitous
   :verification_method: test
   :statement: Agconflo shall report every context a composed context was derived from.

   Has a sibling. Must not appear.

.. stkh_req:: A parent with no children
   :id: STKH_NONE
   :stakeholder: user
   :statement: Agconflo shall not alter a context after it has been created.

   Has no children. Nothing about it may appear.

.. comp:: Context store
   :id: COMP_ONE
   :crate: agconflo-core

   Owns the requirement below.

.. comp_req:: The only child one level further down
   :id: CREQ_BAD_ONLY_CHILD
   :derived_from: FEAT_OK_SIBLING_A
   :allocated_to: COMP_ONE
   :ears_pattern: ubiquitous
   :statement: Context store shall issue every identifier from one counter per run.

   The only child of a requirement that is itself one of two siblings, so the
   report works at every level rather than only at the top. It refines its
   parent into something new. Must appear, with same_response false.

.. stkh_req:: A goal with one requirement and a rule of work below it
   :id: STKH_WITH_RULE
   :stakeholder: maintainer
   :statement: Agconflo shall keep the rules of its own work in its requirements graph.

   A rule of work derives from a goal too, and is not a requirement: the
   requirement below is still this goal's only child, and the rule is no
   sibling that could hide it.

.. feat_req:: The only requirement below a goal that also has a rule
   :id: FEAT_BAD_BESIDE_A_RULE
   :derived_from: STKH_WITH_RULE
   :ears_pattern: ubiquitous
   :verification_method: test
   :statement: Agconflo shall return the rules of one activity of work to a query for them.

   Must appear, though its parent has two derived needs.

.. activity:: An activity for the rules below
   :id: ACT_ONE

.. rule:: A rule beside the requirement
   :id: RULE_OK_BESIDE
   :during: ACT_ONE
   :derived_from: STKH_WITH_RULE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall ask for the rules of the activity it is in.

   Not a requirement, so not reported, and not counted as a sibling.

.. stkh_req:: A goal whose only derived need is a rule
   :id: STKH_ONLY_RULE
   :stakeholder: maintainer
   :statement: Agconflo shall keep the order of its own work in its requirements graph.

   Its one derived need is a rule, which restates no requirement level, so
   nothing about it may appear.

.. rule:: The only rule below a goal
   :id: RULE_OK_ONLY_RULE
   :during: ACT_ONE
   :derived_from: STKH_ONLY_RULE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall plan a change before implementing it.

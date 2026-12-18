=============================
Fixture: rule_knowledge_links
=============================

.. The links of the knowledge types, each pointed at a need of the wrong type
   or left out where it is required. Every need carries every field it must,
   so the only defect of each is the link its title names.

   Two links are required of a rule and so are broken both ways, absent and
   mixed: during an activity, and derived from a stakeholder requirement. A
   mixed array - one right target and one wrong - is the case contains alone
   would miss. The optional links are typed only, so each is broken once, by
   a wrong target.

   concerns is broken from each of the three types that may carry it, since
   the rule selects on all three.

.. stkh_req:: A goal, used as a parent and as a wrong target
   :id: STKH_KL
   :stakeholder: maintainer
   :statement: Agconflo shall keep the rules of its own work in its requirements graph.

.. activity:: An activity, used as a target and as a wrong one
   :id: ACT_KL

.. tool:: A tool, used as a wrong target
   :id: TOOL_KL

.. evd:: A measurement, used as a wrong target
   :id: EVD_KL
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: A link to a need of the wrong type was reported by the rule typing it.

.. dec:: A decision, used as a wrong target
   :id: DEC_KL
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_1
   :statement: Agconflo's requirements metamodel shall type every link of a rule.

.. rule:: A rule every link of which is right, used as a target
   :id: RULE_KL_BASE
   :during: ACT_KL
   :derived_from: STKH_KL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall link a rule to needs of the types its links name.

.. rule:: A rule applying during no activity
   :id: RULE_KL_NO_ACTIVITY
   :derived_from: STKH_KL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall link a rule to needs of the types its links name.

.. rule:: A rule applying during an activity and a tool
   :id: RULE_KL_MIXED_ACTIVITY
   :during: ACT_KL, TOOL_KL
   :derived_from: STKH_KL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall link a rule to needs of the types its links name.

.. rule:: A rule serving no goal
   :id: RULE_KL_NO_GOAL
   :during: ACT_KL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall link a rule to needs of the types its links name.

.. rule:: A rule derived from a goal and from an activity
   :id: RULE_KL_MIXED_GOAL
   :during: ACT_KL
   :derived_from: STKH_KL, ACT_KL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall link a rule to needs of the types its links name.

.. rule:: A rule supported by a decision
   :id: RULE_KL_WRONG_EVIDENCE
   :during: ACT_KL
   :derived_from: STKH_KL
   :supported_by: DEC_KL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall link a rule to needs of the types its links name.

.. rule:: A rule following a measurement
   :id: RULE_KL_WRONG_FOLLOWS
   :during: ACT_KL
   :derived_from: STKH_KL
   :follows: EVD_KL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall link a rule to needs of the types its links name.

.. rule:: A rule refining a goal
   :id: RULE_KL_WRONG_REFINES
   :during: ACT_KL
   :derived_from: STKH_KL
   :refines: STKH_KL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall link a rule to needs of the types its links name.

.. rule:: A rule excepting a decision
   :id: RULE_KL_WRONG_EXCEPTS
   :during: ACT_KL
   :derived_from: STKH_KL
   :excepts: DEC_KL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall link a rule to needs of the types its links name.

.. rule:: A rule coming after an activity
   :id: RULE_KL_WRONG_AFTER
   :during: ACT_KL
   :derived_from: STKH_KL
   :after: ACT_KL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall link a rule to needs of the types its links name.

.. activity:: An activity coming after a rule
   :id: ACT_KL_WRONG_AFTER
   :after: RULE_KL_BASE

.. rule:: A rule concerning a measurement
   :id: RULE_KL_WRONG_CONCERNS
   :during: ACT_KL
   :derived_from: STKH_KL
   :concerns: EVD_KL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall link a rule to needs of the types its links name.

.. dec:: A decision concerning a goal
   :id: DEC_KL_WRONG_CONCERNS
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_1
   :concerns: STKH_KL
   :statement: Agconflo's requirements metamodel shall type every link of a rule.

.. evd:: A measurement concerning a rule
   :id: EVD_KL_WRONG_CONCERNS
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :concerns: RULE_KL_BASE
   :observation: A link to a need of the wrong type was reported by the rule typing it.

.. pull_request:: The pull request the decisions above were made in
   :id: PR_1

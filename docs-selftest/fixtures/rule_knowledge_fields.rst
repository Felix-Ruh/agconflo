==============================
Fixture: rule_knowledge_fields
==============================

.. The fields of the knowledge types: id prefixes for a rule, an activity and
   a tool, the five fields a rule must carry, and the three enums a rule's
   fields are held to. Every need is otherwise conformant - its links resolve
   to needs of the right type - so the only defects are the ones named in its
   title.

   The enums sit on one rule, each value plausible enough to be typed by
   mistake: "everyone" for all, "may" for do, "ci" for gate.

.. stkh_req:: A parent for every rule below
   :id: STKH_KF
   :stakeholder: maintainer
   :statement: Agconflo shall keep the rules of its own work in its requirements graph.

.. activity:: An activity every rule below applies during
   :id: ACT_KF

.. rule:: A rule with none of its five fields
   :id: RULE_KF_NO_FIELDS
   :during: ACT_KF
   :derived_from: STKH_KF

.. rule:: A rule whose id has the wrong prefix
   :id: RUL_KF_PREFIX
   :during: ACT_KF
   :derived_from: STKH_KF
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall name a rule with the prefix of its type.

.. activity:: An activity whose id has the wrong prefix
   :id: ACTIVITY_KF

.. tool:: A tool whose id has the wrong prefix
   :id: TL_KF

.. rule:: A rule with a value outside each of its enums
   :id: RULE_KF_ENUMS
   :during: ACT_KF
   :derived_from: STKH_KF
   :ears_pattern: ubiquitous
   :audience: everyone
   :authority: may
   :checked: ci
   :statement: An agent shall keep each field of a rule to its declared values.

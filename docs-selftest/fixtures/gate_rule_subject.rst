==========================
Fixture: gate_rule_subject
==========================

.. The fixture for the rule-subject Cypher gate in scripts/gates/. Every need
   here is valid by every schema rule, so this file's golden records no
   diagnostics: the grammar rules accept any capitalised subject, and only the
   gate sees whose obligation a rule states.

   Every need whose id contains _BAD_ must be reported, and no other. The
   controls give each EARS pattern a rule whose subject is an agent, one of
   them saying which agent. The offenders put the product, the maintainer or a
   longer word in the subject's place, and two put an agent elsewhere in the
   sentence - in the trigger, in the response - where it is not the subject.

.. stkh_req:: The goal every rule below serves
   :id: STKH_GS
   :stakeholder: maintainer
   :statement: Agconflo shall keep the rules of its own work in its requirements graph.

.. activity:: The activity every rule below applies during
   :id: ACT_GS

.. rule:: Ubiquitous, an agent
   :id: RULE_GS_UBIQUITOUS
   :during: ACT_GS
   :derived_from: STKH_GS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall pass strict to every query of the requirements graph.

.. rule:: Ubiquitous, an agent saying which
   :id: RULE_GS_QUALIFIED
   :during: ACT_GS
   :derived_from: STKH_GS
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: gate
   :statement: An agent working in a chat shall push its own branch.

.. rule:: Event-driven, an agent
   :id: RULE_GS_EVENT
   :during: ACT_GS
   :derived_from: STKH_GS
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: gate
   :statement: When a query returns no rows, An agent shall run a control query that returns rows.

.. rule:: State-driven, an agent
   :id: RULE_GS_STATE
   :during: ACT_GS
   :derived_from: STKH_GS
   :ears_pattern: state
   :audience: all
   :authority: do
   :checked: gate
   :statement: While a gate is failing, An agent shall leave the commit unmade.

.. rule:: Optional, an agent
   :id: RULE_GS_OPTIONAL
   :during: ACT_GS
   :derived_from: STKH_GS
   :ears_pattern: optional
   :audience: all
   :authority: do
   :checked: gate
   :statement: Where the tool is installed, An agent shall run its check before committing.

.. rule:: Unwanted, an agent
   :id: RULE_GS_UNWANTED
   :during: ACT_GS
   :derived_from: STKH_GS
   :ears_pattern: unwanted
   :audience: all
   :authority: do
   :checked: gate
   :statement: If the tool cannot run, then An agent shall search the files and say that it did.

.. rule:: Complex, an agent
   :id: RULE_GS_COMPLEX
   :during: ACT_GS
   :derived_from: STKH_GS
   :ears_pattern: complex
   :audience: all
   :authority: do
   :checked: gate
   :statement: While a pull request is open, when a gate fails on it, An agent shall fix the cause before pushing again.

.. rule:: The product as the subject
   :id: RULE_GS_BAD_PRODUCT
   :during: ACT_GS
   :derived_from: STKH_GS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: Agconflo shall refuse a query that names a label the graph lacks.

.. rule:: An agent in the trigger, the product as the subject
   :id: RULE_GS_BAD_TRIGGER
   :during: ACT_GS
   :derived_from: STKH_GS
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: gate
   :statement: When an agent commits, Agconflo shall run the gates.

.. rule:: An agent in the response, the product as the subject
   :id: RULE_GS_BAD_RESPONSE
   :during: ACT_GS
   :derived_from: STKH_GS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: Agconflo shall tell An agent which gate failed.

.. rule:: A longer word beginning like an agent
   :id: RULE_GS_BAD_WORD
   :during: ACT_GS
   :derived_from: STKH_GS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agentic tool shall pass strict to every query of the graph.

.. rule:: The maintainer as the subject of an unwanted rule
   :id: RULE_GS_BAD_UNWANTED
   :during: ACT_GS
   :derived_from: STKH_GS
   :ears_pattern: unwanted
   :audience: all
   :authority: ask
   :checked: gate
   :statement: If a gate is bypassed, then The maintainer shall be told.

=====================
Fixture: ok_knowledge
=====================

.. The control for the two knowledge fixtures beside it and rule_wrong_turn:
   every link and field of a rule, an activity, a tool and a wrong turn used
   as intended, so this file's golden records no diagnostics. A rule that
   fires here is too wide.

   Each EARS pattern appears once with an agent as its subject, since the
   grammar rules select on the pattern and so apply to rules unchanged.
   concerns is used from each of the three types that may carry it, towards
   both a tool and a component.

.. stkh_req:: A goal the rules below serve
   :id: STKH_KO
   :stakeholder: maintainer
   :statement: Agconflo shall keep the rules of its own work in its requirements graph.

.. comp:: A component a rule can concern
   :id: COMP_KO
   :crate: agconflo-core

.. tool:: A tool the knowledge below concerns
   :id: TOOL_KO
   :pinned_in: scripts/get-ubc.sh

.. activity:: Gathering
   :id: ACT_KO_GATHER

.. activity:: Committing, after gathering
   :id: ACT_KO_COMMIT
   :after: ACT_KO_GATHER

.. evd:: A trap of the tool
   :id: EVD_KO
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :concerns: TOOL_KO
   :observation: A query naming a label the graph lacks returned no rows and exit 0.

.. wrong_turn:: A change that asked the graph for a label it lacks
   :id: WRONG_KO
   :issues: Felix-Ruh/agconflo-issues#1
   :observed_on: 2026-12-12
   :observation: The change took an empty answer for a graph without such needs.

.. dec:: A decision about the tool and a component
   :id: DEC_KO
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_1
   :supported_by: EVD_KO, WRONG_KO
   :concerns: TOOL_KO, COMP_KO
   :statement: Agconflo's development shall ask its graph through the tool with strict checking.

.. rule:: Ubiquitous, with every link a rule may carry
   :id: RULE_KO_UBIQUITOUS
   :during: ACT_KO_GATHER, ACT_KO_COMMIT
   :derived_from: STKH_KO
   :supported_by: EVD_KO, WRONG_KO
   :follows: DEC_KO
   :concerns: TOOL_KO, COMP_KO
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall pass strict to every query of the requirements graph.

.. rule:: Event-driven, refining and coming after the first
   :id: RULE_KO_EVENT
   :during: ACT_KO_GATHER
   :derived_from: STKH_KO
   :refines: RULE_KO_UBIQUITOUS
   :after: RULE_KO_UBIQUITOUS
   :ears_pattern: event
   :audience: chat
   :authority: ask
   :checked: report
   :statement: When a query returns no rows, An agent shall run a control query that returns rows.

.. rule:: Unwanted, excepting the first for a workflow step
   :id: RULE_KO_UNWANTED
   :during: ACT_KO_COMMIT
   :derived_from: STKH_KO
   :excepts: RULE_KO_UBIQUITOUS
   :ears_pattern: unwanted
   :audience: workflow
   :authority: never
   :checked: gate
   :statement: If the tool cannot run, then An agent shall search the files and say that it did.

.. rule:: State-driven
   :id: RULE_KO_STATE
   :during: ACT_KO_COMMIT
   :derived_from: STKH_KO
   :ears_pattern: state
   :audience: all
   :authority: do
   :checked: review
   :statement: While a gate is failing, An agent shall leave the commit unmade.

.. rule:: Optional
   :id: RULE_KO_OPTIONAL
   :during: ACT_KO_COMMIT
   :derived_from: STKH_KO
   :ears_pattern: optional
   :audience: all
   :authority: do
   :checked: review
   :statement: Where the tool is installed, An agent shall run its check before committing.

.. rule:: Complex
   :id: RULE_KO_COMPLEX
   :during: ACT_KO_COMMIT
   :derived_from: STKH_KO
   :ears_pattern: complex
   :audience: all
   :authority: do
   :checked: review
   :statement: While a pull request is open, when a gate fails on it, An agent shall fix the cause before pushing again.

.. pull_request:: The pull request the decisions above were made in
   :id: PR_1

===============================
Fixture: ok_workflow_knowledge
===============================

.. The control for rule_workflow_knowledge: a workflow and the one it took the
   place of, its flaws seen in two runs, one flaw part of another, one gone, a
   stopgap with the issue removing it, and a round's decision picking a flaw,
   every link and field as intended, so this file's golden records no diagnostics.

.. tool:: A tool a flaw may also concern
   :id: TOOL_WO

.. workflow:: The workflow
   :id: WORKFLOW_WO
   :path: workflows/wo
   :replaces: WORKFLOW_WO_OLD

.. workflow:: The workflow it took the place of
   :id: WORKFLOW_WO_OLD
   :path: workflows/old

.. evd:: The first run
   :id: EVD_WO_FIRST
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :concerns: WORKFLOW_WO
   :observation: The first run of the workflow ended with exit 0 and showed two of its flaws.

.. evd:: The second run
   :id: EVD_WO_SECOND
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :concerns: WORKFLOW_WO
   :observation: The second run of the workflow showed one of its flaws again.

.. flaw:: Seen twice, about a tool too
   :id: FLAW_WO_TWICE
   :flaw_status: open
   :seen_in: EVD_WO_FIRST, EVD_WO_SECOND
   :concerns: WORKFLOW_WO, TOOL_WO

.. flaw:: Part of the first, and fixed
   :id: FLAW_WO_PART
   :flaw_status: fixed
   :seen_in: EVD_WO_FIRST
   :concerns: WORKFLOW_WO
   :refines: FLAW_WO_TWICE

.. flaw:: Gone with the workflow it was seen in
   :id: FLAW_WO_GONE
   :flaw_status: gone
   :seen_in: EVD_WO_FIRST
   :concerns: WORKFLOW_WO_OLD

.. stopgap:: What the workflow does until the engine can
   :id: STOPGAP_WO
   :removed_by: Felix-Ruh/agconflo-issues#2
   :concerns: WORKFLOW_WO

.. dec:: The second round picks the flaw seen twice
   :id: DEC_WO_PICK
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_1
   :supported_by: EVD_WO_SECOND
   :picks: FLAW_WO_TWICE
   :statement: Agconflo's development shall fix the flaw seen in both runs in this round.

.. pull_request:: The pull request the decisions above were made in
   :id: PR_1

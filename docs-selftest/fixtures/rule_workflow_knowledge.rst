=================================
Fixture: rule_workflow_knowledge
=================================

.. The checks of a workflow, its flaws and its stopgaps, each broken once,
   and the flaw's status enum and the stopgap's issue pattern. Every need is
   otherwise conformant, so the only defect of each is the one its title
   names.

.. tool:: A tool, used as a target that is no workflow
   :id: TOOL_WK

.. workflow:: A workflow, used as the target of the needs below
   :id: WORKFLOW_WK
   :path: workflows/wk

.. evd:: A run, used as a sighting
   :id: EVD_WK
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: A run of the workflow showed a defect of the workflow, worded for any issue.

.. dec:: A decision, used as a sighting of the wrong type
   :id: DEC_WK
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_1
   :statement: Agconflo's development shall fix the worst flaw of a round.

.. workflow:: A workflow whose id has the wrong prefix
   :id: WF_WK_PREFIX
   :path: workflows/wk

.. workflow:: A workflow naming no folder
   :id: WORKFLOW_WK_NO_PATH

.. workflow:: A workflow taking the place of a tool
   :id: WORKFLOW_WK_WRONG_REPLACED
   :path: workflows/wk
   :replaces: TOOL_WK

.. flaw:: A flaw whose id has the wrong prefix
   :id: FLW_WK_PREFIX
   :flaw_status: open
   :seen_in: EVD_WK
   :concerns: WORKFLOW_WK

.. flaw:: A flaw with no status
   :id: FLAW_WK_NO_STATUS
   :seen_in: EVD_WK
   :concerns: WORKFLOW_WK

.. flaw:: A flaw with a status outside its enum
   :id: FLAW_WK_BAD_STATUS
   :flaw_status: wontfix
   :seen_in: EVD_WK
   :concerns: WORKFLOW_WK

.. flaw:: A flaw seen in no run
   :id: FLAW_WK_UNSEEN
   :flaw_status: open
   :concerns: WORKFLOW_WK

.. flaw:: A flaw seen in a run and in a decision
   :id: FLAW_WK_MIXED_SIGHTING
   :flaw_status: open
   :seen_in: EVD_WK, DEC_WK
   :concerns: WORKFLOW_WK

.. flaw:: A flaw concerning a tool and no workflow
   :id: FLAW_WK_NO_WORKFLOW
   :flaw_status: open
   :seen_in: EVD_WK
   :concerns: TOOL_WK

.. flaw:: A flaw refining a decision
   :id: FLAW_WK_WRONG_REFINES
   :flaw_status: open
   :seen_in: EVD_WK
   :concerns: WORKFLOW_WK
   :refines: DEC_WK

.. flaw:: A flaw concerning a run
   :id: FLAW_WK_WRONG_CONCERNS
   :flaw_status: open
   :seen_in: EVD_WK
   :concerns: WORKFLOW_WK, EVD_WK

.. stopgap:: A stopgap whose id has the wrong prefix
   :id: STOP_WK_PREFIX
   :removed_by: Felix-Ruh/agconflo-issues#2
   :concerns: WORKFLOW_WK

.. stopgap:: A stopgap naming nothing that removes it
   :id: STOPGAP_WK_NO_ISSUE
   :concerns: WORKFLOW_WK

.. stopgap:: A stopgap naming something that is no issue
   :id: STOPGAP_WK_BAD_ISSUE
   :removed_by: issue 2
   :concerns: WORKFLOW_WK

.. stopgap:: A stopgap of no workflow
   :id: STOPGAP_WK_NO_WORKFLOW
   :removed_by: Felix-Ruh/agconflo-issues#2

.. dec:: A decision picking a tool
   :id: DEC_WK_WRONG_PICK
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_1
   :picks: TOOL_WK
   :statement: Agconflo's development shall fix the worst flaw of a round.

.. pull_request:: The pull request the decisions above were made in
   :id: PR_1

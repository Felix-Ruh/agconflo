=========================
The record-goals workflow
=========================

The development workflow that records approved stakeholder goals in the
requirements graph, and the flaws its runs have shown.

.. workflow:: The record-goals workflow
   :id: WORKFLOW_RECORD_GOALS
   :path: workflows/record-goals

   Took a brief of goals the maintainer had approved and recorded each as a
   ``stkh_req`` in the right document, up to a staged change a person approved.
   ``WORKFLOW_AGCONFLO`` took its place in ``PR_176``
   (``DEC_ONE_WORKFLOW_REPLACES_TWO``): goals reach it as an issue asks for
   them. This need stays for the evidence and the decisions that name it. Its
   files are in git: ``git show b26dd36:workflows/record-goals/run.sh``.

.. flaw:: A need the brief names can go uncited
   :id: FLAW_BRIEF_NEED_LEFT_UNCITED
   :flaw_status: gone
   :seen_in: EVD_BRIEF_NEED_LEFT_UNCITED
   :concerns: WORKFLOW_RECORD_GOALS

   On #29, version 10 ended not ready because no body cited the measurement
   its note names, where the rewrite's run cited it. Which of the brief's
   needs concern a goal is left to the step choosing its neighbours.

.. flaw:: A goal goes on at the pass limit with a defect open
   :id: FLAW_GOAL_GOES_ON_WITH_A_DEFECT_OPEN
   :flaw_status: gone
   :seen_in: EVD_REWRITE_ON_THE_WEAK_MODEL
   :concerns: WORKFLOW_RECORD_GOALS

   Each run of the rewrite on the weak model kept one. The final step then
   says the change is not ready, and a person decides.

.. flaw:: The bodies argue relations need by need
   :id: FLAW_RELATIONS_ARGUED_NEED_BY_NEED
   :flaw_status: gone
   :seen_in: EVD_RECORD_GOALS_ON_TWO_PULL_REQUESTS
   :concerns: WORKFLOW_RECORD_GOALS

   The merged pull requests argue one or two relations at length.

.. flaw:: A goal's place within its file is a guess
   :id: FLAW_PLACEMENT_IS_A_GUESS
   :flaw_status: gone
   :seen_in: EVD_RECORD_GOALS_ON_TWO_PULL_REQUESTS
   :concerns: WORKFLOW_RECORD_GOALS

   #55 put its goals a few goals earlier than the workflow does.

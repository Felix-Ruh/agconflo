=================
Fixture: ok_board
=================

.. The control for rule_board, rule_question and rule_limit: a phase holding
   a loop, a step in each, an arrow handing on between them, one leaving the
   loop, a text beside them and an arrow ending at it, as the board draws
   two, a question asked at both model steps, and a decision bounding the
   loop and a step, every link and field as intended, so this file's golden
   records no diagnostics.

.. part:: Understand and reproduce
   :id: PART_OB_PHASE
   :board: e1
   :part_kind: phase

.. part:: For each item
   :id: PART_OB_LOOP
   :board: e2
   :part_kind: suggested_for_each
   :within: PART_OB_PHASE

.. step:: understand
   :id: STEP_OB_UNDERSTAND
   :board: e3
   :step_kind: model
   :within: PART_OB_PHASE

   **understand**
   model: what is asked, the claim

.. step:: What matters here?
   :id: STEP_OB_WHAT_MATTERS
   :board: e4
   :step_kind: model
   :within: PART_OB_LOOP

.. flow:: understand to What matters here?
   :id: FLOW_OB_EACH_ITEM
   :board: e5
   :flow_kind: hands_on
   :carries: each item
   :leaves: STEP_OB_UNDERSTAND
   :enters: STEP_OB_WHAT_MATTERS

.. flow:: For each item to understand
   :id: FLOW_OB_BACK
   :board: e6
   :flow_kind: from_back
   :carries: new items it saw
   :leaves: PART_OB_LOOP
   :enters: STEP_OB_UNDERSTAND

.. mark:: no: next
   :id: MARK_OB_NEXT
   :board: e7
   :within: PART_OB_PHASE

.. flow:: What matters here? to no: next
   :id: FLOW_OB_TO_A_TEXT
   :board: e8
   :flow_kind: orders
   :leaves: STEP_OB_WHAT_MATTERS
   :enters: MARK_OB_NEXT

.. activity:: Gathering facts
   :id: ACT_OB_GATHER

.. question:: What understand asks
   :id: QUESTION_OB_UNDERSTAND
   :asked_at: STEP_OB_UNDERSTAND, STEP_OB_WHAT_MATTERS
   :during: ACT_OB_GATHER

   What does the issue ask, and which claim does it make?

.. pull_request:: The pull request the decision below is made in
   :id: PR_9002

.. dec:: A loop and a step are gone through at most twelve times
   :id: DEC_OB_LIMIT
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_9002
   :bounds: PART_OB_LOOP, STEP_OB_WHAT_MATTERS
   :value: 12
   :statement: Agconflo's one development workflow shall go through its items in at most 12 rounds.

=================
Fixture: ok_board
=================

.. The control for rule_board: a phase holding a loop, a step in each, an
   arrow handing on between them and one leaving the loop, and a text beside
   them, every link and field as intended, so this file's golden records no
   diagnostics.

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

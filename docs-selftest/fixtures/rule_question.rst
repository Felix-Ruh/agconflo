======================
Fixture: rule_question
======================

.. The checks of a model step's question, each broken once. Every need is
   otherwise conformant, so the only defect of each is the one its title
   names.

.. part:: A phase holding the steps below
   :id: PART_RQ
   :board: e1
   :part_kind: phase

.. step:: A model step questions are asked at
   :id: STEP_RQ
   :board: e2
   :step_kind: model
   :within: PART_RQ

.. step:: A model fork questions are asked at
   :id: STEP_RQ_FORK
   :board: e3
   :step_kind: model_fork
   :within: PART_RQ

.. step:: A code step, which asks no model
   :id: STEP_RQ_CODE
   :board: e4
   :step_kind: code
   :within: PART_RQ

.. activity:: Implementing
   :id: ACT_RQ_IMPLEMENT

.. activity:: Reviewing
   :id: ACT_RQ_REVIEW

.. question:: A question whose id has the wrong prefix
   :id: ASK_RQ_PREFIX
   :asked_at: STEP_RQ
   :during: ACT_RQ_IMPLEMENT

   Which edit makes the change?

.. question:: A question asked at a code step
   :id: QUESTION_RQ_AT_CODE
   :asked_at: STEP_RQ_CODE
   :during: ACT_RQ_IMPLEMENT

   Which edit makes the change?

.. question:: A question asked at no step
   :id: QUESTION_RQ_AT_NOTHING
   :during: ACT_RQ_IMPLEMENT

   Which edit makes the change?

.. question:: A question asked at two steps
   :id: QUESTION_RQ_AT_TWO
   :asked_at: STEP_RQ, STEP_RQ_FORK
   :during: ACT_RQ_IMPLEMENT

   Which edit makes the change?

.. question:: A question during no activity
   :id: QUESTION_RQ_DURING_NOTHING
   :asked_at: STEP_RQ

   Which edit makes the change?

.. question:: A question during a step, which is no activity
   :id: QUESTION_RQ_DURING_A_STEP
   :asked_at: STEP_RQ
   :during: STEP_RQ_FORK

   Which edit makes the change?

.. question:: A question during two activities
   :id: QUESTION_RQ_DURING_TWO
   :asked_at: STEP_RQ_FORK
   :during: ACT_RQ_IMPLEMENT, ACT_RQ_REVIEW

   Does the change break this rule?

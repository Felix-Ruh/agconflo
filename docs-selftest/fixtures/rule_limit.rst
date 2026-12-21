===================
Fixture: rule_limit
===================

.. The checks of a decision setting a limit, each broken once. Every need is
   otherwise conformant, so the only defect of each is the one its title
   names.

.. pull_request:: The pull request the decisions are made in
   :id: PR_9001

.. part:: A phase holding the step below
   :id: PART_RL
   :board: e1
   :part_kind: phase

.. step:: A fork that counts
   :id: STEP_RL
   :board: e2
   :step_kind: code_fork
   :within: PART_RL

.. mark:: A text beside it
   :id: MARK_RL
   :board: e3
   :within: PART_RL

.. dec:: A value that is no number
   :id: DEC_RL_VALUE_NO_NUMBER
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_9001
   :bounds: STEP_RL
   :value: three
   :statement: Agconflo's one development workflow shall make an edit at most 3 times.

.. dec:: A value of nothing
   :id: DEC_RL_VALUE_NONE
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_9001
   :bounds: STEP_RL
   :value: 0
   :statement: Agconflo's one development workflow shall make an edit at most 0 times.

.. dec:: A value bounding no element of a board
   :id: DEC_RL_BOUNDS_NOTHING
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_9001
   :value: 3
   :statement: Agconflo's one development workflow shall make an edit at most 3 times.

.. dec:: A value bounding a text
   :id: DEC_RL_BOUNDS_A_TEXT
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_9001
   :bounds: MARK_RL
   :value: 3
   :statement: Agconflo's one development workflow shall make an edit at most 3 times.

.. dec:: A decision bounding a step to no value
   :id: DEC_RL_NO_VALUE
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_9001
   :bounds: STEP_RL
   :statement: Agconflo's one development workflow shall make an edit a few times.

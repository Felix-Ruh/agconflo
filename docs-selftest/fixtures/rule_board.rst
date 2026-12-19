===================
Fixture: rule_board
===================

.. The checks of a planning board's needs, each broken once, and the enums
   and the pattern of their fields. Every need is otherwise conformant, so
   the only defect of each is the one its title names.

.. part:: A phase holding the elements below
   :id: PART_RB
   :board: e1
   :part_kind: phase

.. step:: A step the arrows below join
   :id: STEP_RB
   :board: e2
   :step_kind: model
   :within: PART_RB

.. step:: A second step the arrows below join
   :id: STEP_RB_TWO
   :board: e3
   :step_kind: code
   :within: PART_RB

.. pull_request:: A pull request, used as a target that is no part of the board
   :id: PR_1

.. step:: A step whose id has the wrong prefix
   :id: BLOCK_RB_PREFIX
   :board: e10
   :step_kind: model
   :within: PART_RB

.. part:: A part whose id has the wrong prefix
   :id: SECTION_RB_PREFIX
   :board: e11
   :part_kind: group

.. flow:: A flow whose id has the wrong prefix
   :id: ARROW_RB_PREFIX
   :board: e12
   :flow_kind: orders
   :leaves: STEP_RB
   :enters: STEP_RB_TWO

.. mark:: A mark whose id has the wrong prefix
   :id: TEXT_RB_PREFIX
   :board: e13

.. step:: A step naming no element of the board
   :id: STEP_RB_NO_BOARD
   :step_kind: model
   :within: PART_RB

.. step:: A step naming an element in no form the board has
   :id: STEP_RB_BAD_BOARD
   :board: element-14
   :step_kind: model
   :within: PART_RB

.. step:: A step saying no kind
   :id: STEP_RB_NO_KIND
   :board: e15
   :within: PART_RB

.. step:: A step of a kind outside its enum
   :id: STEP_RB_BAD_KIND
   :board: e16
   :step_kind: robot
   :within: PART_RB

.. part:: A part saying no kind
   :id: PART_RB_NO_KIND
   :board: e17

.. part:: A part of a kind outside its enum
   :id: PART_RB_BAD_KIND
   :board: e18
   :part_kind: chapter

.. flow:: A flow saying no kind
   :id: FLOW_RB_NO_KIND
   :board: e19
   :leaves: STEP_RB
   :enters: STEP_RB_TWO

.. flow:: A flow of a kind outside its enum
   :id: FLOW_RB_BAD_KIND
   :board: e20
   :flow_kind: jumps
   :leaves: STEP_RB
   :enters: STEP_RB_TWO

.. step:: A step lying in no part
   :id: STEP_RB_NOWHERE
   :board: e21
   :step_kind: model

.. step:: A step lying in a pull request
   :id: STEP_RB_IN_A_PULL_REQUEST
   :board: e22
   :step_kind: model
   :within: PR_1

.. mark:: A mark lying in a pull request alone
   :id: MARK_RB_IN_A_PULL_REQUEST
   :board: e23
   :within: PR_1

.. mark:: A mark lying in two parts
   :id: MARK_RB_IN_TWO_PARTS
   :board: e24
   :within: PART_RB, PART_RB_NO_KIND

.. flow:: A flow leaving nothing
   :id: FLOW_RB_LEAVES_NOTHING
   :board: e25
   :flow_kind: orders
   :enters: STEP_RB_TWO

.. flow:: A flow leaving a pull request
   :id: FLOW_RB_LEAVES_A_PULL_REQUEST
   :board: e26
   :flow_kind: orders
   :leaves: PR_1
   :enters: STEP_RB_TWO

.. flow:: A flow entering nothing
   :id: FLOW_RB_ENTERS_NOTHING
   :board: e27
   :flow_kind: orders
   :leaves: STEP_RB

.. flow:: A flow entering a pull request
   :id: FLOW_RB_ENTERS_A_PULL_REQUEST
   :board: e28
   :flow_kind: orders
   :leaves: STEP_RB
   :enters: PR_1

.. flow:: A flow leaving two steps
   :id: FLOW_RB_LEAVES_TWO
   :board: e29
   :flow_kind: orders
   :leaves: STEP_RB, STEP_RB_TWO
   :enters: STEP_RB_TWO

.. flow:: A flow entering two steps
   :id: FLOW_RB_ENTERS_TWO
   :board: e30
   :flow_kind: orders
   :leaves: STEP_RB
   :enters: STEP_RB, STEP_RB_TWO

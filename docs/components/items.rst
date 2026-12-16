===============================================
Components of running a step once for each item
===============================================

What each component does so that an instance runs once for each part of what
one of its bindings carries (``ARCH_EACH_ITEM``).

.. comp_req:: A binding's each is read as whether it is taken part by part
   :id: CREQ_READER_READS_EACH
   :allocated_to: COMP_TOPOLOGY_READER
   :derived_from: FEAT_EACH_PART_ON_A_PASS
   :ears_pattern: event
   :statement: When a binding is written as a table holding each, Topology reader shall read its boolean as whether the binding takes what it carries part by part, and need no input of that table.

   ``DEC_EACH_DECLARED_ON_THE_BINDING``: ``each`` stands in a binding table
   beside ``from`` and, where they are written, ``input`` and ``first``. A
   binding written as a name, or a table without ``each``, is not taken part by
   part. A value of another kind is refused where it is written
   (``CREQ_READER_FAULT_LOCATED``). Whether ``each`` may stand where it is
   written is the wiring validator's to say, not the reader's
   (``CREQ_READER_NAMES_UNRESOLVED``).

   Failure modes:

   - **The key read past**, and a binding meant to be taken part by part read
     as taking the whole list once.
   - **A table holding each still made to name an input**, and the one way of
     writing it refused.
   - **A value other than a boolean read as false**, and a mistake in it found
     only as a step run once.

.. comp_req:: An instance taking more than one input part by part is a defect
   :id: CREQ_VALIDATOR_EACH_ONCE
   :allocated_to: COMP_WIRING_VALIDATOR
   :derived_from: FEAT_EACH_WIRING_CHECKED
   :ears_pattern: unwanted
   :statement: If an instance takes more than one of its inputs part by part, then Wiring validator shall report one defect naming that instance and those inputs.

   ``DEC_EACH_ONCE_OF_A_NODE_OUTPUT``: one list drives the runs of an
   instance; pairing the parts of two, or running every part of one with every
   part of the other, is nothing a workflow has needed. Reported with the
   instance's other defects, once however many inputs it takes so.

   Failure modes:

   - **Passed**, and the second input given whole to every run
     (``EVD_TWO_EACH_SILENTLY_WRONG``).
   - **Reported once for each input**, and one fault named several times.

.. comp_req:: A binding taken part by part that is no node's output is a defect
   :id: CREQ_VALIDATOR_EACH_OF_AN_OUTPUT
   :allocated_to: COMP_WIRING_VALIDATOR
   :derived_from: FEAT_EACH_WIRING_CHECKED
   :ears_pattern: unwanted
   :statement: If a binding taken part by part takes a router's input or declares its first context or its instance's node type routes, then Wiring validator shall report a defect naming that binding.

   ``DEC_EACH_ONCE_OF_A_NODE_OUTPUT``: a list is checked as one when the node
   making it reports it (``DEC_EACH_TAKES_PARTS_OF_ITS_TYPE``), which a router's
   input passed on and a declared first context never are; and a router run
   once per part would take a branch per part, where a run goes one way. A
   node type that does not resolve is not asked whether it routes.

   Failure modes:

   - **A first context taken part by part passed**: a text has no part, so the
     first pass runs nothing and gives an empty list.
   - **A router's input taken part by part passed**: a list that was never
     checked, an argument among them, given to the runs part by part.
   - **A router's instance passed**, and its routes counted as passes of a
     list.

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

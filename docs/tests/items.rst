=============================================
Running a step once for each item: test cases
=============================================

How each requirement of ``features/items`` and ``components/items`` is
checked.

.. test_case:: A binding's each is read as whether it is taken part by part
   :id: TEST_READER_EACH_READ
   :verifies: CREQ_READER_READS_EACH
   :test_kind: positive
   :coverage: full

   A binding table holding ``each = true`` and no ``input``, one on a router's
   input, one saying ``each = false``, a binding by name, and one written as a
   table of its own: each is read as written, the first two taken part by
   part, the others not, and a table holding ``each`` needs no ``input``. One
   holding ``first`` and ``each`` is read with both, as the reader resolves
   nothing. ``each = "yes"`` is refused at its value as no boolean, and a
   table with neither ``each`` nor ``first`` still needs its ``input``.

   Catches: the key read past; a table holding ``each`` made to name an input;
   a value other than a boolean read as false.

.. test_case:: A binding taken part by part is written back as a table holding each
   :id: TEST_WRITER_EACH_WRITTEN
   :verifies: CREQ_WRITER_WRITES
   :test_kind: positive
   :coverage: partial

   A document whose binding takes its parts is written back unchanged byte for
   byte, comment and quotes and all. The same binding no longer taken part by
   part is written back as the name alone, and a new instance whose binding
   takes its parts is written as a table of ``from`` and ``each = true``; the
   document reads back as the definition.

   Catches: ``each`` dropped on the way back, which reads back as a step run
   once with the whole list.

.. test_case:: A binding taken part by part where it cannot be is a defect
   :id: TEST_WIRING_EACH_CHECKED
   :verifies: CREQ_VALIDATOR_EACH_ONCE, CREQ_VALIDATOR_EACH_OF_AN_OUTPUT
   :test_kind: error_path
   :coverage: full

   One definition holding every misplaced ``each``: an instance taking two
   inputs part by part, one taking a router's input so, one whose binding
   declares a first context, and a router's instance taking its input so.
   Every one is reported at once in the definition's order, the first as one
   defect naming both inputs and no parameter, the others each naming its
   instance and parameter, with the messages a person reads. The control: one
   binding of a node's output taken part by part beside another taken whole
   reports nothing.

   Catches: a second input taken part by part passed; one defect per input;
   a first context, a router's input or a router's instance taken part by
   part passed.

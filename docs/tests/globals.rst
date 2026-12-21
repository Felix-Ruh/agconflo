====================================
Contexts many steps read: test cases
====================================

How each requirement of ``features/globals`` and ``components/globals`` is
checked.

.. test_case:: A workflow's globals are read with the instances supplying them
   :id: TEST_READER_GLOBALS_READ
   :verifies: CREQ_READER_READS_GLOBALS
   :test_kind: error_path
   :coverage: full

   ``globals`` written inline and as a table of its own: each type read with
   its instance in the order written, one naming no instance read as it is; a
   document without the key supplies none. ``globals`` not a table, an entry
   that is a table and a type of no name are each refused at their line and
   column, the message read as a sentence.

   Catches: the table passed over; an entry of another kind read or dropped;
   a fault placed elsewhere than where it is written.

.. test_case:: A workflow's globals are written back, entry by entry
   :id: TEST_WRITER_GLOBALS_WRITTEN
   :verifies: CREQ_WRITER_WRITES_GLOBALS
   :test_kind: positive
   :coverage: full

   A table of its own, with comments, is written back byte for byte, and so is
   one holding a comment and no entry. One entry given another instance keeps
   its place and its comment, one taken out goes and one added comes last;
   none left, the key goes; one again, it is written anew. Each is read back
   as the definition. One supplied three times is refused as one unwritable
   shape, the document left as it was.

   Catches: an entry dropped, kept past its removal or written over the
   comment beside it; a definition written that is read back otherwise.

.. test_case:: Each global a workflow supplies is made by its instance and read
   :id: TEST_WIRING_GLOBALS_CHECKED
   :verifies: CREQ_VALIDATOR_GLOBAL_SUPPLIED, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :test_kind: error_path
   :coverage: full

   A global read by a node type of the workflow, or by one a model may call,
   reports nothing, supplied by an instance or by none. An entry naming no
   instance, one making another type, a router, one declaring its failure and
   one with endings are each one defect; an entry nothing reads is one, beside
   its other fault; one global supplied three times is one. Each is read as a
   sentence. A supplier sharing its name with another instance is the shared
   name's one defect.

   Catches: an entry no run could supply let through; a global read by a
   called node type alone taken for one nothing reads; one fault hiding
   another.

.. test_case:: An instance off the run's one pass supplies no global
   :id: TEST_WIRING_SUPPLIERS_MADE_ONCE_CHECKED
   :verifies: CREQ_VALIDATOR_GLOBAL_MADE_ONCE, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :test_kind: error_path
   :coverage: full

   One workflow of a loop through a router, a list taken in rounds, a step
   that may fail and a list taken part by part. An instance with no input, the
   one gathering the parts and the one reading what the rounds left supply a
   global. One in the loop, one on the branch out of it, one reading the
   output of the step that may fail, one its failure, and each on the rounds'
   cycle are refused, the passes each runs on told as a sentence.

   Catches: a global made on several passes or on none let through; one made
   once refused for the list or the rounds before it.

.. test_case:: An instance waiting on a reader of its global supplies none
   :id: TEST_WIRING_SUPPLIER_WAITING_ON_A_READER_REPORTED
   :verifies: CREQ_VALIDATOR_SUPPLIER_WAITS_ON_NO_READER, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :test_kind: error_path
   :coverage: full

   A supplier reading its own global, by its node type or by one its model may
   call, and one waiting on a reader through a binding, two bindings, an
   order, a reader's call, a step of a list's rounds, and the supplier of
   another global, where each of the two suppliers waits on the other: each
   refused, naming the reader. One waiting on what reads nothing is not.

   Catches: a run that would end able to make no further progress let
   through, by any of the ways an instance waits.

.. test_case:: A node type's inputs each have a name of their own
   :id: TEST_WIRING_INPUTS_NAMED_ONCE_CHECKED
   :verifies: CREQ_VALIDATOR_INPUTS_NAMED_ONCE, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :test_kind: error_path
   :coverage: full

   A node type no instance is of, reading a global of its parameter's name and
   another listed three times: one defect for each, naming no instance, read
   as a sentence. One reading a global of its parameter's type, under another
   name, reports nothing.

   Catches: one input written over another of its name; a type taken for a
   name.

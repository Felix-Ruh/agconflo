=============================================
Inputs read where they are needed: test cases
=============================================

The tests of ``components/inputs`` and of the features above them.

.. test_case:: What a workflows entry says each parameter fills is read and matched
   :id: TEST_PROJECT_FILLS_READ_AND_MATCHED
   :verifies: CREQ_PROJECT_READS_FILLS, CREQ_PROJECT_READS_WORKFLOWS
   :test_kind: positive
   :coverage: full

   Three parameters said to fill two of one step and one of another, given in
   the node type's order; one said and two by name, the second on the step the
   first fills; and one named as an instance and said to fill another's. An
   entry that is a number, one with a key it does not take, one without its
   manifest, and a manifest and fills of other kinds are each refused at their
   place, or at the document's start for what is missing.

   Catches: the entry's order taken; a name preferred to what is said.

.. test_case:: What a workflows entry says amiss is refused at its place
   :id: TEST_PROJECT_FILLS_AMISS_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_FILLS, FEAT_HANDED_OVER_AMISS_REFUSED, CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION
   :test_kind: error_path
   :coverage: full

   A parameter the node type lacks; one said to fill a misspelt parameter and
   one bound inside, with the two then left unfilled; one named as an instance
   and said to fill another's, the first then unfilled; one filled twice, told
   once; a name whose instance has nothing left, and one with two left, told
   what to write; two swapped, of another type each; and a name two parameters
   are written as. Each is read as a sentence with the place it points to.

   Catches: a misspelt name that drops an input; the first of two alike taken.

.. test_case:: Through the binary two things are handed to one step
   :id: TEST_COMMAND_FILLS_END_TO_END
   :verifies: FEAT_HANDED_OVER_BY_NAME, FEAT_HANDED_OVER_AMISS_REFUSED, CREQ_COMMAND_PRINTS_STRUCTURE, CREQ_RUNNER_PERFORMS_INVOKED
   :test_kind: positive
   :coverage: full

   A workflow invoking one that invokes another, three things handed through
   both, two to one step of each: the result holds each under its name, a
   resume gives the same, and ``check --structure`` prints the pairs of both.
   A misspelt parameter in the middle one's manifest exits 4 from ``check`` and
   from ``run`` naming the file and the place, and leaves no record.

   Catches: two things swapped on their way; a refusal without the file.

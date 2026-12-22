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

.. test_case:: A binding taking the workflow's argument is read with what goes beside parts
   :id: TEST_READER_ARGUMENT_READ
   :verifies: CREQ_READER_READS_ARGUMENT
   :test_kind: error_path
   :coverage: full

   Read with every key that goes beside ``each`` and a label, and alone, with no
   source either way. Refused at their place, each read as a sentence: a source,
   a first context and rounds beside it, ``argument = false``, a text for it, and
   ``most`` and ``failed`` without ``each``.

   Catches: a source beside it passed over; false read as true.

.. test_case:: A binding taking the workflow's argument is written back
   :id: TEST_WRITER_ARGUMENT_WRITTEN
   :verifies: CREQ_WRITER_WRITES_ARGUMENT
   :test_kind: positive
   :coverage: full

   Unchanged, the document stays byte for byte. One moved to another instance, a
   source written in its place, one new with a label and one new that takes no
   parts read back as they are held. With a source, a first context or rounds it is refused naming it.

   Catches: a binding of an empty name written.

.. test_case:: A binding taking the workflow's argument is held to what any taken part by part is
   :id: TEST_WIRING_ARGUMENT_BINDINGS_CHECKED
   :verifies: CREQ_VALIDATOR_EACH_OF_AN_OUTPUT, CREQ_VALIDATOR_EACH_ONCE, CREQ_VALIDATOR_FAILED_TOLD_APART, FEAT_EACH_WIRING_CHECKED
   :test_kind: error_path
   :coverage: partial

   Beside an input taken whole and beside a parameter nothing binds it is no
   defect. Two on one instance, one on a router's, one beside a binding of the
   same parameter, one for a parameter its type lacks, and one whose failed part
   is of the output's type are each one defect.

   Catches: an argument refused as no node's output; one let through where a
   list of a node's is not.

.. test_case:: An argument is gone through on every pass, and resumed from every record
   :id: TEST_RUN_ARGUMENT_GONE_THROUGH_ON_EVERY_PASS
   :verifies: CREQ_SCHEDULER_GIVES_ARGUMENT_PARTS, FEAT_ARGUMENT_PART_BY_PART, CREQ_RUN_GATHERS
   :test_kind: positive
   :coverage: full

   A step in a loop taking its argument part by part, given lists of two, one and
   none: each pass gives it every part, in order, the very contexts of the list,
   and a list of none is gathered. Resumed from each record the run holds on the
   way, it goes on to the same record.

   Catches: a list gone through on the first pass alone; a loop refused for an
   argument beside it.

.. test_case:: A run given no list for a parameter taken part by part does not start
   :id: TEST_RUN_ARGUMENT_THAT_IS_NO_LIST_REFUSED
   :verifies: CREQ_RUN_REFUSES_ARGUMENT_NOT_A_LIST, FEAT_ARGUMENT_NOT_A_LIST_REFUSED, CREQ_RUN_REFUSES_UNFILLED_SIGNATURE, CREQ_RECORD_REFUSES_WHAT_START_REFUSES
   :test_kind: error_path
   :coverage: full

   A text, and a list with a part of another type, each told as what it is;
   nothing, and a context of another type, told as for any parameter. Said
   without ``each``, the parameter takes either, and the run writes the record it
   does where no binding names it. That record is refused where the workflow now
   takes the argument part by part.

   Catches: a run on nothing for a text; a parameter taken for a bound one.

.. test_case:: An argument is taken no further than its binding says
   :id: TEST_RUN_ARGUMENT_TAKEN_NO_FURTHER_THAN_ITS_MOST
   :verifies: CREQ_SCHEDULER_GIVES_ARGUMENT_PARTS, CREQ_SCHEDULER_TAKES_NO_FURTHER
   :test_kind: positive
   :coverage: partial

   Of an argument of three, a binding taking two at most runs its step twice. An
   instance of no name reading that step is run, and may make a text.

   Catches: what goes beside a list left out for one that is an argument; no
   source taken for the instance of no name.

.. test_case:: Texts a person gives for a parameter taken part by part are its items
   :id: TEST_RUNNER_TEXTS_GIVEN_MAKE_A_LIST
   :verifies: CREQ_RUNNER_TEXTS_A_LIST, CREQ_RUNNER_ARGUMENTS_AS_TEXT
   :test_kind: positive
   :coverage: full

   Four texts, one of two lines, one empty and one given twice, another
   parameter's between them: the step runs once for each, in order, given each
   exactly; a resume gives the same. One text is a list of one. None is refused,
   and so are two for the parameter taken whole, with no record left.

   Catches: a text split at its line end; an empty item dropped.

.. test_case:: A text a step hands in for a list fails that step
   :id: TEST_RUNNER_TEXT_HANDED_IN_FOR_A_LIST_FAILS_ITS_STEP
   :verifies: CREQ_RUNNER_FAILS_A_STEP_HANDING_NO_LIST, CREQ_RUN_REFUSES_ARGUMENT_NOT_A_LIST, CREQ_RUNNER_TEXTS_A_LIST, FEAT_ARGUMENT_NOT_A_LIST_REFUSED
   :test_kind: error_path
   :coverage: full

   A step's text of two lines filling a parameter the workflow it invokes takes
   part by part: the step fails naming the workflow, the parameter and that a
   text has no parts, no run of that workflow is recorded, and a resume comes to
   the same. Kept by ``failed`` on the step, the run goes on from it.

   Catches: the invoked workflow run once on the whole text; the whole run
   refused in its middle.

.. test_case:: Through the binary a workflow goes through what it is given
   :id: TEST_COMMAND_ARGUMENT_PART_BY_PART_END_TO_END
   :verifies: FEAT_ARGUMENT_PART_BY_PART, CREQ_COMMAND_PRINTS_STRUCTURE, CREQ_READER_READS_ARGUMENT
   :test_kind: positive
   :coverage: full

   Two texts and a file's for one parameter, the step judging each and going on
   past its second ending: each reader is given its own, those of files after
   the others, and a resume prints the same. ``check --structure`` prints the
   binding as taking the argument from no source. Given none the run exits 4
   naming the parameter, with no record; a source beside it exits 4 at its place.

   Catches: a list that ``--arg`` cannot give; a printout naming a source of no
   name.

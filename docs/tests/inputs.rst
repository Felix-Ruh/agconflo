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

.. test_case:: An input is read once its step has run, through a chain of steps
   :id: TEST_RUN_AN_INPUT_IS_READ_ONCE_ITS_STEP_HAS_RUN
   :verifies: CREQ_SCHEDULER_GIVES_AN_INPUT, FEAT_INPUT_OF_ANOTHER_STEP
   :test_kind: positive
   :coverage: partial

   Written last first, one step reads what the step before it was given, which
   that one read of what the first was given: an output and an argument. Each
   waits for the step it reads; resumed from every record, each is given the
   same and the run ends with the same record.

   Catches: a reader run before the step it reads; an argument not handed on.

.. test_case:: Inputs followed back through any wiring give what was made
   :id: TEST_RUN_INPUTS_FOLLOWED_BACK_GIVE_WHAT_WAS_MADE
   :verifies: CREQ_SCHEDULER_GIVES_AN_INPUT
   :test_kind: positive
   :coverage: partial

   A property: of up to eight steps each reading an output or an input of any
   earlier one, in order or reversed, each is given the text found by following
   its bindings back in the drawing itself. Resumed from every record.

   Catches: the wrong input of a step, or the wrong step of a chain.

.. test_case:: An input is read of its own pass round a loop
   :id: TEST_RUN_AN_INPUT_IS_READ_OF_ITS_PASS_ROUND_A_LOOP
   :verifies: CREQ_SCHEDULER_GIVES_AN_INPUT, CREQ_RUN_WALKS_ROUTED
   :test_kind: positive
   :coverage: partial

   A step tried once and three times until its router goes on: the step after
   reads the item and the history it was given on the pass that passed, a
   declared first context where that was the first.

   Catches: the input of the first or of the last pass but one; a first
   context not handed on.

.. test_case:: An input is read where its step ended
   :id: TEST_RUN_AN_INPUT_IS_READ_WHERE_ITS_STEP_ENDED
   :verifies: CREQ_SCHEDULER_GIVES_AN_INPUT, FEAT_INPUT_OF_ANOTHER_STEP
   :test_kind: positive
   :coverage: partial

   A step ending at one of two: what reads its input at the one reached runs,
   what reads it at the other does not, and what names no ending runs at
   either.

   Catches: an ending beside an input passed over.

.. test_case:: The list a step takes part by part is read whole
   :id: TEST_RUN_A_LIST_TAKEN_PART_BY_PART_IS_READ_WHOLE
   :verifies: CREQ_SCHEDULER_GIVES_THE_WHOLE_LIST
   :test_kind: positive
   :coverage: full

   Beside what the parts came to and the step's other input: a list of two, one
   of three taken no further than one, and an empty one; read at an ending the
   list goes on at with parts there and with none, and at the one stopping it;
   and a list one item of which failed.

   Catches: the last part given; nothing given of an empty list; the parts
   taken given for the list.

.. test_case:: An input of a step on a loop in rounds is read once they ended
   :id: TEST_RUN_AN_INPUT_OF_A_STEP_ON_ROUNDS_IS_READ_ONCE_THEY_ENDED
   :verifies: CREQ_SCHEDULER_GIVES_AN_INPUT, CREQ_SCHEDULER_READS_ROUNDS_ONCE_ENDED
   :test_kind: positive
   :coverage: partial

   A step asks one question again in rounds; the one answering, off the loop,
   reads the question it was given and what it read back last, beside what
   every round found, and runs once. Then the loop is closed through an input
   alone, and goes round as long.

   Catches: the question refused or read of a round; a loop through an input
   not found, its steps waiting for one another.

.. test_case:: A loop goes back on an input at an ending
   :id: TEST_RUN_A_LOOP_GOES_BACK_ON_AN_INPUT_AT_AN_ENDING
   :verifies: CREQ_SCHEDULER_GIVES_AN_INPUT, CREQ_RUN_ENDS_WITH_AN_INPUT
   :test_kind: positive
   :coverage: partial

   A plan gone through item by item, one item ending where the plan is made
   anew from the plan the step was given: three plans, each made of the last,
   and the run ends with the third, an input of the step going through it.

   Catches: the first plan read back for ever; the output given as the result.

.. test_case:: An input is one of several sources
   :id: TEST_RUN_AN_INPUT_IS_ONE_OF_SEVERAL_SOURCES
   :verifies: CREQ_SCHEDULER_GIVES_AN_INPUT, CREQ_SCHEDULER_GIVES_WHICHEVER
   :test_kind: positive
   :coverage: partial

   One step reads whichever was made of a step's input on one branch of a
   router, and on the other a second step's input where it ended at one ending
   and its output where at the other; and of a step keeping its failure, its
   input where it made its output and its failure where not.

   Catches: an input taken for the output among several sources.

.. test_case:: An input of a step that failed before is read of the pass it did not
   :id: TEST_RUN_AN_INPUT_ROUND_A_FAILING_STEP_IS_READ_OF_ITS_PASS
   :verifies: CREQ_SCHEDULER_GIVES_AN_INPUT, CREQ_SCHEDULER_GIVES_PASS_FAILURE
   :test_kind: positive
   :coverage: partial

   A step keeping its failure is tried again from what mends it, failing never,
   once and twice: the step after reads what it was given on the pass it made
   its output, beside that output.

   Catches: a pass that failed left out of the count, and the input of another
   pass, or none, given after it.

.. test_case:: A run ends with an input of the step it ends at
   :id: TEST_RUN_A_RUN_ENDS_WITH_AN_INPUT
   :verifies: CREQ_RUN_ENDS_WITH_AN_INPUT, FEAT_RUN_ENDS_WITH_AN_INPUT
   :test_kind: positive
   :coverage: full

   A judge ending at yes gives back the case it judged, at no what it said; and
   a step without endings gives back what it was given once it has run.

   Catches: the output given for the input, or the input at another ending.

.. test_case:: An input that no run could hand on is a defect
   :id: TEST_WIRING_INPUTS_TAKEN_CHECKED
   :verifies: CREQ_VALIDATOR_ROUTED_INPUT, CREQ_VALIDATOR_INPUT_NOT_IN_ROUNDS, CREQ_VALIDATOR_ENDING_INPUT_FITS, CREQ_VALIDATOR_NODE_ENDINGS_TAKEN, CREQ_VALIDATOR_TYPES_AGREE, CREQ_VALIDATOR_CYCLE_STARTED, FEAT_INPUT_AMISS_REFUSED
   :test_kind: error_path
   :coverage: full

   Of a step going through a list: another input read whichever ending was
   reached and at one, and the list read as its items' type, no defect; read as
   another type, an input it does not declare, a global it reads, and an ending
   it does not declare, each one sentence. An input read at an ending nothing
   else takes takes it, one naming none does not; a router's at an ending is
   refused. A list taken in rounds is refused alone and among several sources,
   the step's other input and the listing step's not. An ending is held to the
   same, on a router told to name a branch, and two told apart by the input
   alone are refused. A cycle through an input needs its first context.

   Catches: a reader waiting for ever; results beside another round's items;
   an ending gone unread because an input of the step is read.

.. test_case:: The input a workflow ends with is read
   :id: TEST_READER_ENDING_INPUT_READ
   :verifies: CREQ_READER_READS_ENDING_INPUT
   :test_kind: positive
   :coverage: full

   Beside an ending passed on, alone and labelled; an ending on a branch keeps
   the input there and has none of its own; a number is refused where written.

   Catches: the input passed over; a branch's input read twice.

.. test_case:: The input a workflow ends with is written back
   :id: TEST_WRITER_ENDING_INPUT_WRITTEN
   :verifies: CREQ_WRITER_WRITES_ENDING_INPUT
   :test_kind: positive
   :coverage: full

   Left as written where nothing changed, its keys in another order and a
   comment beside it; another input and one given to an ending written as a
   name are written anew and read back as the definition. Beside a branch it is
   refused, the document left as it was.

   Catches: the input dropped; an ending with one written as a name alone.

.. test_case:: An ending gives back an input's type
   :id: TEST_PROJECT_AN_ENDING_GIVES_BACK_AN_INPUT
   :verifies: CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION, FEAT_RUN_ENDS_WITH_AN_INPUT
   :test_kind: error_path
   :coverage: partial

   An invoked workflow ends with an input of a step making another type: an
   invoking node type giving back the input's type matches, and one giving back
   what the step makes is refused.

   Catches: an ending with an input held to the step's output.

.. test_case:: Through the binary an input of a script, a person, a tool and a workflow is read
   :id: TEST_COMMAND_INPUTS_OF_EVERY_KIND_OF_STEP_END_TO_END
   :verifies: FEAT_INPUT_OF_ANOTHER_STEP, FEAT_RUN_ENDS_WITH_AN_INPUT, FEAT_INPUT_AMISS_REFUSED, CREQ_COMMAND_PRINTS_STRUCTURE
   :test_kind: positive
   :coverage: full

   A person is shown what a tool was given beside what it printed; a workflow
   run for each item of a list is given what the person was; and a script reads
   of that workflow's step the whole list, its three parts kept, and the other
   input, beside what the items ending amiss came to. The workflow within ends
   with the item it was given, the outer one with an input or an output.
   Answered in a second process and resumed in a third, the result is the same.
   ``check --structure`` prints each input with its ending, and a list read as
   another type exits 4 with the sentence.

   Catches: an input held for a script alone; one lost between processes.

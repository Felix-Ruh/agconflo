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
   a first context, a text read otherwise and rounds beside it,
   ``argument = false``, a text for it, and ``most`` and ``failed`` without
   ``each``.

   Catches: a source beside it passed over; false read as true.

.. test_case:: A binding taking the workflow's argument is written back
   :id: TEST_WRITER_ARGUMENT_WRITTEN
   :verifies: CREQ_WRITER_WRITES_ARGUMENT
   :test_kind: positive
   :coverage: full

   Unchanged, the document stays byte for byte. One moved to another instance, a
   source written in its place, one new with a label and one new that takes no
   parts read back as they are held. With a source, a first context, a text
   read otherwise or rounds it is refused naming it.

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

.. test_case:: A list within a list is gone through two workflows deep
   :id: TEST_RUNNER_LIST_WITHIN_A_LIST_GONE_THROUGH
   :verifies: FEAT_ARGUMENT_PART_BY_PART, CREQ_SCHEDULER_GIVES_ARGUMENT_PARTS, CREQ_RUNNER_CARRIES_PARTS, CREQ_RUNNER_FAILS_A_STEP_HANDING_NO_LIST, CREQ_PROJECT_READS_FILLS
   :test_kind: positive
   :coverage: full

   A step makes a list of lists of lists; a workflow run for each item goes
   through that one's items, and the workflow it runs for each of those through
   its. Two items of two and of one, an item of none, and one whose one item
   has none: each is judged once, the results joined as the lists were, and a
   resume gives the same. Where one item within is a text, the step fails
   saying which parameter takes a list.

   Catches: a list handed in as its text; the outer list gone through inside.

.. test_case:: A part of an argument that fails is kept in its place
   :id: TEST_RUNNER_PART_OF_AN_ARGUMENT_FAILING_IS_KEPT
   :verifies: CREQ_READER_READS_ARGUMENT, CREQ_SCHEDULER_GIVES_ARGUMENT_PARTS, CREQ_SCHEDULER_GIVES_THE_WHOLE_LIST, CREQ_RUN_TAKES_ITEM_FAILURE
   :test_kind: error_path
   :coverage: partial

   Of three items the second fails: where the binding says ``failed``, a step
   reading the results beside the whole list finds the failure at the second
   place, and a resume gives the same; where it does not, the run ends there.

   Catches: what goes beside a list left out for one that is an argument; the
   results and the list read out of step.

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
   the step's other input and the listing step's not. One read at an ending or
   whichever was reached is refused, each named with its ending. An ending is held to the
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

.. test_case:: An argument is gone through on each pass of a loop entered from another's exit
   :id: TEST_PASSES_ARGUMENT_GONE_THROUGH_ON_EACH_PASS_OF_A_LATER_LOOP
   :verifies: CREQ_SCHEDULER_GIVES_ARGUMENT_PARTS, CREQ_SCHEDULER_GIVES_THE_WHOLE_LIST, CREQ_SCHEDULER_READS_ENDED_LOOP
   :test_kind: positive
   :coverage: partial

   A step of the second of two loops takes the workflow's list of two part by
   part on each of its two passes, and one reading nothing else once. A step
   after both reads that list back whole as the first one's input. The same in
   the reverse order written and from every record.

   Catches: an argument holding its step to a pass; a list taken from no step
   read back as its last part.

.. test_case:: An input is read on the passes its own step ran on
   :id: TEST_PASSES_INPUT_READ_ON_ITS_STEPS_OWN_PASSES_OF_A_LOOP
   :verifies: CREQ_SCHEDULER_GIVES_AN_INPUT, CREQ_SCHEDULER_GIVES_OTHERWISE, CREQ_SCHEDULER_READS_ENDED_LOOP
   :test_kind: positive
   :coverage: partial

   Four passes, a fork leading to a note on the second and the fourth: the step
   after both reads what the note was given on those, and the text on the
   others. Off the loop, the last pass's input of a step is read.

   Catches: a step's own passes counted as its loop's, and the note's second
   input read for ever as not there.

.. test_case:: An input stands beside a first context and a text read otherwise
   :id: TEST_PASSES_INPUT_READ_FIRST_AND_OTHERWISE_ROUND_A_LOOP
   :verifies: CREQ_SCHEDULER_GIVES_AN_INPUT, CREQ_SCHEDULER_GIVES_OTHERWISE, CREQ_SCHEDULER_GIVES_FIRST
   :test_kind: positive
   :coverage: partial

   An edit gone back to in two ways reads, on the one through a hint, what the
   hint was asked about: its first context, then the text, the hint's input, the
   text and the hint's second.

   Catches: the hint's own text given; an earlier hint's input read again.

.. test_case:: An input is read at the ending its step reached on each pass
   :id: TEST_PASSES_INPUT_READ_AT_THE_ENDING_OF_EACH_PASS
   :verifies: CREQ_SCHEDULER_GIVES_AN_INPUT, CREQ_SCHEDULER_GIVES_OTHERWISE, CREQ_SCHEDULER_GIVES_THE_ENDING_TAKEN
   :test_kind: positive
   :coverage: partial

   A step ends badly and then well: one step reads its input on the first pass
   alone, another on the second alone, reading the text on the first.

   Catches: an ending beside an input passed over round a loop.

.. test_case:: Rounds whose way back is an input run as long and are read once ended
   :id: TEST_PASSES_ROUNDS_CLOSED_THROUGH_AN_INPUT_RUN
   :verifies: CREQ_SCHEDULER_GIVES_AN_INPUT, CREQ_SCHEDULER_READS_ROUNDS_ONCE_ENDED, CREQ_SCHEDULER_ENDS_THE_ROUNDS
   :test_kind: positive
   :coverage: partial

   Rounds entered from a loop's exit, closed through what a step was given of
   each round and not what it made: a list of two, one of one and an empty one
   that ends them. A step off the rounds reads that input of their last pass.

   Catches: a cycle no router is on through an input not found; the output of
   the step read in place of its input.

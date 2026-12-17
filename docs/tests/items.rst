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

.. test_case:: Each part activates its instance once, and its reader is given the outputs composed
   :id: TEST_RUN_EACH_PART_ACTIVATES_ONCE
   :verifies: CREQ_SCHEDULER_GIVES_EACH_PART, CREQ_RUN_GATHERS, FEAT_EACH_PART_ON_A_PASS, FEAT_EACH_RESULTS_COMPOSED
   :test_kind: positive
   :coverage: full

   A list of three parts joined by a bar between spaces and a note beside it: the instance
   taking the list part by part is activated three times, numbered 3, 4 and 5
   after the list and the note, each given its own part in order; one
   gathering, of that instance; six activations spent; the run completes. Its
   reader is given the three outputs in order, under the type the instance
   declares, joined as the list was.

   Catches: the whole list given; parts out of order; the outputs given one by
   one instead of composed; a gathering numbered.

.. test_case:: An empty list is gathered with no activation
   :id: TEST_RUN_EMPTY_LIST_GATHERS_WITHOUT_ACTIVATION
   :verifies: CREQ_SCHEDULER_GIVES_EACH_PART, CREQ_RUN_GATHERS
   :test_kind: positive
   :coverage: full

   A list with no part: the instance taking it is never activated, is gathered
   once, and its reader is given an empty composition joined by the list's
   separator; three activations spent, the run completed.

   Catches: an activation given nothing for its parameter; a reader left
   waiting for outputs that never come.

.. test_case:: For any list, its instance runs once a part and its reader gets the outputs in order
   :id: TEST_RUN_EACH_RUNS_ONCE_PER_PART
   :verifies: CREQ_SCHEDULER_GIVES_EACH_PART, CREQ_RUN_GATHERS
   :test_kind: property
   :coverage: full

   For lists of 0 to 7 parts joined by any of space, comma, semicolon, bar
   and line end, up to three: one activation a part, given that part; the
   reader's composition joined as the list was, its parts the outputs in
   order; count + 3 activations spent.

   Catches: an off-by-one at either end of a list; a separator lost.

.. test_case:: Two lists in sequence: the second takes the first's results part by part
   :id: TEST_RUN_LISTS_IN_SEQUENCE
   :verifies: CREQ_RUN_REFUSES_NOT_A_LIST, CREQ_RUN_GATHERS
   :test_kind: positive
   :coverage: full

   A list of three parts taken part by part, and what that instance gives back
   taken part by part by a second: each output of the first is taken as a
   part, the first and then the second gathered, seven activations spent, and
   the second given the first's outputs one by one in order; the run
   completes with three parts.

   Catches: a part's output checked as a list, which refused the first part
   (found when the prototype's measurements were run again on the build).

.. test_case:: An output taken part by part that is no list of the parameter's type is refused
   :id: TEST_RUN_NOT_A_LIST_REFUSED
   :verifies: CREQ_RUN_REFUSES_NOT_A_LIST, FEAT_EACH_NOT_A_LIST_REFUSED
   :test_kind: error_path
   :coverage: full

   The list's maker reports a text, then a composition holding a part of
   another type: each is refused naming the maker, the reader, the parameter
   and, for the second, the part; the message says a list is a composition of
   its items; the activation stays outstanding, counted once, and nothing is
   recorded. A list of the parameter's type is then taken.

   Catches: a text taken as a list of nothing; a part of another type passed
   to a typed parameter.

.. test_case:: A gathering spends no budget and is made before the budget is checked
   :id: TEST_RUN_GATHERING_SPENDS_NO_BUDGET
   :verifies: CREQ_RUN_GATHERING_UNCOUNTED
   :test_kind: positive
   :coverage: full

   Three parts, a list, a note and a reader: six activations. A budget of six
   completes the run, the gathering spending none of it; a budget of four
   stops before the last part, with no gathering made. With the instance
   taken part by part as the designated output, a budget of four, the list
   and its three parts, completes the run, the gathering made after the last
   part.

   Catches: a gathering counted; the budget checked before a gathering due
   (found when that order was reverted and the first two cases still passed).

.. test_case:: A cycle of gatherings alone is gathered once and the run goes on
   :id: TEST_RUN_GATHERING_ALONE_DOES_NOT_GO_ROUND
   :verifies: CREQ_RUN_NO_GATHERING_WITHOUT_PROGRESS
   :test_kind: error_path
   :coverage: full

   An instance taking an empty list part by part beside its own last result,
   so that nothing on its cycle is ever activated, and a designated output
   made by an activation of its own: the wiring is clean, the instance is
   gathered once, and the run completes within fifty steps.

   Catches: a gathering made on every step, a run that never ends.

.. test_case:: A gathering is refused with nothing due or with an exhausted source
   :id: TEST_RUN_GATHER_REFUSED_WHEN_NOTHING_IS_DUE
   :verifies: CREQ_RUN_GATHERS
   :test_kind: error_path
   :coverage: full

   Asked to gather before the run started stepping, and with an activation
   outstanding, the run refuses, nothing due. Once the gathering is due, a
   source with nothing left to issue is refused and the gathering stays due;
   with a source it is made and the reader offered.

   Catches: an output made up with nothing due; a gathering lost when its
   source could not issue.

.. test_case:: An instance gathered without ever activating is named when the run is stuck
   :id: TEST_RUN_QUIESCENCE_NAMES_AN_INSTANCE_GATHERED_WITHOUT_ACTIVATING
   :verifies: CREQ_RUN_ENDS_QUIESCENT
   :test_kind: error_path
   :coverage: partial

   An instance gathering an empty list, and a router sending nowhere: the run
   ends quiescent naming that instance and the one the router never reached,
   the first named although its gathering was its only output.

   Catches: an instance that never activated left out of what was waiting.

.. test_case:: A gathering is recorded, and a resume takes it back
   :id: TEST_RECORD_GATHERING_RECORDED_AND_RESUMED
   :verifies: CREQ_RECORD_HOLDS_GATHERINGS
   :test_kind: positive
   :coverage: full

   A run of three parts, its record kept after every step: the gathering is an
   event of its own naming its instance and composition. Resumed from every
   record kept, what is left is performed and never more, and a record holding
   the gathering gives back the very composition, its identifier the
   record's; the finished record resumes to the same completed result.

   Catches: the gathering composed anew on resume; a part performed again.

.. test_case:: A gathering recorded otherwise than the run would make it is refused
   :id: TEST_RECORD_GATHERING_OTHERWISE_REFUSED
   :verifies: CREQ_RECORD_HOLDS_GATHERINGS
   :test_kind: error_path
   :coverage: full

   A finished record with its gathering's parts in another order, joined
   otherwise, or of another type: each refused as a report the run would not
   have made, naming it; and a gathering recorded where the run offers an
   activation instead, the last part's output taken out, refused too. The
   message says the run gathers the outputs of its parts otherwise.

   Catches: a resumed run carried on with results it never made.

.. test_case:: A script host runs a list part by part and composes its gathering
   :id: TEST_SCRIPTED_EACH_PART_SCRIPTED
   :verifies: CREQ_HOST_GATHERS
   :test_kind: positive
   :coverage: full

   Three lines split into a list and worked part by part by scripts: the
   reader is given the three results, the last record holds the gathering,
   and five activations are spent. With no line, the step working the parts
   never runs and the reader is given an empty list, two activations spent.

   Catches: a gathering left to the run, which cannot issue identifiers.

.. test_case:: An answer waits for a gathering not yet made
   :id: TEST_SCRIPTED_GATHERING_MADE_BEFORE_THE_ANSWER
   :verifies: CREQ_HOST_GATHERS
   :test_kind: error_path
   :coverage: full

   A person reviews what two parts gave back, and the record is the one kept
   after the last part and before its gathering: the person's answer is taken
   once the gathering is made, and the record after it holds the gathering.

   Catches: an answer refused because its step comes after a gathering not
   yet made.

.. test_case:: A gathering with a source that has nothing left to issue fails its instance
   :id: TEST_SCRIPTED_GATHERING_WITH_AN_EXHAUSTED_SOURCE_FAILS
   :verifies: CREQ_HOST_GATHERS
   :test_kind: error_path
   :coverage: full

   The record kept after the last part, resumed with a source that can issue
   no more: the run ends with that instance failed, and no record written
   after it holds a gathering.

   Catches: a run stopping with nothing outstanding and nothing said.

.. test_case:: Each part is performed by an invoked workflow of its own
   :id: TEST_RUNNER_EACH_PART_INVOKED_APART
   :verifies: CREQ_SCHEDULER_GIVES_EACH_PART, CREQ_RUNNER_GATHERS_BEFORE_THE_AWAITED
   :test_kind: positive
   :coverage: full

   Two parts, each performed by a workflow ending in a person's step: the
   first part's run awaits its person under the first part's number, in a
   record of its own; answered, the second part runs in another, given its
   part alone, and a resume while it waits performs nothing again; answered
   too, the run gives back both answers in the parts' order, joined as the
   list was, and its record holds the gathering.

   Catches: parts of one list sharing an invoked run's record; a part
   performed again on resume.

.. test_case:: A step awaited inside is found once the gathering before it is made
   :id: TEST_RUNNER_AWAITED_INSIDE_AFTER_A_GATHERING_NOT_YET_MADE
   :verifies: CREQ_RUNNER_GATHERS_BEFORE_THE_AWAITED
   :test_kind: error_path
   :coverage: full

   The designated instance, performed by an invoked workflow, reads what an
   instance taken part by part gives back; the record is the one a run
   stopped after the last part and before its gathering leaves. Answered by
   its path, the step inside is found once the gathering is made, and the run
   completes with what the person gave.

   Catches: a step inside named as not awaited because the gathering before
   it was not yet made.

.. test_case:: A workflow taking a list part by part runs through the command line
   :id: TEST_COMMAND_EACH_PART_RUN_END_TO_END
   :verifies: FEAT_EACH_PART_ON_A_PASS, FEAT_EACH_RESULTS_COMPOSED, FEAT_EACH_NOT_A_LIST_REFUSED
   :test_kind: positive
   :coverage: full

   With ``agconflo run`` and no model mapping: three lines give the three
   results in order, four activations spent and one gathering recorded; no
   line gives an empty result and one activation; a step handing on a text
   stops the run with status 5 and says the text has no part. A loop making
   a list one item longer on each pass, each taken part by part, gives the
   results of its third pass, 13 activations spent and three gatherings.

   Catches: what the engine does part by part not reached through the
   command line, a list on a loop's later passes run as the first's.

.. test_case:: A binding naming alternatives taken part by part is a defect
   :id: TEST_WIRING_ALTERNATIVES_TAKEN_PART_BY_PART_UNFIT
   :verifies: CREQ_VALIDATOR_EACH_NOT_OF_ALTERNATIVES
   :test_kind: error_path
   :coverage: full

   One source on each branch of one router, sound as alternatives, the
   binding naming them taken part by part: one defect, the binding unfit,
   naming its instance and parameter. The control: the same alternatives
   taken whole report nothing.

   Catches: a router's input passed on taken part by part through an
   alternative.

.. test_case:: An alternative taken part by part gives its gathering
   :id: TEST_RUN_ALTERNATIVE_TAKEN_PART_BY_PART_GIVES_ITS_GATHERING
   :verifies: CREQ_SCHEDULER_GIVES_WHICHEVER, CREQ_RUN_GATHERS
   :test_kind: positive
   :coverage: partial

   On one branch of a router an instance takes a list part by part; a node
   reads what it gives back or, on the other branch, the router's input. With
   the first branch taken, the node is given the gathering of both parts in
   order, not a part.

   Catches: the merged lookup reading an instance's parts where its readers
   take its gathering.

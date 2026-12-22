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
   :verifies: CREQ_VALIDATOR_EACH_ONCE, CREQ_VALIDATOR_EACH_OF_AN_OUTPUT, CREQ_VALIDATOR_OTHERWISE_FITS
   :test_kind: error_path
   :coverage: full

   One definition holding every misplaced ``each``: an instance taking two
   inputs part by part, one taking a router's input so, one whose binding
   declares a first context, and a router's instance taking its input so.
   Every one is reported at once in the definition's order, the first as one
   defect naming both inputs and no parameter, the others each naming its
   instance and parameter, with the messages a person reads. The same with a
   text read otherwise in place of the first context. The control: one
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

.. test_case:: A binding's failed is read as the type of a failed part beside each alone
   :id: TEST_READER_FAILED_READ
   :verifies: CREQ_READER_READS_FAILED
   :test_kind: error_path
   :coverage: full

   ``failed`` beside ``each = true`` is read as its type, written inline and
   as a table of its own, and a binding taken part by part without it names
   none. Without ``each``, with ``each = false`` and beside a router's
   ``input``, it is refused at the key ``failed``, line and column, before an
   input is asked for; an empty name is refused at its value as no context
   type, and a number as no string. The message reads as a sentence.

   Catches: the key read past; ``failed`` without parts read; an empty or
   non-string name taken; the input asked for first, which names the wrong key.

.. test_case:: A binding's failed is written back beside each
   :id: TEST_WRITER_FAILED_WRITTEN
   :verifies: CREQ_WRITER_WRITES
   :test_kind: positive
   :coverage: partial

   A document whose binding says ``failed`` is written back unchanged byte for
   byte. The type changed, and a new binding gaining one, are each written as a
   table of ``from``, ``each = true`` and ``failed``, comment kept; taken out
   again, the binding keeps ``each`` alone. Each time the document reads back
   as the definition.

   Catches: ``failed`` dropped on the way back, which reads back as a list
   ended by its first failure.

.. test_case:: A failed part said where it cannot be told apart is a defect
   :id: TEST_WIRING_FAILED_CHECKED
   :verifies: CREQ_VALIDATOR_FAILED_TOLD_APART, CREQ_VALIDATOR_EACH_NOT_OF_FAILED
   :test_kind: error_path
   :coverage: full

   One definition holding each misplaced ``failed``: a binding taking nothing
   part by part, one naming its node's own output type, and a list whose
   failed parts are kept taken part by part again beside a step reading it
   whole. The three are reported in the definition's order, each naming its
   instance and parameter, the last its source too, with the messages a person
   reads. The control: a list keeping failed parts read whole, and a list
   keeping none taken part by part again, report nothing.

   Catches: a failure of the output's type passed; ``failed`` without parts
   passed; a list holding failures given part by part to a parameter of one
   type.

.. test_case:: The second of three parts failing is kept in its place, and the run goes on
   :id: TEST_RUN_ITEM_FAILURE_KEPT_IN_ITS_PLACE
   :verifies: CREQ_RUN_TAKES_ITEM_FAILURE
   :test_kind: positive
   :coverage: partial

   Of three parts, the second's failure is reported as the item's: the third
   part is offered and the run completes, six activations spent. What the
   instance gives back holds the first output, then a text of the binding's
   type saying the failure, then the third output. The log holds the failure
   with the item it was given, and no output for it.

   Catches: the run ended at the failure; the failure out of its place; the
   failure held under the output's type; the failed activation not counted.

.. test_case:: A call failing inside a part settles the part
   :id: TEST_RUN_ITEM_FAILURE_SETTLES_ITS_CALL
   :verifies: CREQ_RUN_TAKES_ITEM_FAILURE
   :test_kind: error_path
   :coverage: partial

   The first part calls a node type, and the call's activation fails: its
   failure, reported as the item's, settles the part and the call together.
   The second part is offered next, numbered after the part and its call,
   nothing is left waiting beneath, and the failure is logged with the part's
   activation and the call it was performing.

   Catches: the call settled and the part left outstanding, its script run
   again with a call that is never answered; the call's identifier lost, so a
   resume cannot reach where it failed.

.. test_case:: A call a failed part made is not the next part's
   :id: TEST_RUN_FAILED_ITEM_CALL_NOT_THE_NEXT_PARTS
   :verifies: CREQ_RUN_CALL_OUTPUT_TO_CALLER, CREQ_RUN_TAKES_ITEM_FAILURE
   :test_kind: error_path
   :coverage: partial

   The first part's call is answered, and the part then fails. The second
   part, asking for the output of a call of the same name, is given none: the
   failure ended the first part's activation as an output would have.

   Catches: a part's replayed call answered with what a call of the part
   before it was given, which a model reusing call names across answers
   meets; found by the review of this work, on a probe that failed before the
   lookup stopped at a failure.

.. test_case:: An item's failure reported where no binding takes it is refused, the run as it was
   :id: TEST_RUN_ITEM_FAILURE_REFUSED_WHERE_NO_ITEM_TAKES_IT
   :verifies: CREQ_RUN_TAKES_ITEM_FAILURE
   :test_kind: error_path
   :coverage: full

   Reported with nothing outstanding, refused as such. For an activation of an
   instance taking nothing part by part, and for a part whose binding names no
   failed type, refused naming the instance: the same activation is offered
   again, nothing is held of the report, and a failure reported the run's way
   ends the run naming the instance. With a source that has nothing left to
   issue, refused as such, the part still outstanding. The message reads as a
   sentence.

   Catches: a step's failure swallowed where the workflow said nothing; a
   refused report that leaves the run changed.

.. test_case:: An item's failure is recorded and resumed, never worked again
   :id: TEST_RECORD_ITEM_FAILURE_RECORDED_AND_RESUMED
   :verifies: CREQ_RECORD_HOLDS_ITEM_FAILURES
   :test_kind: positive
   :coverage: partial

   Three items, the second failing, first by itself and then beneath a call.
   The record writes the failure as an event naming its instance, the call
   where there was one, and the failure. Resumed from every record taken
   along the way, at each step and after the failure: an item whose failure
   the record holds is never offered again, one whose failure it does not yet
   hold is worked again, the run holds exactly one failure, and the result is
   an output, the failure and an output, the failure the recorded one itself.

   Catches: the failure left out and the item worked again; a failure beneath
   a call not reached on resume; a record refused as spending disagreeing.

.. test_case:: A recorded failure the run does not take there is refused on resume
   :id: TEST_RECORD_ITEM_FAILURE_OTHERWISE_REFUSED
   :verifies: CREQ_RECORD_HOLDS_ITEM_FAILURES
   :test_kind: error_path
   :coverage: full

   The recorded failure retyped to the output's type, or turned into a
   composition, and the record resumed by a workflow whose binding names no
   failed type: each refused as diverged at report 2, naming the instance, the
   failure taken otherwise. The failure recorded for another item's inputs is
   refused as the inputs differing. The message reads as a sentence.

   Catches: a resume going on past what the workflow would now end on; a
   failure taken for an item it was not.

.. test_case:: A script's error for one item is kept in its place, and ends the run where nothing keeps it
   :id: TEST_SCRIPTED_ITEM_FAILURE_SCRIPTED
   :verifies: CREQ_HOST_TAKES_ITEM_FAILURE
   :test_kind: positive
   :coverage: partial

   Three lines, the item's script raising an error for the second, the
   binding keeping failed items: the run completes, the step reading the list
   given the first result, the error as the script host says it, and the
   third result; the last record holds one failure and five activations, and
   a record holding the failure is handed over before the third item gives
   its output. A script returning an output of another type for the second
   item is kept the same way, the run's refusal in its place. The same run
   with a binding keeping nothing ends at the second item with the script's
   error, as before.

   Catches: a script's error or a refused output taken as the run's; the next
   item never worked; the failure held unrecorded while the next item runs; a
   binding keeping nothing changed by this.

.. test_case:: A step performed elsewhere failing is its item's, unless reported as the run's
   :id: TEST_SCRIPTED_ITEM_FAILURE_SETTLED_ELSEWHERE
   :verifies: CREQ_HOST_TAKES_ITEM_FAILURE, CREQ_HOST_FAILS_ANSWERED_STEP
   :test_kind: error_path
   :coverage: full

   The items performed elsewhere, each settled with three activations spent.
   The second settled as failed: the run goes on to the third, and the record
   handed over holds the failure and both items' spending; the third settled,
   the run completes with the failure's reason in the second place. The
   second settled as failed for the run: the run ends with that failure,
   reported as the run's, and no record is handed over.

   Catches: an invoked workflow failing as an item still ending the run; its
   spending lost; a failure reported as the run's swallowed by the list.

.. test_case:: Which failures are the whole run's is told apart from an activation's own
   :id: TEST_SCRIPTED_RUNS_FAILURES_TOLD_APART
   :verifies: CREQ_HOST_TAKES_ITEM_FAILURE
   :test_kind: error_path
   :coverage: full

   Every kind of failure a script's activation ends with, each asked whether
   it is the run's: the spending limit, an unpriceable call, identifiers run
   out, an exchange refused, a resume diverged and a failure reported for the
   run are; an error raised, the missing route, a return of another shape,
   each limit of the activation's own, an output refused and a failure
   reported elsewhere are not. A failure reported for the run says its reason
   as given.

   Catches: the spending limit taken as an item's and failing every item
   after it; a script's own error taken as the run's, ending a list the
   workflow kept going.

.. test_case:: Invoked runs failing as items are kept and counted, and the spending limit inside one ends the run
   :id: TEST_RUNNER_ITEM_FAILURES_OF_INVOCATIONS
   :verifies: CREQ_RUNNER_RUNS_FAILURE_CROSSES, CREQ_RUNNER_HANDS_ON_THE_BUDGET
   :test_kind: error_path
   :coverage: full

   Two items, each performed by an invoked workflow failing at its second
   step: both failures are kept, the run completes, and each invocation is
   counted with its two activations, the failing one among them, eight in
   all. The same items under a spending limit that the first item's model
   call spends: the second item's invoked run fails on the limit, and the run
   ends naming the step, with the failure reported as the run's; no failure
   is recorded and the model is asked once. The same items under a budget of
   8, leaving the second item's invoked run 1 of the 4 it needs: the run ends
   over its budget of 8, and no failure is recorded.

   Catches: a failed invocation's failing activation left uncounted; the
   spending limit or the budget handed on, met inside an item, swallowed by a
   binding keeping failures.

.. test_case:: A list whose second item fails inside invoked workflows goes on through agconflo run
   :id: TEST_COMMAND_FAILED_ITEMS_RUN_END_TO_END
   :verifies: FEAT_EACH_FAILED_ITEM_KEPT
   :test_kind: positive
   :coverage: full

   Three lines, each checked by an invoked workflow whose script fails for the
   second, the binding keeping failed items as ``unchecked``: the run exits 0
   and writes the first verdict, the second item's failure under its type,
   and the third verdict; eight activations, one failure recorded, a record
   for the third item's invocation; resumed once finished, the same, the
   record unchanged. Invoked from a workflow of one step, the failure comes
   through both, naming ``mid/manifest.toml`` and then
   ``check/manifest.toml``, which ``mid`` names ``../check/manifest.toml``,
   and eleven activations are counted. Without ``failed``, the run ends at
   the second item with exit status 5 and no third invocation.

.. test_case:: A binding's rounds is read beside each alone, as a whole number from 1 up
   :id: TEST_READER_ROUNDS_READ
   :verifies: CREQ_READER_READS_ROUNDS
   :test_kind: error_path
   :coverage: full

   ``rounds = 3`` beside ``each = true`` is read as the most rounds, and a
   binding taken part by part without it has none. Without ``each`` it is
   refused at the key ``rounds``; ``0`` and ``-1`` are refused there as
   below 1, and ``"3"`` as no integer. Both messages read as sentences.

   Catches: rounds read on a binding that takes no list; a cap of 0 or
   below taken; a text taken as a number.

.. test_case:: A binding's rounds is written back beside each, and what the reader refuses is not written
   :id: TEST_WRITER_ROUNDS_WRITTEN
   :verifies: CREQ_WRITER_WRITES_ROUNDS
   :test_kind: positive
   :coverage: full

   A document whose binding says ``rounds = 3`` is written back byte for
   byte. Changed to 5, it is written beside ``each = true`` and reads back as
   the definition; taken out, the binding keeps ``each`` alone. A cap of 0,
   one past the largest number a document holds, and rounds on a binding not
   taken part by part are each refused as one unwritable shape naming the
   instance and parameter, the document left as it was; the message reads as
   a sentence.

   Catches: rounds dropped on the way back, a loop then gone round for ever;
   a document written that its reader refuses; a cap past a document's
   numbers written as another (found by the review of ``PR_159``).

.. test_case:: Rounds off a cycle through their list's source are a defect
   :id: TEST_WIRING_ROUNDS_OFF_A_CYCLE_REPORTED
   :verifies: CREQ_VALIDATOR_ROUNDS_ON_A_CYCLE
   :test_kind: error_path
   :coverage: full

   ``look`` takes ``candidates``' list in rounds of 3. With ``candidates``
   reading ``look`` back, its first context declared, nothing is reported.
   With no way back, ``candidates`` reading its brief alone, one defect names
   ``look`` and ``item``, with the message a person reads; with the way back
   through a router, the same. A way back no first context starts is
   reported as that cycle alone.

   Catches: rounds with no way back let through, a list gone through once;
   rounds through a router taken; the rounds' defect laid over the unstarted
   cycle's.

.. test_case:: Two lists taken in rounds on one cycle are one defect
   :id: TEST_WIRING_ROUNDS_TWICE_ON_A_CYCLE_REPORTED
   :verifies: CREQ_VALIDATOR_ROUNDS_ONCE_ON_A_CYCLE
   :test_kind: error_path
   :coverage: full

   ``look`` takes ``candidates``' list in rounds, ``sift`` takes what
   ``look`` gives back in rounds too, and ``candidates`` reads ``sift`` back:
   one defect names both bindings in the definition's order, its instance the
   first and no parameter, with the message a person reads. The control:
   ``sift`` taking it whole reports nothing.

   Catches: two caps on one cycle let through, the cycle run under one and
   the other's rounds given back one at a time (found by the review of
   ``PR_159``).

.. test_case:: Rounds go round until a round's list is empty, and what reads them is given every round's results once
   :id: TEST_RUN_ROUNDS_UNTIL_A_LIST_IS_EMPTY
   :verifies: CREQ_SCHEDULER_ENDS_THE_ROUNDS, CREQ_SCHEDULER_GIVES_EVERY_ROUND, CREQ_SCHEDULER_READS_ROUNDS_ONCE_ENDED, FEAT_ROUNDS_UNTIL_NOTHING_NEW, FEAT_EACH_RESULTS_COMPOSED
   :test_kind: positive
   :coverage: full

   The measured shape fed back from inside the loop, its cap 5, ``decide``
   reading ``look`` written first and ``baseline``, ordered after ``look``,
   before it: ``candidates`` lists ``a b``, then ``c``, then ``d``, then
   nothing. ``look`` runs once a part over three rounds, each gathered;
   ``candidates`` runs a fourth time and its empty list ends the rounds; then
   ``baseline`` and ``decide`` run once each, ``decide`` given ``look(a)
   look(b) look(c) look(d)``, and the run completes. Written in reverse, the
   same, ``decide`` offered before ``baseline`` and completing the run.

   Catches: a step after the loop run on the first round, or never, as
   measured (``EVD_ROUNDS_NEVER_END``); an order from off the loop kept by
   the first round; a round's results alone given; rounds not ended on an
   empty list.

.. test_case:: Rounds fed back from the step answering after the loop end at their cap
   :id: TEST_RUN_ROUNDS_END_AT_THEIR_CAP
   :verifies: CREQ_SCHEDULER_ENDS_THE_ROUNDS, CREQ_SCHEDULER_READS_ROUNDS_ONCE_ENDED
   :test_kind: positive
   :coverage: full

   The measured shape fed back from ``answer``, which reads ``look``, its
   cap 2, the list step naming one more each time: two rounds, each
   ``candidates``, ``look``, its gathering and ``answer``; then ``decide``,
   given the second answer, and ``candidates`` never a third time. Written in
   reverse, the same.

   Catches: the rounds ended before the cycle's last step has answered the
   last round (found while building); a step of the cycle run past the cap.

.. test_case:: An empty first list is a round, and the next empty one ends the rounds
   :id: TEST_RUN_ROUNDS_WITH_AN_EMPTY_FIRST_LIST
   :verifies: CREQ_SCHEDULER_ENDS_THE_ROUNDS
   :test_kind: error_path
   :coverage: full

   ``candidates`` lists nothing, twice: the first round gathers an empty
   list with no activation of ``look``, the second pass lists nothing new and
   ends the rounds, and ``decide`` is given the empty gathering.

   Catches: an empty first list taken as the end before its round is
   gathered, leaving what reads the rounds nothing to be given.

.. test_case:: A list step listing everything again is ended by the cap
   :id: TEST_RUN_ROUNDS_OF_A_LIST_STEP_LISTING_EVERYTHING_AGAIN
   :verifies: CREQ_SCHEDULER_ENDS_THE_ROUNDS, CREQ_SCHEDULER_GIVES_EVERY_ROUND
   :test_kind: error_path
   :coverage: full

   A list step naming ``a`` every time, the cap 3 and ``decide`` written
   last: ``look`` and ``candidates`` each run three times, and ``decide`` is
   given ``look(a)`` three times over.

   Catches: rounds that never end because a list step lists again what it
   listed; the list step run a fourth time for a round that never comes.

.. test_case:: A failed item in a round is kept in its place among every round's results
   :id: TEST_RUN_ROUNDS_KEEP_A_FAILED_ITEM
   :verifies: CREQ_SCHEDULER_GIVES_EVERY_ROUND, CREQ_RUN_TAKES_ITEM_FAILURE
   :test_kind: error_path
   :coverage: partial

   ``look``'s binding keeps failed items as ``missed``, and ``c`` fails in
   the second round: the rounds go on to an empty list, and ``decide`` is
   given ``look(a) missed``.

   Catches: a failed item ending the rounds, or lost from the results of
   the rounds after its own.

.. test_case:: Every record of a run in rounds resumes where the run was
   :id: TEST_RUN_ROUNDS_RESUMED
   :verifies: CREQ_RECORD_CONTINUES_THE_RUN, CREQ_RECORD_HOLDS_GATHERINGS
   :test_kind: positive
   :coverage: full

   Both measured shapes, a record kept before every step: each resumes and
   offers the step the run took next, the round after the first going on,
   and the last ends completed with the very output the run made, every
   round's results in it.

   Catches: the end of the rounds or the results so far taken from anything
   but the record; a resumed round given its own parts alone.

.. test_case:: A record of rounds the workflow would end elsewhere is refused on resume
   :id: TEST_RUN_ROUNDS_OTHER_THAN_RECORDED_REFUSED
   :verifies: CREQ_RECORD_REFUSES_DIVERGENCE
   :test_kind: error_path
   :coverage: full

   A record of two rounds ended by their cap, resumed where the cap is 1 or
   3: refused at report 5, ``candidates`` recorded where the run offers
   ``decide``, and at report 9, ``decide`` recorded where it offers
   ``candidates``. A record of rounds ended by an empty list resumes under a
   cap of 4 or 9, which it never reached, and ends completed.

   Catches: a resume going on past where the workflow's rounds now end, or
   stopping short of them; a record refused that the changed workflow would
   have made as it is.

.. test_case:: A binding from the rounds declaring its first context gives it, then the rounds' results once
   :id: TEST_RUN_ROUNDS_READ_TWICE_BY_A_BINDING_DECLARING_ITS_FIRST
   :verifies: CREQ_SCHEDULER_READS_ROUNDS_ONCE_ENDED, CREQ_SCHEDULER_GIVES_FIRST
   :test_kind: positive
   :coverage: partial

   ``decide``'s binding from the loop declares its first context, and
   ``out``, the workflow's output, reads ``decide`` and ``look``: ``decide``
   runs first, before the rounds, with that context, then once more after
   them, given every round's results; ``out`` then completes the run with
   ``decide``'s first output.

   Catches: the rounds' results given on every pass after their end, the
   step run until the budget was spent (found by the review of ``PR_159``).

.. test_case:: Both measured loops in rounds run, print and are refused through the command line
   :id: TEST_COMMAND_ROUNDS_RUN_CHECKED_AND_PRINTED
   :verifies: FEAT_ROUNDS_UNTIL_NOTHING_NEW, FEAT_EACH_RESULTS_COMPOSED, CREQ_COMMAND_PRINTS_STRUCTURE
   :test_kind: positive
   :coverage: full

   With ``agconflo run`` and scripts alone, the brief ``a b`` and ``look``
   naming ``c`` for ``a`` and ``b`` and ``d`` for ``c``. Fed back from
   inside the loop, its cap 5: the run exits 0 deciding on all four looks
   in order, ten activations spent and three gatherings recorded, and a
   resume of the finished record gives the same. Fed back from the step
   answering after the loop, its cap 2: the run exits 0 deciding on the
   first three, eight activations and two gatherings. ``check
   --structure`` prints the cap on ``look``'s binding and none on
   ``candidates``'. Rounds without ``each``, of 0, and with no way back
   are each refused by ``check`` with exit 4, nothing printed and the
   message read, and by a run, which writes no record.

   Catches: the engine's parts each right and the binary running a loop
   in rounds for ever, as the measured runs did
   (``EVD_ROUNDS_NEVER_END``); the cap left out of the printout check 2
   compares with the board.

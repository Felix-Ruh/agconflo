========================================================
What a tool gives its workflow to go on from: test cases
========================================================

How each requirement of ``features/results`` and ``components/results`` is
checked.

.. test_case:: Whether a tool's command has to succeed is read from its entry
   :id: TEST_PROJECT_TOOL_RESULTS_READ
   :verifies: CREQ_PROJECT_READS_TOOL_RESULT
   :test_kind: positive
   :coverage: full

   A tool named by its action alone, one saying ``must_succeed = false`` and
   one saying true: read as no, no and yes. A text in its place is refused at
   the key.

   Catches: the key passed over, or read as set wherever it is written.

.. test_case:: What no run could make a tool's step come to is refused at its place
   :id: TEST_PROJECT_TOOL_RESULT_FAULTS_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_TOOL_RESULT_FAULTS, FEAT_TOOL_RESULT_REFUSED
   :test_kind: error_path
   :coverage: full

   Six entries a run can perform read: a fixed command with no endings, with
   two, and that has to succeed; a tool by its action alone; and ``false``
   beside endings and without a command. Seven are refused, each message
   read as a sentence and each at its place: a success asked of a run tool
   and of a read tool fixing no command, and beside endings, at the value;
   endings on a run tool fixing no command and on a read tool, and one and
   three on a fixed command, where the tool is named.

   Catches: a gate no run can end let through; ``must_succeed = false``
   taken for true.

.. test_case:: A stopped command is told from one that ended with the same status
   :id: TEST_SANDBOX_STOPPED_COMMAND_TOLD
   :verifies: CREQ_SANDBOX_TELLS_A_STOPPED_COMMAND, CREQ_SANDBOX_TIME_LIMIT
   :test_kind: error_path
   :coverage: full

   In two images, one with busybox's ``sh`` and ``timeout`` and one with
   dash and coreutils', under a limit of two seconds. Told as ended, with
   what they printed and their status: a command exiting 0, 3 and 137, one
   leaving a process behind, one ending itself by a signal, and one writing
   the wrapper's own line. Told as stopped at the limit, naming it: one that
   writes that line on every descriptor it could try and sleeps past the
   limit, and one spinning with its signals trapped. Told as stopped
   otherwise: one that kills every process of its user.

   Catches: 137 read as the time limit; a command able to say it ended.

.. test_case:: What was not kept of a command's output is told beside it
   :id: TEST_SANDBOX_LOST_OUTPUT_TOLD
   :verifies: CREQ_SANDBOX_TELLS_LOST_OUTPUT
   :test_kind: error_path
   :coverage: full

   Under a limit of 100 bytes: nothing told for 0, 1, 99 and 100 bytes, nor
   for a command printing the very line a cut leaves; told for 101 and 5000,
   naming the limit, and for one removing the file its output is kept in.
   ``/tmp`` filled is told by the command filling it and by the next one,
   until it is emptied.

   Catches: a cut told where none was; the sandbox's own line looked for in
   the output.

.. test_case:: A step is settled by its command's exit status
   :id: TEST_ANSWERS_SETTLED_BY_THE_EXIT_STATUS
   :verifies: CREQ_RUNNER_ENDS_A_TOOLS_STEP, CREQ_RUNNER_FAILS_A_TOOL_THAT_HAD_TO_SUCCEED, CREQ_RUNNER_GIVES_ONLY_WHAT_WAS_PRINTED
   :test_kind: property
   :coverage: partial

   For any status and output of a command that ended: at the first of two
   endings for 0 and at the second for any other, the output what any run
   step's is; where it has to succeed, what was printed as one text for 0
   and a failure naming the status and ending in what was printed for any
   other; and any run step's output where neither is said.

   Catches: a negative status, or one above 1, taken otherwise than 1.

.. test_case:: A command that gave no answer fails the step whatever its status
   :id: TEST_ANSWERS_NO_ANSWER_FAILS_THE_STEP
   :verifies: CREQ_RUNNER_FAILS_A_STEP_WITHOUT_AN_ANSWER
   :test_kind: error_path
   :coverage: full

   A command that never ran and one stopped, with status 0 and with 137:
   failed for a tool with endings and for one that has to succeed, saying
   which and what was printed; answered as before for a tool that says
   neither.

   Catches: a stopped command's status read before what stopped it.

.. test_case:: A failure gives the last of what its command printed
   :id: TEST_ANSWERS_FAILURE_GIVES_THE_LAST_PRINTED
   :verifies: CREQ_RUNNER_FAILS_A_TOOL_THAT_HAD_TO_SUCCEED
   :test_kind: error_path
   :coverage: full

   Nothing printed, and white space alone, said to be nothing; line ends at
   the end left out; 2000 characters of two bytes each given whole, and one
   more cut away at the start with the failure saying so.

   Catches: the start kept and the end cut; bytes counted for characters.

.. test_case:: A step the caller performed ends at the ending named or fails
   :id: TEST_SCRIPTED_SUPPLIED_STEP_ENDS_OR_FAILS
   :verifies: CREQ_HOST_TAKES_THE_ENDING_SUPPLIED, CREQ_HOST_FAILS_ANSWERED_STEP
   :test_kind: error_path
   :coverage: full

   A step supplied with a status line and an output at each of its node
   type's two endings ends the run where that ending leads, and resumes to
   the same end. An ending its node type lacks, and none, fail it with the
   run's refusal; a failure ends the run with the reason as given, or is the
   pass's result where the instance keeps it; no record is handed over after
   a failure that ends the run.

   Catches: the ending dropped on the way to the run; a failure supplied
   taken for the whole run's.

.. test_case:: A tool's step ends where its command's status leads, and resumes there
   :id: TEST_RUNNER_TOOL_ENDS_BY_ITS_COMMAND
   :verifies: CREQ_RUNNER_ENDS_A_TOOLS_STEP, CREQ_RUNNER_FAILS_A_STEP_WITHOUT_AN_ANSWER, FEAT_TOOL_STEP_ENDS_BY_ITS_COMMAND, FEAT_TOOL_WITHOUT_AN_ANSWER_FAILS
   :test_kind: positive
   :coverage: full

   A gate the check finds nothing against, its command coming to 0, 1, 101
   and 137: the run ends past the first ending or passes the second on, with
   the status and the output in what the next step reads, and a resume of
   each record ends there again with nothing run. Stopped halfway it fails
   the step, and a resume performs it again; handed a NUL character nothing
   is run and the step fails saying so.

   Catches: a gate whose failure is only a line of text; a stopped command
   ending a step for good.

.. test_case:: A loop goes round on a tool's second ending and a list stops there
   :id: TEST_RUNNER_TOOL_ENDS_A_LOOP_AND_A_LIST
   :verifies: CREQ_RUNNER_ENDS_A_TOOLS_STEP, FEAT_TOOL_STEP_ENDS_BY_ITS_COMMAND
   :test_kind: positive
   :coverage: partial

   A gate's second ending read back by the edit before it: exiting 3, 1 and
   then 0 it is run three times, each later edit given what the gate said,
   and the run goes on from the third. A gate run for each of three items:
   every command passing, the items are gathered at the first ending; the
   second failing, the third is not run and the run ends at the second, but
   where the binding has the list go on there, all three are run and one step
   reads the failed apart from the passed.

   Catches: a tool's ending given to the run in a way its readers do not
   see.

.. test_case:: Text for a gate inside an invoked workflow is refused by its path
   :id: TEST_RUNNER_TEXT_REFUSED_FOR_AN_INVOKED_COMMAND
   :verifies: CREQ_RUNNER_REFUSES_TEXT_FOR_A_COMMAND, CREQ_RUNNER_INVOKED_STEP_AWAITED
   :test_kind: error_path
   :coverage: partial

   A gate one workflow down, left awaiting by the engine's failure and
   answered by its path with text: refused naming the path and the tool, and
   a resume performs it, both of its endings read by one step.

   Catches: the refusal made for the run's own steps alone.

.. test_case:: A tool that had to succeed fails its step, or its pass where that is kept
   :id: TEST_RUNNER_TOOL_THAT_HAD_TO_SUCCEED
   :verifies: CREQ_RUNNER_FAILS_A_TOOL_THAT_HAD_TO_SUCCEED, CREQ_RUNNER_GIVES_ONLY_WHAT_WAS_PRINTED, FEAT_TOOL_HAD_TO_SUCCEED
   :test_kind: error_path
   :coverage: full

   A push that succeeds gives the next step what it printed with no status
   line; one exiting 128 fails the run at
   that step naming the status and what was printed, and one stopped fails
   it for that. Kept by ``failed`` on its instance, each failure is read by
   the step taking it. The container engine's failure leaves the step
   awaiting, kept or not.

   Catches: the steps after a failed push run on its error; an engine out of
   reach kept as the command's failure.

.. test_case:: A model's call is told the status whatever the tool says of its step
   :id: TEST_RUNNER_MODELS_CALL_ANSWERED_AS_ANY
   :verifies: CREQ_RUNNER_ANSWERS_A_MODELS_CALL_AS_ANY
   :test_kind: positive
   :coverage: full

   A model calls a tool that has to succeed, and one whose node type
   declares two endings, twice each: a command exiting 2 and one stopped.
   Each time it is sent the status line and what was printed, and it goes
   on to its answer. A call the container engine could not perform takes a
   person's text, as any tool's does.

   Catches: a model's step failed by a search that found nothing; a call
   refused a text as a step with endings is.

.. test_case:: Text for a step that ends by its command is refused, and a resume performs it
   :id: TEST_RUNNER_TEXT_REFUSED_FOR_A_COMMAND
   :verifies: CREQ_RUNNER_REFUSES_TEXT_FOR_A_COMMAND
   :test_kind: error_path
   :coverage: full

   A gate left awaiting by the engine's failure and answered with text:
   refused saying what to do, its record as it was; another step named is
   refused as before; a resume performs the gate and the run ends. A tool
   that only has to succeed takes the text as any tool's step does.

   Catches: a run failed by a person following the advice to answer the
   step.

.. test_case:: What separates the items of a list is read, and implies a success
   :id: TEST_PROJECT_TOOL_LIST_READ
   :verifies: CREQ_PROJECT_READS_TOOL_LIST
   :test_kind: error_path
   :coverage: full

   A tool named by its action alone prints none; one with a line end and one
   with a separator of its own, with and without ``must_succeed``, have it as
   written and have to succeed. An empty text and a boolean in its place are
   refused at the value, each message read as a sentence.

   Catches: a list read whose command need not succeed.

.. test_case:: A list its tool cannot give is refused at the list
   :id: TEST_PROJECT_TOOL_LIST_FAULTS_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_LIST_FAULTS, FEAT_TOOL_RESULT_REFUSED
   :test_kind: error_path
   :coverage: full

   On a run tool fixing no command, beside two endings, and beside
   ``must_succeed = false``: each refused at the separator, the message read
   as a sentence.

   Catches: a list whose author said its command need not succeed read
   anyway.

.. test_case:: A list's errors are kept from what it prints
   :id: TEST_PERFORMER_ERRORS_KEPT_APART
   :verifies: CREQ_PERFORMER_KEEPS_ERRORS_APART
   :test_kind: error_path
   :coverage: full

   In a container: a command printing around a warning, handed an argument of
   quotes and shell, gives what it printed alone, and with its errors not
   apart the warning too. One exiting 4 gives what it printed and then its
   error, one that names no program 127 and the shell's word. A process left
   behind does not hold the step, and nothing but the step's own files is in
   ``/tmp``.

   Catches: an argument read as shell on its way through the second shell; a
   step waiting for a process that holds standard error.

.. test_case:: Printed items come back exactly
   :id: TEST_ANSWERS_PRINTED_ITEMS_COME_BACK
   :verifies: CREQ_RUNNER_GIVES_THE_ITEMS_PRINTED
   :test_kind: property
   :coverage: partial

   Any items not blank, printed with a line end, a NUL character, a line of
   dashes, a comma or a bar between them, come back in order and unchanged,
   joined by that separator, whether nothing, a line end or the separator
   follows the last.

   Catches: a separator of several characters taken for its first; a last
   item keeping the line end that ends the printing.

.. test_case:: Blank pieces are no items
   :id: TEST_ANSWERS_BLANK_PIECES_ARE_NO_ITEMS
   :verifies: CREQ_RUNNER_GIVES_THE_ITEMS_PRINTED
   :test_kind: error_path
   :coverage: full

   Nothing printed, a line end or several, and lines of white space alone are
   an empty list; blank lines between items are none, an item's own spaces
   kept. With a separator of its own, an item keeps its line ends but for one
   at the very end.

   Catches: a step run on nothing for ``echo "$found"`` with nothing found.

.. test_case:: A list not kept whole fails the step
   :id: TEST_ANSWERS_LIST_NOT_WHOLE_FAILS_THE_STEP
   :verifies: CREQ_RUNNER_FAILS_A_LIST_NOT_WHOLE, CREQ_RUNNER_FAILS_A_STEP_WITHOUT_AN_ANSWER
   :test_kind: error_path
   :coverage: full

   A list cut by the limit fails naming why, and one whose command failed
   too by its status; a tool that only had to succeed gives the cut text as
   before. A list's command that never ran or was stopped fails the step.

   Catches: a cut's own line run as an item.

.. test_case:: A step runs once for each item a tool printed
   :id: TEST_RUNNER_PRINTED_LIST_GONE_THROUGH
   :verifies: CREQ_RUNNER_GIVES_THE_ITEMS_PRINTED, CREQ_RUNNER_FAILS_A_LIST_NOT_WHOLE, FEAT_TOOL_LIST_GIVEN, FEAT_TOOL_LIST_NOT_WHOLE_FAILS
   :test_kind: positive
   :coverage: full

   A list of many with a blank line, of one, of none and of items of two
   lines each: the reader runs once for each and its results are gathered,
   joined as printed; the finished run resumes to the same with no command
   run. A command failing, stopped, or cut fails the step at the tool, and
   nothing after it runs.

   Catches: a tool's list the engine does not take as one.

.. test_case:: A model's call sees a list as printed, and a text cannot stand for one
   :id: TEST_RUNNER_LIST_ANSWERED_FOR_A_MODEL_AND_NOT_BY_HAND
   :verifies: CREQ_RUNNER_ANSWERS_A_MODELS_CALL_AS_ANY, CREQ_RUNNER_REFUSES_TEXT_FOR_A_LIST
   :test_kind: error_path
   :coverage: full

   The step left awaiting by the engine's failure refuses a text. Called by
   a model, the command is run as it is, and the model is sent its status
   and all it printed.

   Catches: a run failed by a person's text; a model unable to tell nothing
   found from a failure.

.. test_case:: Parts of a tool that prints no list are refused before a run
   :id: TEST_RUNNER_PARTS_OF_NO_LIST_REFUSED
   :verifies: CREQ_RUNNER_REFUSES_PARTS_OF_NO_LIST, FEAT_TOOL_RESULT_REFUSED
   :test_kind: error_path
   :coverage: full

   A tool with no list and one that only has to succeed, each read part by
   part: ``check`` names the instance, the parameter and the tool, saying what
   to write, and a run is refused the same with nothing run and no record.
   A tool run once for each part of another's list is read part by part
   itself, and the check finds nothing against it.

   Catches: a step run on ``exit status 0``; the gathered results of a tool
   refused as no list.

.. test_case:: What a script calls is read apart from its model's calls
   :id: TEST_READER_USES_READ_IN_ORDER
   :verifies: CREQ_READER_READS_USES
   :test_kind: error_path
   :coverage: full

   Four names, one twice and one nothing declares, in the order written,
   beside a model's one; none without the key. A text and a number among the
   names are refused where written.

   Catches: the two lists read into one.

.. test_case:: What a script calls is written back
   :id: TEST_WRITER_USES_WRITTEN
   :verifies: CREQ_WRITER_WRITES_USES
   :test_kind: positive
   :coverage: full

   A list over two lines with a comment is written back byte for byte; one
   name taken out keeps the comment and the calls beside it; none left takes
   the key alone, and a new instance carries its own and reads back.

   Catches: a definition written that its scripts can no longer run.

.. test_case:: What a script calls has to give something back
   :id: TEST_WIRING_USES_RESOLVED
   :verifies: CREQ_VALIDATOR_USE_RESOLVES, FEAT_SCRIPT_CALL_WIRING_CHECKED
   :test_kind: error_path
   :coverage: full

   A type with endings whose name no provider would take, named twice, is no
   defect. A name nothing declares, written twice, and a router's are one
   defect each, naming the instance and the node type and read as sentences.

   Catches: a model's rules asked of a script's calls.

.. test_case:: A script's call is offered next and its output stays with its step
   :id: TEST_RUN_SCRIPTS_CALL_OFFERED_AND_GIVEN_BACK
   :verifies: CREQ_RUN_SCRIPT_CALL_OFFERED, CREQ_RUN_SCRIPT_CALL_GIVEN_BACK
   :test_kind: positive
   :coverage: full

   Two calls of one step, the second to a type with two endings: each offered
   next for that step, told as the script's, counted, its inputs in the order
   declared. An ending where none is declared and none where two are leave
   the call outstanding. Given back to the step in order, with the ending;
   the first is taken as the step's own output and read by the step after it,
   from which the second is refused.

   Catches: a call's ending dropped; what a call gave credited to a later
   step.

.. test_case:: A script calls only what its instance names for it
   :id: TEST_RUN_CALL_NOT_USED_IS_REFUSED
   :verifies: CREQ_RUN_REFUSES_CALL_NOT_USED, CREQ_RUN_CALL_OUTPUT_TO_CALLER, CREQ_RUN_REFUSES_UNDECLARED_CALL
   :test_kind: error_path
   :coverage: full

   What a model may call is refused to the script and the reverse, a call
   without its input and one from within a call are refused, and nothing is
   spent. A model naming its call as the script's was named is given its own
   output, and the script's stays the script's.

   Catches: the two lists checked as one; an output looked up by a name two
   calls share.

.. test_case:: A call that fails fails the step that made it, its earlier calls kept
   :id: TEST_RUN_FAILED_SCRIPTS_CALL_FAILS_ITS_STEP
   :verifies: CREQ_RUN_SCRIPT_CALL_GIVEN_BACK, CREQ_RUN_TAKES_PASS_FAILURE, CREQ_RECORD_HOLDS_SCRIPT_CALLS
   :test_kind: error_path
   :coverage: partial

   The second of two calls fails where the step keeps its failure: the step
   after it reads the failure, and the record holds both calls and resumes to
   the same text.

   Catches: the first call's output held by nothing once the step fails.

.. test_case:: What a script calls is given the globals it reads
   :id: TEST_RUN_SCRIPTS_CALL_GIVEN_ITS_GLOBALS
   :verifies: CREQ_SCHEDULER_WAITS_FOR_USED_GLOBALS, CREQ_RUN_GIVES_CALLED_GLOBALS, CREQ_VALIDATOR_GLOBAL_SUPPLIED
   :test_kind: positive
   :coverage: full

   A step whose script may call a gate reading one global of each source: no
   defect, a run not given its own refused naming the step, and the step,
   written first, offered after the supplier and given neither. The call is
   given both after its own input, holds that input alone in the record, and
   the record resumes to the same text.

   Catches: a run stopped by a script's call for a global it does not hold.

.. test_case:: A script's calls are recorded as its own and resumed from every record
   :id: TEST_RECORD_SCRIPT_CALLS_KEPT
   :verifies: CREQ_RECORD_HOLDS_SCRIPT_CALLS, CREQ_RECORD_REFUSES_UNDECLARED_CALL
   :test_kind: positive
   :coverage: full

   Two calls around two exchanges with a model, the second call's output the
   step's own: resumed from each of the ten records, the run is written again
   as the same text, a call not performed is offered again, and what was
   given back is there with its ending. Refused: the workflow no longer
   naming the node type, an ending it lacks, and a call that says it is made
   within another.

   Catches: a call resumed as a model's; one performed counted again.

.. test_case:: A script's calls are performed around its model's and resumed from every record
   :id: TEST_SCRIPTED_SCRIPT_CALLS_PERFORMED
   :verifies: CREQ_HOST_PERFORMS_SCRIPT_CALLS, CREQ_HOST_SCRIPT_CALL_FROM_RECORD, CREQ_HOST_LISTS_ITS_USES, FEAT_SCRIPT_CALL_PERFORMED
   :test_kind: positive
   :coverage: full

   Two calls, a question to a model, and two more, given texts and contexts,
   to a type with endings and one without: each gives back its output, the
   ending where there is one and nothing after it where there is none.
   ``host.uses`` lists each name once, and the model is offered none of them.
   Resumed from each of its seven records the run comes to the same, the
   model asked again only where its answer was not recorded.

   Catches: a script's tools offered to its model; the calls after a model's
   answer taken for those before it.

.. test_case:: What a call gave can be the step's own output, its ending or a route
   :id: TEST_SCRIPTED_SCRIPT_GIVES_BACK_WHAT_A_CALL_GAVE
   :verifies: CREQ_HOST_PERFORMS_SCRIPT_CALLS, CREQ_RUN_SCRIPT_CALL_GIVEN_BACK, CREQ_HOST_TAKES_THE_ENDING_RETURNED
   :test_kind: positive
   :coverage: partial

   ``return host.call(...)`` completes a step with the call's output, and in a
   step whose own type declares the endings passes on the one reached; a
   router's script routes by a call's ending.

   Catches: the output refused as one the run holds; a nil returned after
   it.

.. test_case:: A call a script may not make or does not fill names the fault
   :id: TEST_SCRIPTED_SCRIPT_CALL_REFUSED
   :verifies: CREQ_HOST_REFUSES_SCRIPT_CALL, FEAT_SCRIPT_CALL_REFUSED
   :test_kind: error_path
   :coverage: full

   A node type only the model may call, one nothing declares, two unknown
   parameters, positions in place of names, one parameter and both left out,
   a number, a table, and a context of another type: each fails the step at
   the line of the call, naming the node type and the fault, with nothing
   performed. A text fills a parameter of any type. A called node type's
   script is told that it calls nothing in turn, its own ``host.uses`` empty.

   Catches: a number taken for a text; the unknown parameter named by the
   order of a table.

.. test_case:: What a script calls has to be performed by somebody
   :id: TEST_SCRIPTED_USED_TYPE_WITHOUT_A_SCRIPT_REFUSED
   :verifies: CREQ_BEHAVIOURS_REFUSE_MISSING, FEAT_SCRIPT_CALL_WIRING_CHECKED
   :test_kind: error_path
   :coverage: partial

   Of two node types a script calls, one its caller performs and one with no
   script: the run is refused before it starts for the second.

   Catches: a missing script found once the call is made.

.. test_case:: Another call than the recorded one fails the run
   :id: TEST_SCRIPTED_ANOTHER_CALL_ON_RESUME_FAILS_THE_RUN
   :verifies: CREQ_HOST_SCRIPT_CALL_FROM_RECORD, CREQ_HOST_PERFORMS_SCRIPT_CALLS, CREQ_HOST_FAILS_ANSWERED_STEP
   :test_kind: error_path
   :coverage: full

   A run awaiting its script's first call, performed by its caller, whose
   instance keeps its failures. Answered with the script as it was, it goes
   on to the second call. With another text, another context's content or
   another node type the run fails as diverged, naming which call, and
   nothing keeps it. The second call failing is the step's failure, which the
   instance keeps with both calls recorded, and the record resumes to it.

   Catches: an output given back for another question; a divergence kept as
   the step's failure.

.. test_case:: A failing call fails its step, and a resume makes it alone again
   :id: TEST_SCRIPTED_FAILING_CALL_FAILS_THE_STEP_THAT_MADE_IT
   :verifies: CREQ_HOST_PERFORMS_SCRIPT_CALLS, FEAT_SCRIPT_CALL_PERFORMED
   :test_kind: error_path
   :coverage: partial

   The second of two calls to a script that raises an error: the step fails
   with that error, the script not going on, and the first call's output is
   recorded. Resumed with the script mended, the first is not run again.

   Catches: a script handed a failure as if it were an output.

.. test_case:: A run interrupted inside a script's call goes on inside it
   :id: TEST_SCRIPTED_INTERRUPTED_INSIDE_A_SCRIPT_CALL
   :verifies: CREQ_HOST_SCRIPT_CALL_FROM_RECORD, CREQ_HOST_ANSWERS_FROM_RECORD, CREQ_RECORD_HOLDS_SCRIPT_CALLS
   :test_kind: positive
   :coverage: partial

   The node type a script calls asks a model twice, and the script once
   after it: resumed from every record the run comes to the same, and no
   answer a record holds is asked for again, whichever of the two asked.

   Catches: the answers of a call's activation given to the one that made
   it.

.. test_case:: A model's call takes the output of a node type with endings alone
   :id: TEST_SCRIPTED_MODELS_CALL_REACHES_NO_ENDING
   :verifies: CREQ_HOST_TAKES_THE_ENDING_RETURNED, CREQ_RUN_CALL_OUTPUT_TO_CALLER
   :test_kind: error_path
   :coverage: partial

   A model calls a node type with endings, performed by its script and by the
   caller, as a workflow it invokes would be: it is sent the output and goes
   on to its answer.

   Catches: the model's step failed for a script returning two values, or for
   an ending the run takes from no call.

.. test_case:: A script calling without end is stopped by its run's budget or its instructions
   :id: TEST_SCRIPTED_SCRIPT_CALLS_BOUNDED
   :verifies: CREQ_HOST_INSTRUCTION_LIMIT, CREQ_RUN_SCRIPT_CALL_OFFERED, CREQ_RUN_STOPS_AT_BUDGET
   :test_kind: error_path
   :coverage: partial

   Under a budget of ten the step makes nine calls and the run stops over
   its budget; under none it is stopped by its instruction limit, more than
   ten calls in.

   Catches: a script's calls counted as nothing.

.. test_case:: A script works by tools, and resumes from every one without running it again
   :id: TEST_RUNNER_SCRIPT_CALLS_TOOLS_AND_RESUMES_FROM_EVERY_RECORD
   :verifies: CREQ_RUNNER_SETTLES_A_SCRIPTS_CALL_AS_A_STEP, CREQ_HOST_SCRIPT_CALL_FROM_RECORD, FEAT_SCRIPT_CALL_PERFORMED
   :test_kind: positive
   :coverage: full

   A step searching, gating each of three things found, committing what
   passed and pushing it, the push in a container holding a secret no other
   command sees. Stopped by the engine before each of its six commands and
   resumed, it comes to the same, each command run once over the two.

   Catches: a list or an ending lost to a script; a commit made twice.

.. test_case:: A tool failing under a script fails its step
   :id: TEST_RUNNER_FAILED_CALL_OF_A_TOOL_FAILS_THE_STEP
   :verifies: CREQ_RUNNER_SETTLES_A_SCRIPTS_CALL_AS_A_STEP, CREQ_RUNNER_REFUSES_TEXT_FOR_A_LIST
   :test_kind: error_path
   :coverage: full

   The search, the commit and the push failing in turn: the step fails naming
   the tool, its status and what it printed, nothing after it runs, and a
   resume goes on from that command. A gate failing is an answer the script
   reads. A call to a list's tool the engine left awaiting refuses a text.

   Catches: a script pushing after a commit that failed.

.. test_case:: A secret's tool is a script's to call and no model's
   :id: TEST_RUNNER_SECRET_TOOL_CALLED_BY_A_SCRIPT_AND_OFFERED_TO_NO_MODEL
   :verifies: CREQ_RUNNER_REFUSES_CALLED_SECRET, CREQ_RUNNER_DROPS_UNPROVIDED_USES, CREQ_HOST_LISTS_ITS_USES, CREQ_HOST_OFFERS_DECLARED
   :test_kind: error_path
   :coverage: full

   A step asks its model, which is offered one tool, and pushes what it
   answered with a tool holding a secret: the check finds nothing, and what
   the model is sent names the push nowhere. A tool offered only where a
   setting is set is in ``host.uses`` where it is and not where it is empty.
   Named under both lists, the push is refused as a model's.

   Catches: a credential's tool in a request.

.. test_case:: A script calls a workflow and goes on by its ending
   :id: TEST_RUNNER_SCRIPT_CALLS_AN_INVOKED_WORKFLOW
   :verifies: CREQ_RUNNER_SETTLES_A_SCRIPTS_CALL_AS_A_STEP, CREQ_RUNNER_PASSES_THE_INVOKED_ENDING, CREQ_RUNNER_INVOKED_RECORD
   :test_kind: positive
   :coverage: partial

   Three calls to a workflow ending in two ways: the script is given each
   result with its ending, each run has a record of its own, and a resume
   comes to the same. A run that fails fails the step saying how it ended.

   Catches: two calls of one step sharing a record.

.. test_case:: A tool and a workflow a script calls are handed their globals
   :id: TEST_RUNNER_GLOBALS_GIVEN_TO_WHAT_A_SCRIPT_CALLS
   :verifies: CREQ_SCHEDULER_WAITS_FOR_USED_GLOBALS, CREQ_RUNNER_WITHHELD_CALLS_COUNTED, CREQ_RUNNER_HANDS_ON_GLOBALS, CREQ_RUNNER_DROPS_UNPROVIDED_USES
   :test_kind: positive
   :coverage: full

   A script calls a tool and a workflow that read one global, and may call a
   tool this run does not provide that alone reads another. A run given the
   first only is refused naming the step; given both, the command is handed
   the text after its own argument, the workflow's step reads it, and a
   resume comes to the same with nothing run.

   Catches: what a run has to be given turning on its grants; an invoked
   workflow started without its global.

.. test_case:: A person a script would call is refused where the person is named
   :id: TEST_PROJECT_PERSON_USED_BY_A_SCRIPT_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_PERSON_USED, FEAT_SCRIPT_CALL_WIRING_CHECKED
   :test_kind: error_path
   :coverage: full

   A tool, a scripted type and a name nothing declares read; a person's is
   refused at its name in the manifest, naming the instance, the message read
   as a sentence.

   Catches: a script held for hours by a call.

.. test_case:: Through the binary a script calls tools
   :id: TEST_COMMAND_SCRIPT_CALLS_END_TO_END
   :verifies: FEAT_SCRIPT_CALL_PERFORMED, FEAT_SCRIPT_CALL_REFUSED, FEAT_SCRIPT_CALL_WIRING_CHECKED, CREQ_COMMAND_PRINTS_STRUCTURE
   :test_kind: positive
   :coverage: full

   With ``agconflo run`` and containers: a step searches a folder, gates each
   file found, one with a blank in its name, and signs the outcome with a
   tool holding a secret, whose content the record does not hold; a resume
   runs no command again. A search that finds nothing fails the step; a tool
   its instance does not name fails it naming the call. ``check
   --structure`` prints ``uses``, and ``check`` refuses a misspelt name and a
   person's.

   Catches: a command run twice where a real folder shows it.

.. test_case:: Through the binary a printed list is gone through item by item
   :id: TEST_COMMAND_PRINTED_LIST_END_TO_END
   :verifies: FEAT_TOOL_LIST_GIVEN, FEAT_TOOL_LIST_NOT_WHOLE_FAILS, FEAT_TOOL_RESULT_REFUSED, CREQ_COMMAND_PRINTS_STRUCTURE
   :test_kind: positive
   :coverage: full

   With ``agconflo run`` and a container: four lines, one blank, around a
   warning are three items; one without a line end is one; an ``echo`` of
   nothing and a search that found nothing, its status 1 let through, are
   none. One exiting 2 exits 5 with what it wrote to standard error, and one
   printing more than the grants let a step give back exits 5 saying so.
   ``check --structure`` prints the separator; with no ``list`` in the entry
   ``check`` and ``run`` exit 4 naming the reader.

   Catches: a warning run as an item where a real command writes one.

.. test_case:: Through the binary a tool's step comes out by its command
   :id: TEST_COMMAND_TOOL_RESULTS_END_TO_END
   :verifies: FEAT_TOOL_STEP_ENDS_BY_ITS_COMMAND, FEAT_TOOL_HAD_TO_SUCCEED, FEAT_TOOL_WITHOUT_AN_ANSWER_FAILS, FEAT_TOOL_RESULT_REFUSED, FEAT_TOOL_STATUS_APART, CREQ_COMMAND_PRINTS_STRUCTURE
   :test_kind: positive
   :coverage: full

   With ``agconflo run`` and a container: a gate whose command exits 0, 3
   and 137 ends its run at the ending each leads to, with status 0; one
   sleeping past a limit of three seconds exits 5 naming the limit. One that
   has to succeed goes on where it does, given what was printed alone, and
   exits 5 where its command exits 128, with what that wrote to standard
   error. ``check --structure`` prints the gate's endings and whether its
   tool has to succeed. A tool saying both exits 4 from ``check`` and from
   ``run``, which leaves no record.

   Catches: the two kinds of 137 taken for one where a real container gives
   them.

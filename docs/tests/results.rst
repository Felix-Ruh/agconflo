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
   second failing, the third is not run and the run ends at the second.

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

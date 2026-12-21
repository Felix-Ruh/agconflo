==========================================================
Components of what a tool gives its workflow to go on from
==========================================================

What each component does for a tool's step to come out by its command
(``ARCH_TOOL_RESULTS``).

.. comp_req:: Whether a tool's command has to succeed is read from its entry
   :id: CREQ_PROJECT_READS_TOOL_RESULT
   :derived_from: FEAT_TOOL_HAD_TO_SUCCEED
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: event
   :statement: When a manifest is read, Project reader shall give for each tool whether its entry says that its command has to succeed, no where it says nothing.

   Failure modes:

   - **The key passed over**, a failed push going on as before.

.. comp_req:: What separates the items of the list a tool prints is read from its entry
   :id: CREQ_PROJECT_READS_TOOL_LIST
   :derived_from: FEAT_TOOL_LIST_GIVEN
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: event
   :statement: When a manifest is read, Project reader shall give for each tool the separator its entry names under list and that its command then has to succeed, none where it names none, and refuse an empty one.

   Failure modes:

   - **An empty separator read**, which separates nothing.
   - **A list whose command need not succeed**, an error's text its item.

.. comp_req:: A list no run could make a tool's step give is refused with the manifest
   :id: CREQ_PROJECT_REFUSES_LIST_FAULTS
   :derived_from: FEAT_TOOL_RESULT_REFUSED
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: unwanted
   :statement: If a tool's entry names a list and fixes no command or says that its command need not succeed or its node type declares endings, then Project reader shall refuse the manifest at the list naming the tool and which.

   Failure modes:

   - **A list read of a command a step hands over**, which may print
     anything.
   - **must_succeed = false passed over**, its author expecting the items of
     a failed command.

.. comp_req:: What no run could make a tool's step come to is refused with the manifest
   :id: CREQ_PROJECT_REFUSES_TOOL_RESULT_FAULTS
   :derived_from: FEAT_TOOL_RESULT_REFUSED
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: unwanted
   :statement: If a tool has to succeed and fixes no command or its node type declares endings or a tool's node type declares endings its command cannot end at, then Project reader shall refuse the manifest naming the tool and which.

   At ``must_succeed`` where the entry says it, and where the tool is named
   for what its node type declares: endings on a read, a write or a run tool
   fixing no command, and other than two on one that fixes it
   (``DEC_TOOL_ENDS_BY_EXIT_STATUS``).

   Failure modes:

   - **Endings on a tool that can reach none let through**, the run failing
     at that step (``EVD_TOOL_RESULTS_NOT_GONE_ON_FROM``).
   - **A third ending let through**, what reads it never run.
   - **must_succeed = false refused beside endings**, though it asks nothing.

.. comp_req:: A command stopped before its end is told from one that ended
   :id: CREQ_SANDBOX_TELLS_A_STOPPED_COMMAND
   :derived_from: FEAT_TOOL_WITHOUT_AN_ANSWER_FAILS
   :allocated_to: COMP_SANDBOX
   :ears_pattern: unwanted
   :statement: If a step's command was stopped before it came to its end, then Sandbox shall say so beside its status and what it printed.

   ``DEC_COMMAND_END_TOLD``. Stopped at the grants' time limit, or by a
   signal of its own that ended its wrapper too. A command ended by a signal
   to itself alone, as one killed for its memory is, came to its end with
   that status.

   Failure modes:

   - **Every status 137 taken for the time limit.**
   - **A command that wrote the wrapper's line itself** taken for one that
     ended.
   - **A command that ended and left processes behind** taken for stopped.
   - **What it printed or its status changed** by the telling.

.. comp_req:: What a command printed that could not be kept whole is said to be so
   :id: CREQ_SANDBOX_TELLS_LOST_OUTPUT
   :derived_from: FEAT_TOOL_WITHOUT_AN_ANSWER_FAILS
   :allocated_to: COMP_SANDBOX
   :ears_pattern: unwanted
   :statement: If what a step's command printed was cut or may have been lost, then Sandbox shall say so and why beside what is left of it.

   Beside the lines ``CREQ_SANDBOX_OUTPUT_LIMIT`` and
   ``CREQ_SANDBOX_TELLS_FULL_TMP`` have it write into the output, which a
   command could print itself.

   Failure modes:

   - **Output exactly at the limit said to be cut.**
   - **A line the command printed taken for the sandbox's.**

.. comp_req:: A tool's step ends at the ending its command's exit status names
   :id: CREQ_RUNNER_ENDS_A_TOOLS_STEP
   :derived_from: FEAT_TOOL_STEP_ENDS_BY_ITS_COMMAND
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When the command of a tool whose node type declares two endings has ended, Runner shall answer the step with the command's status and output at the first ending for status 0 and at the second for any other.

   Failure modes:

   - **The step answered without its ending**, and the run refusing it.
   - **Any status above 1 taken as a failure of the step**, where a test
     suite exits 101.

.. comp_req:: A tool that had to succeed and did not fails its step
   :id: CREQ_RUNNER_FAILS_A_TOOL_THAT_HAD_TO_SUCCEED
   :derived_from: FEAT_TOOL_HAD_TO_SUCCEED
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If the command of a tool that has to succeed exits with another status than 0, then Runner shall answer the step as failed naming the tool, the status and the last characters it printed.

   Its last 2000 (``DEC_TOOL_MUST_SUCCEED``), what it printed at the very
   end left without its line ends.

   Failure modes:

   - **The start of the output given**, and why it failed cut away.
   - **A character cut through.**
   - **The container engine's failure taken for the command's**
     (``CREQ_RUNNER_ENGINE_FAILURE_STOPS``).

.. comp_req:: A tool that had to succeed and did gives back what it printed alone
   :id: CREQ_RUNNER_GIVES_ONLY_WHAT_WAS_PRINTED
   :derived_from: FEAT_TOOL_HAD_TO_SUCCEED, FEAT_TOOL_STATUS_APART
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When the command of a tool that has to succeed exits with status 0, Runner shall answer the step with what the command printed as one text and nothing else.

   ``DEC_SUCCEEDED_GIVES_WHAT_WAS_PRINTED``. Exactly as printed, its line
   ends kept.

   Failure modes:

   - **The status line in front of it**, in every prompt it goes into.
   - **A command that printed nothing answered with something.**

.. comp_req:: What a list's command writes to standard error is kept from what it prints
   :id: CREQ_PERFORMER_KEEPS_ERRORS_APART
   :derived_from: FEAT_TOOL_LIST_GIVEN
   :allocated_to: COMP_TOOL_PERFORMER
   :ears_pattern: event
   :statement: When it is asked for a fixed command with its errors apart, Tool performer shall give back as its output what the command wrote to standard output, followed by what it wrote to standard error where it failed.

   ``DEC_LIST_READ_FROM_STANDARD_OUTPUT``. The status, the arguments and the
   time limit are as for any fixed command.

   Failure modes:

   - **A warning among the items.**
   - **Why the command failed lost with its errors.**
   - **The step held by a process left behind** that has standard error open.

.. comp_req:: A tool's printed list is given as its items
   :id: CREQ_RUNNER_GIVES_THE_ITEMS_PRINTED
   :derived_from: FEAT_TOOL_LIST_GIVEN
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When the command of a tool printing a list exits with status 0, Runner shall answer the step with a text for each item between its separators composed in their order and joined by the separator.

   A piece of white space alone is no item, and one separator, or else one
   line end, at the very end ends the last (``DEC_BLANK_PIECE_NO_ITEM``).

   Failure modes:

   - **An empty item after the last separator**, and a step run on nothing.
   - **Nothing found given as one item.**
   - **An item changed**, its indentation or its own line ends taken off.

.. comp_req:: A printed list not kept whole fails its step
   :id: CREQ_RUNNER_FAILS_A_LIST_NOT_WHOLE
   :derived_from: FEAT_TOOL_LIST_NOT_WHOLE_FAILS
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If the sandbox says that the output of a command printing a list was cut or may have been lost, then Runner shall answer the step as failed saying that items may be missing and why.

   Failure modes:

   - **The line of a cut an item**, and what was cut missing without a word.
   - **A tool printing no list failed too**, whose reader is told of the cut
     in the text.

.. comp_req:: Parts taken of what a tool gives back are refused where it prints no list
   :id: CREQ_RUNNER_REFUSES_PARTS_OF_NO_LIST
   :derived_from: FEAT_TOOL_RESULT_REFUSED
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If an instance of any workflow a run performs takes part by part the output of a tool's step whose entry names no list, then Runner shall refuse the run and report it when checked naming the instance, the parameter and the tool.

   Failure modes:

   - **A status line taken for an item.**
   - **The gathered results of a tool run once for each part refused.**

.. comp_req:: A step whose command gave no answer fails
   :id: CREQ_RUNNER_FAILS_A_STEP_WITHOUT_AN_ANSWER
   :derived_from: FEAT_TOOL_WITHOUT_AN_ANSWER_FAILS
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If the command of a tool whose step comes out by it never ran or was stopped before its end, then Runner shall answer the step as failed naming the tool and what kept the command from its end.

   One handed a NUL character never runs. Any other tool's step is answered
   in text as before (``CREQ_PERFORMER_FAILURE_AS_TEXT``).

   Failure modes:

   - **A stopped command's 137 taken for a failure of its own**, and the
     step ended at its second ending.
   - **A command that never ran answered in text**, which reaches no ending.

.. comp_req:: A model's call to such a tool is answered as any run tool's
   :id: CREQ_RUNNER_ANSWERS_A_MODELS_CALL_AS_ANY
   :derived_from: FEAT_YIELD_CALL_PERFORMED, FEAT_TOOL_STATUS_APART
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a model calls a run tool, Runner shall answer the call with the command's exit status and what it printed whatever the tool's entry or its node type says of a step of it.

   ``DEC_MODELS_CALL_ANSWERED_AS_ANY``.

   Failure modes:

   - **A failed search failing the model's step.**
   - **An ending given with a call's output**, which the run refuses.

.. comp_req:: Text cannot stand for what a tool's command came to
   :id: CREQ_RUNNER_REFUSES_TEXT_FOR_A_COMMAND
   :derived_from: FEAT_TOOL_STEP_ENDS_BY_ITS_COMMAND
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If text is given for an awaited tool's step that ends by its command, then Runner shall refuse the answer leaving the run as it was and say that resuming performs the step.

   A tool's step is awaited where the container engine failed
   (``DEC_ENGINE_FAILURE_LEAVES_THE_STEP``), and a person may answer it by
   hand. A text names no ending.

   Failure modes:

   - **The run failed by the answer**, for a step reaching none of its
     endings.
   - **A tool's step without endings refused too**, which a person may still
     answer.

.. comp_req:: Text cannot stand for a list a tool prints
   :id: CREQ_RUNNER_REFUSES_TEXT_FOR_A_LIST
   :derived_from: FEAT_TOOL_LIST_GIVEN
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If text is given for an awaited step of a tool that prints a list, then Runner shall refuse the answer leaving the run as it was and say that resuming performs the step.

   As for a step that ends by its command
   (``CREQ_RUNNER_REFUSES_TEXT_FOR_A_COMMAND``): a text has no parts.

   Failure modes:

   - **The run failed by the answer**, for giving a text where a list is
     read.

.. comp_req:: A step answered at an ending reaches it
   :id: CREQ_HOST_TAKES_THE_ENDING_SUPPLIED
   :derived_from: FEAT_TOOL_STEP_ENDS_BY_ITS_COMMAND
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When the awaited step is answered with texts composed and the name of an ending, Script host shall report them as the step's output reaching that ending.

   The run refuses a name the node type lacks
   (``CREQ_RUN_TAKES_THE_ENDING_REACHED``). A step answered as failed is
   ``CREQ_HOST_FAILS_ANSWERED_STEP``'s, whoever performed it.

   Failure modes:

   - **The ending dropped**, the step failing for reaching none.

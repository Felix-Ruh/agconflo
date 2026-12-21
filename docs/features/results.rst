============================================
What a tool gives its workflow to go on from
============================================

A tool's step coming out by what its command came to: at one of two endings,
failed where it had to succeed, or as the list it printed
(``STKH_TOOL_COMMAND_DECIDES``, ``STKH_TOOL_HAS_TO_SUCCEED``,
``STKH_TOOL_PRINTS_A_LIST``). What a tool is, what it may do and how its
command is fixed are ``features/tools``'s; how a step ends in named ways is
``features/endings``'s.

.. feat_req:: A tool's step ends one way where its command succeeds and another where it fails
   :id: FEAT_TOOL_STEP_ENDS_BY_ITS_COMMAND
   :derived_from: STKH_TOOL_COMMAND_DECIDES
   :ears_pattern: event
   :verification_method: test
   :statement: When the command of a tool's step whose node type declares two endings has come to its end, Agconflo shall end the step at the first of them where the command exited 0 and at the second where it did not.

   What reads each ending is then the workflow's to say, as for any step with
   endings (``FEAT_NODE_ENDS_IN_NAMED_WAYS``). It can be false while its
   parent holds: a host could let a workflow name exit statuses in its
   bindings and give the step no ending. Which statuses mean which ending is
   a decision (``DEC_TOOL_ENDS_BY_EXIT_STATUS``).

.. feat_req:: A tool that has to succeed fails its step where its command does not
   :id: FEAT_TOOL_HAD_TO_SUCCEED
   :derived_from: STKH_TOOL_HAS_TO_SUCCEED
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If the command of a tool whose workflow says it has to succeed exits with another status than 0, then Agconflo shall fail the step, saying the status and the end of what the command printed.

   A failure of the step as any other, which its instance may keep as its
   pass's result (``FEAT_PASS_FAILURE_KEPT``). It can be false while its
   parent holds: a host failing the run and not the step fails what could
   not succeed too, and takes from a workflow the way on it declared.

.. feat_req:: A command that did not come to its end is no answer to go on from
   :id: FEAT_TOOL_WITHOUT_AN_ANSWER_FAILS
   :derived_from: STKH_TOOL_COMMAND_DECIDES, STKH_TOOL_HAS_TO_SUCCEED, STKH_TYPED_FAILURE
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If the command of a tool whose step comes out by it never ran or was stopped before it came to its end, then Agconflo shall fail the step and say which.

   It can be false while its parents hold: a command stopped at its time
   limit has an exit status, and a host reading that alone ends the step at
   the ending of a failure the command never had
   (``EVD_STOPPED_COMMAND_LOOKS_LIKE_137``).

.. feat_req:: A tool printing a list gives back its items as parts
   :id: FEAT_TOOL_LIST_GIVEN
   :derived_from: STKH_TOOL_PRINTS_A_LIST
   :ears_pattern: event
   :verification_method: test
   :statement: When the command of a tool whose workflow says it prints a list has succeeded, Agconflo shall give as the step's output a list of the items printed, one with no item where none was.

   What takes a list part by part takes it as any (``FEAT_EACH_PART_ON_A_PASS``).
   It can be false while its parent holds: a host splitting the text itself
   for each reader runs a step once for each item and gives a script reading
   the list a text. What an item is, is a decision
   (``DEC_BLANK_PIECE_NO_ITEM``).

.. feat_req:: A printed list that may lack items fails its step
   :id: FEAT_TOOL_LIST_NOT_WHOLE_FAILS
   :derived_from: STKH_TOOL_PRINTS_A_LIST, STKH_TYPED_FAILURE
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a list a tool printed was cut or may have been lost in part, then Agconflo shall fail the step saying why rather than give the items that are left.

   A step run for each of them would look complete. It can be false while its
   parents hold: the items that are left are a list too.

.. feat_req:: What a tool's step can never come to refuses the run before it starts
   :id: FEAT_TOOL_RESULT_REFUSED
   :derived_from: STKH_WIRING_CHECKED
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a workflow says of a tool's step what no run could make it come to, then Agconflo shall refuse the run before any node runs naming the tool and why.

   Endings on a tool that can reach none or reaches fewer than are declared,
   a success or a list asked of one with no command of its own or beside
   endings, and a list read from a tool that prints none.

.. feat_arch:: A tool's step coming out by its command splits between the project reader, the sandbox, the runner and the script host
   :id: ARCH_TOOL_RESULTS
   :realises: FEAT_TOOL_STEP_ENDS_BY_ITS_COMMAND, FEAT_TOOL_HAD_TO_SUCCEED, FEAT_TOOL_WITHOUT_AN_ANSWER_FAILS, FEAT_TOOL_RESULT_REFUSED
   :uses: COMP_PROJECT_READER, COMP_SANDBOX, COMP_RUNNER, COMP_SCRIPT_HOST
   :statement: Agconflo shall allocate how a tool's step comes out by its command to the project reader, the sandbox, the runner and the script host.

   - The project reader reads what a tool's entry says of its step and
     refuses what no run could make it come to.
   - The sandbox tells a command that came to its end from one that was
     stopped.
   - The runner settles the step by what its command came to, and answers a
     model's call as any run tool's.
   - The script host takes the ending, or the failure, as the step's.

   The tool performer gives a command's status and output as before
   (``ARCH_TOOL_STATUS_APART``), and the core learns nothing of tools: the
   ending is one of the step's node type.

.. feat_arch:: A tool's printed list splits between the project reader, the sandbox, the tool performer and the runner
   :id: ARCH_TOOL_LISTS
   :realises: FEAT_TOOL_LIST_GIVEN, FEAT_TOOL_LIST_NOT_WHOLE_FAILS
   :uses: COMP_PROJECT_READER, COMP_SANDBOX, COMP_TOOL_PERFORMER, COMP_RUNNER
   :statement: Agconflo shall allocate giving what a tool prints as a list to the project reader, the sandbox, the tool performer and the runner.

   - The project reader reads what separates the items, and refuses a list
     its tool cannot give.
   - The sandbox tells an output kept whole from one that was not.
   - The tool performer keeps what the command writes to standard error from
     what it prints.
   - The runner takes what was printed apart, or fails the step, and refuses
     parts taken of a tool that prints no list.

   The script host makes the composition as it makes any tool's answer, and
   to the core it is a list as a script makes one.

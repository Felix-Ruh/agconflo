=======================================================
Decisions on what a tool gives a workflow to go on from
=======================================================

How a tool's step ends two ways, has to succeed or gives a list, and how a
step's script calls a node type itself (Felix-Ruh/agconflo-issues#72). All
were taken on 2026-12-21 in ``PR_169``.

.. dec:: A tool's step ends at its node type's first ending for exit status 0 and at its second for any other
   :id: DEC_TOOL_ENDS_BY_EXIT_STATUS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_169
   :supported_by: EVD_TOOL_RESULTS_NOT_GONE_ON_FROM
   :statement: Agconflo shall end the step of a run tool fixing its command, whose node type declares two endings, at the first where the command exits 0 and at the second where it exits with any other status.

   Written ``endings = ["passed", "failed"]`` in the node type, as any
   step's are (``DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE``), and nothing in the
   manifest. The step's output is what it was, the status line and what was
   printed (``DEC_RUN_STATUS_A_PART``), so the step after the second ending
   can say why. Only where the manifest fixes the command
   (``DEC_RUN_COMMAND_FIXED_BY_THE_MANIFEST``) is what its exit status means
   known: a command a step hands over may be a search, whose 1 is an answer.
   Any other tool declaring endings, and a run tool declaring another number
   of them, is refused as the manifest is read, since no run could end it at
   each.

   The alternatives lose:

   - **A table in the manifest from statuses to endings.** No workflow has
     drawn a third way out of a command, and ``cargo test``'s 101, ``git``'s
     128 and a script's 1 are all "failed". A command with more to say turns
     its status into one of two itself: ``rg -q x; test $? -le 1``.
   - **Status 1 alone as the second ending, any higher one failing the
     step.** ``cargo test`` exits 101 where a test failed.
   - **The second ending for a command that never ran.** It is no answer
     (``DEC_COMMAND_WITHOUT_AN_ANSWER_FAILS``).

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A command that did not run to its end fails a step that goes on from it
   :id: DEC_COMMAND_WITHOUT_AN_ANSWER_FAILS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_169
   :supported_by: EVD_STOPPED_COMMAND_LOOKS_LIKE_137
   :statement: Agconflo shall fail the step of a tool that ends two ways, has to succeed or prints a list where its command never ran or was stopped before it came to an end, saying so.

   A test suite stopped at its time limit has neither passed nor failed, and
   a gate ended at "failed" by it sends a workflow to mend what is not
   broken. The sandbox tells such a command from one that exited 137 itself
   (``DEC_COMMAND_END_TOLD``); a command that kills its wrapper too is taken
   for stopped, since nothing says how it ended. A step of any other tool is
   answered as before, in text (``DEC_TOOL_FAILURE_IS_OUTPUT``).

   The alternatives lose:

   - **137 taken for the time limit.** A command killed for its memory, or
     one exiting so by itself, has ended.
   - **The time a step took compared with its limit.** A loaded machine
     takes seconds to start the command, so one that failed just short of its
     limit reads as stopped.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The wrapper of a tool's command says that it ended and what of its output was lost
   :id: DEC_COMMAND_END_TOLD
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_169
   :supported_by: EVD_STOPPED_COMMAND_LOOKS_LIKE_137
   :statement: Agconflo shall write to standard error of a tool step's container, before the command's exit status, a line once the command has ended and beside that status the bytes cut from its output and whether /tmp was full.

   It changes one thing of ``DEC_COMMAND_WRAPPED``, whose status stands alone
   on standard error so that anything else there is the container engine's
   failure. Anything else still is: the line and the two numbers have one
   form, and what has another is read as before. The command runs in a shell
   of its own that writes the line on a descriptor it closes for the command,
   so the command cannot write it.

   The alternatives lose:

   - **A file in** ``/tmp`` **saying so.** A command may remove it, fill
     ``/tmp`` so that it cannot be made, or make it.
   - **The line a cut leaves in the output looked for.** A command may print
     that line itself.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A tool's entry says that its command has to succeed
   :id: DEC_TOOL_MUST_SUCCEED
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_169
   :supported_by: EVD_TOOL_RESULTS_NOT_GONE_ON_FROM, EVD_FAILED_COMMANDS_SAY_LITTLE
   :statement: Agconflo shall fail the step of a tool whose manifest entry says must_succeed where its command exits with another status than 0, saying the status and the last 2000 characters it printed.

   It narrows ``DEC_TOOL_FAILURE_IS_OUTPUT``, whose reason is a model that
   can mend what it called wrongly: a step a workflow wires has nobody to
   mend it, and the steps after a failed push work on the text of an error.
   The failure is the step's own, so ``failed`` on its instance or its item's
   binding takes it as any step's (``DEC_PASS_FAILURE_IS_ITS_OWN``). Beside
   endings it is refused: the second ending could never be reached.

   The end of the output is what says why, as a build's summary does. 2000
   characters are close to three times what the longest of four commands
   printed for one failure (``EVD_FAILED_COMMANDS_SAY_LITTLE``), and short
   enough to read in a terminal; a workflow that wants all of it takes a tool
   without ``must_succeed``.

   The alternatives lose:

   - **On the instance, in the workflow document.** The core's documents
     know no tools (``DEC_TOOLS_NAMED_IN_THE_MANIFEST``).
   - **Every wired tool's step failing so.** Workflows go on from a failed
     command today, and a script reads its status
     (``USE_SCRIPT_EXIT_STATUS``).
   - **The whole output in the failure.** It goes to a person's terminal and,
     kept, into the next step's prompt.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A step whose command had to succeed gives back what was printed and no status
   :id: DEC_SUCCEEDED_GIVES_WHAT_WAS_PRINTED
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_169
   :statement: Agconflo shall give as the output of a step whose tool's entry says must_succeed what its command printed, as one text, without its exit status.

   The step has an output only where the status is 0, so a line saying so
   says nothing, and it would open every prompt the output goes into: an
   issue's text read by ``gh`` is what the steps after it are asked about. It
   narrows ``DEC_RUN_STATUS_A_PART``, which stands for a step whose status can
   be another: one with endings keeps the status line, since what is read at
   its second ending has to say which failure it was. The text is as printed,
   standard output and standard error together, as any run step's is; ``git
   push`` says where it pushed on standard error alone.

   The alternatives lose:

   - **The status line kept as for any run step.** Every reader would take it
     off again, by a script beside the tool.
   - **Standard output alone, as a list is read.** A line of standard error
     does no harm in a text as it does among items, and a command whose words
     go there would come back empty.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A tool's entry says that it prints a list by what separates its items
   :id: DEC_TOOL_PRINTS_A_LIST
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_169
   :supported_by: EVD_TOOL_RESULTS_NOT_GONE_ON_FROM
   :statement: Agconflo shall give as the output of a tool whose entry says what separates the items of the list it prints a composition of a text for each item, all of the output's type, joined by that separator.

   Written ``list = "\n"``. The composition is what a list's reader takes
   part by part (``DEC_EACH_TAKES_PARTS_OF_ITS_TYPE``), with no part where
   nothing was printed. The status is not among its parts: the step has an
   output only where the command exited 0, as ``must_succeed`` has it, which
   a list implies.

   The alternatives lose:

   - **The items' type named beside the separator.** Taken part by part, a
     list has the type of the parameter taking it, and so have its parts:
     ``check`` refuses ``issues`` read for ``issue``. A key for the type could
     hold one value alone.
   - **Items read from JSON.** Every tool would print through ``jq``, and an
     item's text is what a step reads.
   - **The output kept, each line a part of it.** The status line and what
     was printed would be told from the items by their place.
   - **A line end always.** An item of several lines, such as an issue with
     its text, is separated by something else.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A list is read from standard output alone
   :id: DEC_LIST_READ_FROM_STANDARD_OUTPUT
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_169
   :supported_by: EVD_WARNING_BESIDE_PRINTED_LINES
   :statement: Agconflo shall read the items of a list a tool prints from its command's standard output alone, and give what it wrote to standard error after it where the command fails.

   A warning on standard error would be an item, and a step would run on it
   (``EVD_WARNING_BESIDE_PRINTED_LINES``). The command runs under a shell
   that keeps its standard error in a file of its own, and is as it was
   otherwise: its arguments, its status, its time limit. Where it succeeds,
   what it wrote there is dropped.

   The alternatives lose:

   - **Both together, as any run step's output is.** The author would have to
     know to write ``2>/dev/null``, and would learn it from a wrong item.
   - **A failure for anything on standard error.** ``gh`` tells of a newer
     version there, and a search of a folder it may not read.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A piece of white space alone is no item, and a last separator ends the last item
   :id: DEC_BLANK_PIECE_NO_ITEM
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_169
   :statement: Agconflo shall take as an item of a printed list each piece between separators that holds more than white space, exactly as printed but for one separator or else one line end at the very end of the list.

   So ``printf '%s\n' "$found"`` with nothing found is an empty list, and a
   list whose separator is ``"\n--\n"`` does not have its last item end in the
   line end that ends the printing.

   The alternatives lose:

   - **A blank piece an item.** No list a workflow draws has one, and each
     would run its step on nothing.
   - **Every item stripped of white space.** An item may be a line of code,
     whose indentation is part of it.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: What a tool prints is taken part by part only where it prints a list
   :id: DEC_PARTS_OF_A_TOOL_NEED_ITS_LIST
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_169
   :supported_by: EVD_TOOL_RESULTS_NOT_GONE_ON_FROM
   :statement: Agconflo shall refuse before anything runs a workflow an instance of which takes part by part what a tool's step gives back where the tool's entry says of no list.

   Any other tool's output is a text, which the run refuses at that step, or a
   status line and what was printed, on which the reader ran twice, once on
   ``exit status 0`` (``EVD_TOOL_RESULTS_NOT_GONE_ON_FROM``). A tool itself
   run once for each part gives back its results as one list
   (``FEAT_EACH_RESULTS_COMPOSED``), and may be read so.

   The alternative loses:

   - **Left to the run.** It goes wrong without a word, one step later.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A list that could not be kept whole fails its step
   :id: DEC_CUT_LIST_FAILS_ITS_STEP
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_169
   :statement: Agconflo shall fail the step of a tool printing a list where what it printed was cut at the grants' limit or may have been lost to a full /tmp, saying which.

   ``DEC_OUTPUT_KEEPS_BOTH_ENDS`` keeps the start and the end with a line
   between them saying what was cut, which a reader of text understands. In a
   list the line is an item, the pieces on both sides of it are broken ones,
   and everything between is missing without a word.

   The alternatives lose:

   - **The whole items kept, the rest dropped.** A step run for 200 of 700
     issues finds nothing among the others and says so.
   - **No limit for a list.** The limit is the person's grant, and they raise
     it.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: What a tool's step comes to by its command is not what a model's call is answered with
   :id: DEC_MODELS_CALL_ANSWERED_AS_ANY
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_169
   :statement: Agconflo shall answer a model's call to a run tool with its command's exit status and what it printed, whatever the tool's entry or its node type's endings say of its step.

   ``DEC_TOOL_FAILURE_IS_OUTPUT`` stands for a model: it called the tool, it
   is told, and it can call again. A search exiting 1 would otherwise end the
   model's step, and a list without its status would leave it unable to tell
   "nothing found" from "not run".

   The alternatives lose:

   - **A model's call failing its step as a script's does.** One mistyped
     pattern would end the step.
   - **A tool saying so offered to no model.** The one search serves the
     step that wires it and the model that explores.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The node types a step's script calls are named apart from those its model may call
   :id: DEC_USES_APART_FROM_CALLS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_169
   :supported_by: EVD_TOOL_RESULTS_NOT_GONE_ON_FROM
   :statement: Agconflo shall take the node types a step's script may call from a list its instance declares under uses, offer none of them to the step's model for it, and let a tool among them hold a secret.

   Written ``uses = ["search", "push"]`` beside ``calls``
   (``DEC_CALLS_DECLARED_ON_THE_INSTANCE``). A script's call is the
   workflow's own, written by its author, as a wired step is, so
   ``DEC_SECRET_CONTAINER_NEVER_CALLED``, which keeps a credential from what
   a model chooses to call, does not reach it; a tool named under both is a
   model's to call and refused there as before. A script reads the names it
   may call in this run from ``host.uses``, as it reads its model's
   (``DEC_SCRIPT_READS_ITS_CALLS``): a tool named under ``when`` a setting
   the grants leave empty is not among them.

   A node type a person performs is refused under ``uses``: a script waiting
   on a person is a step of the workflow's own, which the graph shows. So is
   a router's, which gives nothing back.

   The alternatives lose:

   - **``calls`` for both.** Every tool a script calls would be offered to the
     step's model, and none could hold a secret.
   - **Any node type of the catalogue.** What a step reaches would be found by
     reading its script, and ``check`` could refuse nothing.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A script's call is an activation of the run, recorded and never made again
   :id: DEC_SCRIPT_CALL_IS_AN_ACTIVATION
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_169
   :supported_by: EVD_WORK_INSIDE_AN_ACTIVATION_REPEATS, EVD_LUA_ORDER_REMEASURED
   :statement: Agconflo shall perform a script's call as it performs a model's, as an activation of the node type called, mark it in the record as the script's, and answer it from the record when the script is run again.

   ``host.call("search", { pattern = "x" })`` gives back the called step's
   output, and after it the ending it reached where its node type declares
   endings. Everything ``DEC_CALL_IS_AN_ACTIVATION`` gives a model's call
   holds: it is counted, recorded with its inputs and its output, one deep,
   and performed by whatever performs the node type. Its input is a context,
   or a text made into one of the parameter's type. ``DEC_HOST_FUNCTIONS_CONTEXT_API``
   keeps a script to the run, and a call is of the run.

   A script is run again from its start after each call a tool or a workflow
   performs (``DEC_SCRIPT_REPLAYED_FROM_ITS_RECORD``), so the calls it made
   are answered from the record in their order, each held to the node type and
   the inputs recorded; one that differs fails the run as a window that
   differs does. The record names them ``script-1`` on, apart from a
   provider's names for a model's calls, and moves a version on.

   A call that fails fails the step whose script made it, as a script's error
   does, since a script catches nothing (``DEC_ENVIRONMENT_BY_NAME``); one
   that wants a failure to go on from calls a tool that need not succeed, or
   one with endings. What a call gave back may be returned as the step's own
   output, as a model's answer may.

   The alternatives lose:

   - **``host.run`` running a command itself.** ``DEC_TOOL_PERFORMED_BY_THE_RUNNER``
     turned it away: an interruption repeats it, and nothing records it.
   - **The calls recorded as an exchange.** An exchange is what was sent to a
     model and what came back, and there is none.
   - **A failed call given back to the script as a value.** Every script
     would have to look, and one that does not goes on as if it had
     succeeded.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A script's calls are bounded as its script and its run are, by no count of their own
   :id: DEC_SCRIPT_CALLS_BOUNDED_AS_THE_SCRIPT
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_169
   :supported_by: EVD_ENDLESS_CALLS_END_LATE
   :statement: Agconflo shall hold a script's calls to the script's instruction and memory limits over all it does in its activation, and to the run's budget where the run has one, and to no limit of their own.

   Each call is an activation, which the budget counts where a run is held to
   one (``DEC_STEPS_BOUNDED_BY_PRICE_OR_COUNT``); where every model has a
   price, or none is asked, steps are held to no count, and a script's calls
   are steps. The script is run again from its start after a call, so its
   last run spends the instructions of all of them, and each command has the
   grants' time limit. A loop of calls that never ends costs some 27
   instructions a call (``EVD_ENDLESS_CALLS_END_LATE``), so the default of ten
   million ends it only after hundreds of thousands of calls: in practice the
   person does, as they do a workflow's loop no router ends where its models
   have a price.

   The alternative loses:

   - **A limit of its own in the manifest,** ``calls`` beside
     ``model_calls``. A model's calls to tools have none, and a step that
     searches for each of 40 names would meet a count its author had to guess.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

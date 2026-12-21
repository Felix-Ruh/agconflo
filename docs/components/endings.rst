=============================================
Components of a workflow ending in named ways
=============================================

What each component does for a workflow ending in one of several named ways
(``ARCH_ENDINGS``), and for a step ending at one of its node type's
(``ARCH_NODE_ENDINGS``).

.. comp_req:: A workflow's endings are read in place of its output
   :id: CREQ_READER_READS_ENDINGS
   :derived_from: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a workflow document holds endings, Topology reader shall read each ending's name and the instance it names in the order written and refuse the document where it names an output too.

   Each ending keys its name to the instance's name, or to a table of
   ``from``, ``ending`` and ``label`` (``CREQ_READER_READS_NODE_ENDINGS``).
   Any other value, a table without ``from`` or with another key, and
   ``output`` beside ``endings`` are refused where written.

   Failure modes:

   - **Endings read beside an output**, a run then ending at the output and
     never at an ending.
   - **The key passed over**, the workflow read as designating no output.

.. comp_req:: A workflow's endings are written back in place of its output
   :id: CREQ_WRITER_WRITES_ENDINGS
   :derived_from: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :allocated_to: COMP_TOPOLOGY_WRITER
   :ears_pattern: event
   :statement: When Topology writer writes a definition, Topology writer shall write its endings as written where unchanged and anew where changed, remove them where none are left and refuse an output beside them.

   Failure modes:

   - **Endings dropped as a definition is written**, its workflow then
     refused for designating no output.
   - **A document written that its reader refuses**, an output beside
     endings.

.. comp_req:: An ending that cannot end a run is a defect
   :id: CREQ_VALIDATOR_ENDINGS_RESOLVE
   :derived_from: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If an ending names no instance or a router or an instance and ending of it another ending names or a definition designates an output beside its endings, then Wiring validator shall report a defect naming that ending or definition.

   Every such ending is reported at once, in the order the definition names
   them. A failure declared on an ending's instance is refused as on the
   output's (``CREQ_VALIDATOR_PASS_FAILURE_FITS``).

   Failure modes:

   - **An ending naming nothing let through**, a run that can never end
     there.
   - **Two endings on one instance and ending of it**, a run reaching it
     unable to say which.
   - **Two endings passing on two endings of one instance refused**, a phase
     ending in two ways unable to pass on both.

.. comp_req:: A run ends at the first of its workflow's endings made
   :id: CREQ_RUN_ENDS_AT_AN_ENDING
   :derived_from: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When the instance one of a workflow's endings names has produced the output that ending names, Workflow run shall end that run at that ending with that output before offering another activation.

   ``DEC_RUN_ENDS_AT_A_NAMED_ENDING``. A completion, as one at the designated
   output is (``DEC_RUN_ENDS_ONE_WAY``).

   Failure modes:

   - **The run going on past an ending made**, a step after it run.
   - **The ending reached named otherwise**, by the order the workflow names
     them rather than by what was made.
   - **An ending passed on made on any ending of its instance**, the run
     ending at ``broken`` where ``check`` passed.

.. comp_req:: The record names the ending its run reached
   :id: CREQ_RECORD_NAMES_THE_ENDING
   :derived_from: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: event
   :statement: When a run's record is written after the run ended at one of its workflow's endings, Run record shall name that ending at the record's top.

   At record version 14 (``DEC_ENDING_NAMED_BESIDE_THE_RESULT``). Where a
   launcher reads the ending. A resume ends where its events end it and
   writes the ending it reached.

   Failure modes:

   - **Named before the run ended**, a launcher taking a run under way for
     one ended.
   - **A stale ending kept on resume**, where the workflow renamed it.

.. comp_req:: The command line tells the ending beside the result
   :id: CREQ_COMMAND_TELLS_THE_ENDING
   :derived_from: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: event
   :statement: When a run ends at one of its workflow's endings, Command line shall print its result alone on standard output, name the ending on standard error and exit as for a completed run.

   ``DEC_ENDING_NAMED_BESIDE_THE_RESULT``.

   Failure modes:

   - **The ending printed on standard output**, a script reading the result
     given the ending's name with it.

.. comp_req:: A node type's endings and the ending a binding takes are read
   :id: CREQ_READER_READS_NODE_ENDINGS
   :derived_from: FEAT_NODE_ENDS_IN_NAMED_WAYS
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a document names a node type's endings or the ending a binding takes, Topology reader shall read each as written and refuse endings on a router's type, an ending named twice and an ending beside a router's input.

   A node type's ``endings`` is an array of names, kept in their order. A
   binding's table, an alternative's ``{ from, ending }`` and a workflow
   ending's table take ``ending``, which makes ``input`` unneeded as ``first``
   does.

   Failure modes:

   - **An ending passed over**, the binding then taking every ending.
   - **Endings on a router's type read**, where a router makes no output.
   - **An ending beside a router's input kept**, read by nothing.

.. comp_req:: The ending a binding takes is written back with it
   :id: CREQ_WRITER_WRITES_NODE_ENDINGS
   :derived_from: FEAT_NODE_ENDS_IN_NAMED_WAYS
   :allocated_to: COMP_TOPOLOGY_WRITER
   :ears_pattern: event
   :statement: When Topology writer writes a definition, Topology writer shall write the ending each binding, alternative and workflow ending takes beside its source and refuse one beside an input or a failure.

   Failure modes:

   - **An ending dropped**, the binding then by name and refused.
   - **A binding taking an ending written as its source's name alone.**
   - **A shape written that its reader refuses or reads otherwise**, an
     ending beside an input or a failure.

.. comp_req:: An ending no run could take is a defect
   :id: CREQ_VALIDATOR_NODE_ENDINGS_TAKEN
   :derived_from: FEAT_NODE_ENDS_IN_NAMED_WAYS
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If a binding or ending takes an instance with endings naming none it declares or names an ending where none is declared or an ending is taken by nothing or the output has endings, then Wiring validator shall report a defect naming it.

   Every such defect is reported at once. A failure declared beside endings
   is refused (``CREQ_VALIDATOR_PASS_FAILURE_FITS``). An order naming an
   ending takes it, the instance ordered running from there; one naming the
   instance alone takes none.

   Failure modes:

   - **A binding by name of an instance with endings let through**, its
     reader run on every ending.
   - **An ending nothing takes let through**, a run quiescent there.
   - **An instance with endings as the output let through**, a run
     completing whichever it reached.

.. comp_req:: An output made at an ending is given to that ending's readers alone
   :id: CREQ_SCHEDULER_GIVES_THE_ENDING_TAKEN
   :derived_from: FEAT_NODE_ENDS_IN_NAMED_WAYS
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When an instance whose node type declares endings made its output at one of them on a pass, Run scheduler shall give that output on that pass to the bindings taking that ending and to no other binding of it.

   As for an instance declaring its failure
   (``CREQ_SCHEDULER_GIVES_PASS_FAILURE``); a loop through such an instance
   goes round on the passes it reached the ending leading back.

   Failure modes:

   - **A reader of one ending run on another's pass.**
   - **A loop through such an instance taken as a cycle no router is on**,
     its readers given its output on every pass.

.. comp_req:: A part ending elsewhere ends its pass and no later part runs
   :id: CREQ_SCHEDULER_PART_ENDING_ELSEWHERE
   :derived_from: FEAT_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When a part an instance takes part by part ends at another than its node type's first ending, Run scheduler shall end that pass with that part's output and offer no later part of it and gather nothing.

   Failure modes:

   - **A later part run**, past the part that ended the list.
   - **The parts before it gathered**, given to the first ending's readers.

.. comp_req:: An output is taken only with an ending its node type declares
   :id: CREQ_RUN_TAKES_THE_ENDING_REACHED
   :derived_from: FEAT_NODE_ENDS_IN_NAMED_WAYS
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When an output is reported for an instance's own activation, Workflow run shall accept it only with one of the endings its node type declares or with none where it declares none and keep it outstanding otherwise.

   The refusal names the ending reported and those declared.

   Failure modes:

   - **An output without its ending taken**, no reader of any ending run.
   - **An ending its node type lacks taken.**

.. comp_req:: The record holds the ending each output reached
   :id: CREQ_RECORD_HOLDS_THE_ENDING_REACHED
   :derived_from: FEAT_NODE_ENDS_IN_NAMED_WAYS, FEAT_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: event
   :statement: When an instance whose node type declares endings has produced its output, Run record shall hold the ending it reached with that output and report it again on resume.

   On the output's event, at record version 14.

   Failure modes:

   - **An ending dropped**, a resume refusing the output without one.
   - **A resume taking a part ending elsewhere for one gathered.**

.. comp_req:: A script's ending is taken from what it returns after its output
   :id: CREQ_HOST_TAKES_THE_ENDING_RETURNED
   :derived_from: FEAT_NODE_ENDS_IN_NAMED_WAYS
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When the script of a step whose node type declares endings returns one context and a name, Script host shall report the context as the step's output and the name as the ending it reached.

   ``DEC_SCRIPT_RETURNS_ITS_ENDING``. Anything else returned fails the step
   (``CREQ_HOST_ONE_CONTEXT``), and a name its node type lacks is refused by
   the run (``CREQ_RUN_TAKES_THE_ENDING_REACHED``). A call's step has no
   ending.

   Failure modes:

   - **The name dropped**, the step failing for reaching none.
   - **A step without endings given one**, its script's second value taken.

.. comp_req:: An invoked run's ending is its step's
   :id: CREQ_RUNNER_PASSES_THE_INVOKED_ENDING
   :derived_from: FEAT_NODE_ENDS_IN_NAMED_WAYS
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a run a step invokes ends at one of its workflow's endings, Runner shall settle that step with the run's result as its output at the ending of that name.

   A completion at the designated output settles it with no ending
   (``CREQ_RUNNER_SETTLES_INVOKED_ENDING`` for the rest).

   Failure modes:

   - **The ending dropped**, the step failing for reaching none, or taken
     as reaching its first.
   - **The invoked run's ending taken for the invoking run's own.**

.. comp_req:: A person's step with endings is refused
   :id: CREQ_PROJECT_REFUSES_PERSON_ENDINGS
   :derived_from: FEAT_NODE_ENDS_IN_NAMED_WAYS
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: unwanted
   :statement: If a node type a manifest names as performed by a person declares endings, then Project reader shall refuse the manifest where the person is named.

   A person's answer is a text or a route and names no ending; refused, as
   ``PR_160`` planned, rather than read without one.

   Failure modes:

   - **The step read**, every answer then refused by the run for reaching
     no ending.

.. comp_req:: The ending an order is kept on is read from it
   :id: CREQ_READER_READS_ORDER_ENDING
   :derived_from: FEAT_ORDER_AFTER_AN_ENDING
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When an entry of after is a table holding ending, Topology reader shall read it as the ending of the instance named that the order is kept on.

   Beside ``from`` and any ``label`` (``CREQ_READER_READS_AFTER``). Whether
   the instance has that ending is the validator's to say
   (``CREQ_VALIDATOR_ORDER_ENDING_DECLARED``).

   Failure modes:

   - **The key read past**, and the order kept at every ending.

.. comp_req:: The ending an order is kept on is written back with it
   :id: CREQ_WRITER_WRITES_ORDER_ENDING
   :derived_from: FEAT_ORDER_AFTER_AN_ENDING
   :allocated_to: COMP_TOPOLOGY_WRITER
   :ears_pattern: event
   :statement: When Topology writer writes an order kept on an ending, Topology writer shall write that ending beside the instance it comes after.

   Failure modes:

   - **The ending dropped**, or the order written as its instance's name
     alone, kept at every ending after an editor's change.

.. comp_req:: An order after an ending its instance does not reach is a defect
   :id: CREQ_VALIDATOR_ORDER_ENDING_DECLARED
   :derived_from: FEAT_ORDER_AFTER_AN_ENDING
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If an order names an ending that the node type of the instance it comes after does not declare, then Wiring validator shall report a defect naming both instances and that ending.

   A router's branch is no ending: an order after a router is kept where a
   route names the instance (``CREQ_SCHEDULER_WAITS_FOR_ORDERS``). An instance
   the definition does not carry is that defect alone
   (``CREQ_VALIDATOR_ORDER_RESOLVES``), and one named twice, whatever the
   endings, that one (``CREQ_VALIDATOR_ORDER_ONCE``).

   Failure modes:

   - **Let through**, and an instance waiting for ever.

.. comp_req:: An order naming an ending is kept on that ending's passes
   :id: CREQ_SCHEDULER_KEEPS_ORDERS_AT_ENDINGS
   :derived_from: FEAT_ORDER_AFTER_AN_ENDING
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When an order names an ending, Run scheduler shall work out the passes it is kept on as those of a binding taking that ending of the instance it comes after.

   For an instance taking a list part by part, the pass the list was gathered
   or stopped on. An order naming no ending is kept on every pass
   (``EVD_ORDER_KEPT_AT_EVERY_ENDING``).

   Failure modes:

   - **Kept at another ending**, the step run where its order says it is not
     to be.
   - **An order beside an input of another ending let through**, the two
     sharing no pass (``CREQ_VALIDATOR_ORDERS_PAIRED``).

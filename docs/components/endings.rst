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
   ``from``, ``ending`` (``CREQ_READER_READS_NODE_ENDINGS``), ``input``
   (``CREQ_READER_READS_ENDING_INPUT``) and ``label``, or of ``from``,
   ``branch``, ``input`` and ``label`` (``CREQ_READER_READS_ENDING_BRANCH``).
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
   :derived_from: FEAT_RUN_ENDS_AT_A_NAMED_ENDING, FEAT_RUN_ENDS_ON_A_BRANCH
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If an ending names no instance or a router and no branch of it or what another ending names or a definition designates an output beside its endings, then Wiring validator shall report a defect naming that ending or definition.

   Every such ending is reported at once, in the order the definition names
   them. What another names is an instance's output, one ending of an
   instance, or one branch of a router, whatever the input. A failure declared
   on an ending's instance is refused as on the output's
   (``CREQ_VALIDATOR_PASS_FAILURE_FITS``). Changed by
   ``DEC_CHANGE_VALIDATOR_ENDINGS_RESOLVE_BRANCH``: every router was refused.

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
   :statement: When a document names a node type's endings or the ending a binding takes, Topology reader shall read each as written and refuse endings on a router's type and an ending named twice.

   A node type's ``endings`` is an array of names, kept in their order. A
   binding's table, an alternative's ``{ from, ending }`` and a workflow
   ending's table take ``ending``, which makes ``input`` unneeded as ``first``
   does; with both, the input is taken where the step ended there
   (``DEC_INPUT_OF_ANY_STEP``). An ending of a router, which has none, is the
   validator's to refuse (``CREQ_VALIDATOR_NODE_ENDINGS_TAKEN``). Changed by
   ``DEC_CHANGE_READER_READS_NODE_ENDINGS``: an ending beside an input had been
   refused.

   Failure modes:

   - **An ending passed over**, the binding then taking every ending.
   - **Endings on a router's type read**, where a router makes no output.

.. comp_req:: The ending a binding takes is written back with it
   :id: CREQ_WRITER_WRITES_NODE_ENDINGS
   :derived_from: FEAT_NODE_ENDS_IN_NAMED_WAYS
   :allocated_to: COMP_TOPOLOGY_WRITER
   :ears_pattern: event
   :statement: When Topology writer writes a definition, Topology writer shall write the ending each binding, alternative and workflow ending takes beside its source and any input of it and refuse one beside a failure.

   Changed by ``DEC_CHANGE_WRITER_WRITES_NODE_ENDINGS``: one beside an input had
   been refused.

   Failure modes:

   - **An ending dropped**, the binding then by name and refused.
   - **A binding taking an ending written as its source's name alone.**
   - **The input dropped beside it**, or it beside the input.
   - **A shape written that its reader refuses or reads otherwise**, an
     ending beside a failure.

.. comp_req:: An ending no run could take is a defect
   :id: CREQ_VALIDATOR_NODE_ENDINGS_TAKEN
   :derived_from: FEAT_NODE_ENDS_IN_NAMED_WAYS
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If an output's binding or an ending takes an instance with endings naming none it declares or an ending is named where none is declared or is taken by nothing or the output has endings, then Wiring validator shall report a defect naming it.

   Every such defect is reported at once. What a step was given does not turn on
   how it ended, so a binding of an input names an ending it is taken at, which
   takes that ending, or none, which takes none (``DEC_INPUT_OF_ANY_STEP``); an
   ending named beside a router's input is named where none is declared. Changed
   by ``DEC_CHANGE_VALIDATOR_NODE_ENDINGS_TAKEN``: every binding had to name one.
   A failure declared beside endings
   is refused (``CREQ_VALIDATOR_PASS_FAILURE_FITS``). An order naming an
   ending takes it, the instance ordered running from there; one naming the
   instance alone takes none. A binding naming an ending its list goes on at
   takes it, and where something reads one of those the first ending is taken
   with them, as the run goes on from the pass they share
   (``DEC_LIST_GONE_THROUGH_ENDS_TOGETHER``).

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

.. comp_req:: A part ending where its list does not go on ends its pass and no later part runs
   :id: CREQ_SCHEDULER_PART_ENDING_ELSEWHERE
   :derived_from: FEAT_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When a part an instance takes part by part ends at an ending its list does not go on at, Run scheduler shall end that pass with that part's output and offer no later part of it and gather nothing.

   Changed by ``DEC_CHANGE_SCHEDULER_PART_ENDING_ELSEWHERE_GOES_ON``: every
   ending but the first had ended the pass.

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
   the run (``CREQ_RUN_TAKES_THE_ENDING_REACHED``). So it is where the step
   is a call's: a script's is given the ending
   (``CREQ_HOST_PERFORMS_SCRIPT_CALLS``), and of a model's the output alone
   is taken, since a model reads what it is told.

   Failure modes:

   - **The name dropped**, the step failing for reaching none.
   - **A step without endings given one**, its script's second value taken.
   - **A model's call failed for its two values**, the script of one node type
     unable to serve a step and a call.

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

.. comp_req:: The branch a workflow ends on is read with the input it ends with
   :id: CREQ_READER_READS_ENDING_BRANCH
   :derived_from: FEAT_RUN_ENDS_ON_A_BRANCH
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a workflow's ending is a table holding branch, Topology reader shall read the branch it ends on and the router's input that is the result, and refuse it without that input or with an ending passed on beside it.

   Whether the router has that branch and that input is the validator's to
   say (``CREQ_VALIDATOR_ENDING_BRANCH_FITS``). An input with no branch is of a
   step that does not route (``CREQ_READER_READS_ENDING_INPUT``). Changed by
   ``DEC_CHANGE_READER_READS_ENDING_BRANCH``: an input had been refused without
   a branch.

   Failure modes:

   - **A branch read without its input**, a run ending there with nothing to
     give back.
   - **An ending passed on beside a branch kept**, read by nothing.

.. comp_req:: The branch a workflow ends on is written back with its input
   :id: CREQ_WRITER_WRITES_ENDING_BRANCH
   :derived_from: FEAT_RUN_ENDS_ON_A_BRANCH
   :allocated_to: COMP_TOPOLOGY_WRITER
   :ears_pattern: event
   :statement: When Topology writer writes a workflow ending on a branch, Topology writer shall write that branch and its input beside the router and refuse them beside an ending passed on.

   Failure modes:

   - **The branch dropped**, the ending then naming a router alone and
     refused.
   - **A document written that its reader refuses.**

.. comp_req:: A branch no run could end on is a defect
   :id: CREQ_VALIDATOR_ENDING_BRANCH_FITS
   :derived_from: FEAT_RUN_ENDS_ON_A_BRANCH
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If an ending names a branch of no router or one its router does not declare or one naming instances or an input its router does not declare, then Wiring validator shall report a defect naming that ending and which it is.

   ``DEC_ENDING_BRANCH_NAMES_NO_INSTANCE``. Each is reported alone, the first
   of them found, as the others turn on it.

   Failure modes:

   - **A misspelt branch let through**, a run that can never end there.
   - **A branch naming instances let through**, steps drawn that no run
     reaches.
   - **An input not declared let through**, a run ending with nothing.

.. comp_req:: A branch naming no instance is not called as an instance beside it
   :id: CREQ_VALIDATOR_BRANCH_NAMES_APART
   :derived_from: FEAT_BRANCH_TAKEN_BY_NAME
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If a branch naming no instance is called as an instance another branch of a router the workflow ends on names, then Wiring validator shall report a defect naming that router and branch.

   An answer naming an instance means the instance
   (``DEC_BRANCH_TAKEN_BY_ITS_NAME``), so that branch could not be chosen by its
   name. A router the workflow ends on no branch of is left as it was: naming
   nothing takes such a branch there.

   Failure modes:

   - **Let through**, and "stop" answered to a question sending the run on.
   - **Refused of every router**, and a workflow that ran refused.

.. comp_req:: A run ends when its router takes the branch an ending names
   :id: CREQ_RUN_ENDS_ON_A_BRANCH
   :derived_from: FEAT_RUN_ENDS_ON_A_BRANCH
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When a router takes the branch one of a workflow's endings names, Workflow run shall end that run at that ending with the very context the router was given on that pass for the input the ending names.

   Before another activation is offered, as at any ending
   (``CREQ_RUN_ENDS_AT_AN_ENDING``).

   Failure modes:

   - **Ended on another branch naming no instance**, the two taken for one.
   - **The input of an earlier pass given back**, where the router ran again.
   - **A new context made for the result**, which the router did not make.

.. comp_req:: A branch reported by its name is taken
   :id: CREQ_RUN_TAKES_A_BRANCH_BY_NAME
   :derived_from: FEAT_BRANCH_TAKEN_BY_NAME
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When the caller reports a router's route as the name of a branch, Workflow run shall take the branch of that name as a route naming its instances, and refuse a name the router's instance does not declare.

   The refusal lists the branches declared, and leaves the activation
   outstanding (``CREQ_RUN_REFUSED_OUTPUT_OUTSTANDING``), as does the refusal
   of a branch reported for a node that does not route.

   Failure modes:

   - **A misspelt branch taken as none**, the run going nowhere.
   - **The branch's instances not walked**, where it names some.

.. comp_req:: The record holds the branch taken where it names no instance
   :id: CREQ_RECORD_HOLDS_THE_BRANCH
   :derived_from: FEAT_BRANCH_TAKEN_BY_NAME
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: event
   :statement: When a router's route took a branch naming no instance, Run record shall write that branch beside the route and take it again on resume, and refuse a record whose route took another branch than the run takes.

   ``DEC_RECORD_HOLDS_WHAT_A_LIST_CAME_TO``, since record version 15. Refused
   too: a branch beside a route naming instances, which say it.

   Failure modes:

   - **Left out**, a resume unable to tell which of two was taken, or ending
     at the other.
   - **A route to nowhere resumed as an ending**, where the workflow has a
     branch naming none now.

.. comp_req:: A router's script names a branch with a string
   :id: CREQ_HOST_ROUTE_BY_BRANCH
   :derived_from: FEAT_BRANCH_TAKEN_BY_NAME
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When a router's script names its route with a string in place of a table, Script host shall report it as the name of the branch taken, and fail the activation where it is given neither.

   A name its instance does not declare fails the activation, as any output
   the run refuses does (``CREQ_RUN_TAKES_A_BRANCH_BY_NAME``).

   Failure modes:

   - **A name in a table taken as a branch's**, a script naming an instance
     sending its run elsewhere.
   - **A number taken as a name**, or nothing at all as nowhere.

.. comp_req:: A person's one name is a branch's where it is no route of instances
   :id: CREQ_HOST_TAKES_PERSON_BRANCH
   :derived_from: FEAT_BRANCH_TAKEN_BY_NAME
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When a person's answer to a router's step gives one name that is no route of instances and is a branch's, Script host shall report that branch as the step's route.

   Any other answer is refused as before
   (``CREQ_HOST_REFUSES_BAD_PERSON_ROUTE``,
   ``CREQ_HOST_REFUSES_PERSON_ROUTE_NOT_A_BRANCH``).

   Failure modes:

   - **A branch's name taken before an instance's**, an answer that ran
     yesterday going elsewhere.
   - **A misspelt name refused as a branch's**, where most answers name
     instances.

.. comp_req:: A person is told the branches naming no instance
   :id: CREQ_RUNNER_TELLS_BRANCHES_NAMING_NONE
   :derived_from: FEAT_BRANCH_TAKEN_BY_NAME
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a run stops awaiting a person at the step of a router with branches naming no instance, Runner shall hand back the names of those branches after the instances the router's edges enter.

   Beside ``CREQ_RUNNER_TELLS_ROUTES``: a person cannot name what they cannot
   see (``EVD_NO_ENDING_ON_A_BRANCH``).

   Failure modes:

   - **Left out**, and "stop" a way out nobody is told of.

.. comp_req:: A default naming no instance is answered by its name where another names none too
   :id: CREQ_RUNNER_TAKES_A_DEFAULT_BY_NAME
   :derived_from: FEAT_BRANCH_TAKEN_BY_NAME, FEAT_DEFAULT_TAKEN_WHERE_NOBODY_ANSWERS
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a router's default names no instance and another of its branches names none, Runner shall answer the router's step with the default's name.

   As ``CREQ_RUNNER_TAKES_THE_DEFAULT`` answers with a branch's instances,
   which here say not which branch is meant.

   Failure modes:

   - **Answered with nothing**, and the run refused at a step nobody
     answers.

.. comp_req:: A run ends with what its rounds made once they have ended
   :id: CREQ_RUN_ENDS_ONCE_ROUNDS_HAVE
   :derived_from: FEAT_ROUNDS_UNTIL_NOTHING_NEW, FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When a workflow's output or ending is made by an instance on a cycle in rounds, Workflow run shall end that run with that instance's last output once the rounds have ended and not before.

   The workflow is off the cycle as a step reading the rounds is
   (``DEC_ROUNDS_READ_ONCE_ENDED``), so what it designates has been produced,
   as ``CREQ_RUN_COMPLETES`` and ``CREQ_RUN_ENDS_AT_AN_ENDING`` ask, once the
   rounds have.

   Failure modes:

   - **Ended after the first round** (``EVD_ROUNDS_CUT_SHORT_BY_THE_OUTPUT``),
     what the later rounds would have found lost unseen.
   - **Never ended**, where the rounds stop at their cap.

.. comp_req:: The endings a list goes on at are read from its binding
   :id: CREQ_READER_READS_GOES_ON
   :derived_from: FEAT_LIST_GOES_ON_AT_NAMED_ENDINGS
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a binding's table holds goes_on, Topology reader shall read its names in the order written as the endings its list goes on at, and refuse it without each = true, naming none or naming one twice.

   Refused where it is written. Whether the node type declares each is the
   validator's to say (``CREQ_VALIDATOR_GOES_ON_FITS``).

   Failure modes:

   - **The key read past**, the list stopping where its document says it
     goes on.
   - **An empty list of endings read**, a key that says nothing and that a
     document written back would lose.

.. comp_req:: The endings a list goes on at are written back with it
   :id: CREQ_WRITER_WRITES_GOES_ON
   :derived_from: FEAT_LIST_GOES_ON_AT_NAMED_ENDINGS
   :allocated_to: COMP_TOPOLOGY_WRITER
   :ears_pattern: event
   :statement: When Topology writer writes a binding naming endings its list goes on at, Topology writer shall write them beside each and refuse to write what the reader would refuse.

   Failure modes:

   - **The endings dropped**, a list stopping after an editor's change.
   - **Written without each, or one twice.**

.. comp_req:: An ending a list cannot be said to go on at is a defect
   :id: CREQ_VALIDATOR_GOES_ON_FITS
   :derived_from: FEAT_LIST_GOES_ON_AT_NAMED_ENDINGS
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If a binding names as going on an ending its instance's node type does not declare or declares first or names one while taking no list, then Wiring validator shall report a defect naming that binding, the ending and which it is.

   A document cannot write the last, the reader refusing it; a definition
   built in code can.

   Failure modes:

   - **A misspelt ending let through**, and the list stopping at the one
     meant.
   - **The first ending let through**, a reader taking the others for ones
     that stop the list.

.. comp_req:: Workflow endings made together are a defect
   :id: CREQ_VALIDATOR_ENDINGS_TOLD_APART
   :derived_from: FEAT_LIST_GOES_ON_AT_NAMED_ENDINGS, FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If more than one of a workflow's endings passes on an ending that one list goes on at, then Wiring validator shall report one defect naming that list's instance and those endings.

   The first ending among them, which every list goes on at. All are made
   once the list was gone through, so a run would end at whichever is named
   first and never at another. Two passing on one ending are the defect of
   ``CREQ_VALIDATOR_ENDINGS_RESOLVE``.

   Failure modes:

   - **Let through**, an ending no run ever reaches.
   - **One beside an ending that stops the list refused**, which a run tells
     apart.

.. comp_req:: A list goes on past a part ending where its binding says so
   :id: CREQ_SCHEDULER_LIST_GOES_ON
   :derived_from: FEAT_LIST_GOES_ON_AT_NAMED_ENDINGS
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When a part ends at an ending its list goes on at, Run scheduler shall offer the list's next part, and name for gathering, once every part has its output, those of each such ending apart in the parts' order.

   A part whose failure is kept as its result
   (``FEAT_EACH_FAILED_ITEM_KEPT``) reached no ending, and stands among the
   first's.

   Failure modes:

   - **The list stopped there**, as measured
     (``EVD_LIST_STOPS_AT_A_JUDGED_ITEM``).
   - **A part given under an ending it did not reach**, or under two.
   - **The parts of an earlier pass gathered with this one's.**

.. comp_req:: What takes an ending a list goes on at is given it where the list was gone through
   :id: CREQ_SCHEDULER_GIVES_ENDINGS_GONE_ON
   :derived_from: FEAT_LIST_GOES_ON_AT_NAMED_ENDINGS
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When a list was gone through on a pass, Run scheduler shall give on that pass to what takes each ending it goes on at the composition of the parts that ended there, made for that very pass.

   ``DEC_LIST_GONE_THROUGH_ENDS_TOGETHER``: on the passes of the first
   ending, so that a step may read two of them, and an order and a workflow's
   ending find them there.

   Failure modes:

   - **On passes of their own**, a step reading two refused for sharing none.
   - **The whole of the parts given**, or the first ending's.
   - **Another pass's given**, round a loop.
   - **Given where a part stopped the list.**

.. comp_req:: A list no ending stops lies on its own passes
   :id: CREQ_SCHEDULER_LIST_NEVER_STOPS
   :derived_from: FEAT_LIST_NEVER_STOPPING_IN_ROUNDS
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When a list goes on at every ending of its instance's node type, Run scheduler shall put what takes any of them on that instance's own passes, as what reads a step ending one way is.

   ``DEC_LIST_NEVER_STOPPING_IS_NO_FORK``. A loop through it is then a cycle no
   router is on, which may run in rounds
   (``CREQ_VALIDATOR_ROUNDS_ON_A_CYCLE``); each round's gathering names every
   round's parts so far (``CREQ_SCHEDULER_GIVES_EVERY_ROUND``), for each ending
   its own.

   Failure modes:

   - **Taken for a fork**, and ``rounds`` refused on a loop nothing leaves.
   - **A list an ending stops taken for none**, its readers run on every
     pass.

.. comp_req:: A gathering makes a composition for each ending its list goes on at
   :id: CREQ_RUN_GATHERS_EACH_ENDING
   :derived_from: FEAT_LIST_GOES_ON_AT_NAMED_ENDINGS
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When a gathering is due of a list going on at named endings, Workflow run shall have a composition made for the first ending and for each of those from the one source, and take all of them or none.

   As ``CREQ_RUN_GATHERS`` has one made: of the type the node type declares,
   joined by the list's separator.

   Failure modes:

   - **Some taken where the source ran out**, a reader waiting for ever for
     the rest.
   - **An ending with no part given no composition**, its readers never run.

.. comp_req:: The record holds what each ending a list goes on at was given
   :id: CREQ_RECORD_HOLDS_ENDINGS_GONE_ON
   :derived_from: FEAT_LIST_GOES_ON_AT_NAMED_ENDINGS
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: event
   :statement: When a run's record is written, Run record shall write with each gathering the composition of each ending its list goes on at, by the ending's name, and on resume take them only where the run would compose those very parts.

   ``DEC_RECORD_HOLDS_WHAT_A_LIST_CAME_TO``, beside
   ``CREQ_RECORD_HOLDS_GATHERINGS``. Each is a context of its own, also where
   none has a part.

   Failure modes:

   - **Left out**, a resume giving them other identifiers than the record's
     later events name.
   - **One ending's taken for another's**, or one context for two.

.. comp_req:: The most parts taken of a list are read from its binding
   :id: CREQ_READER_READS_MOST
   :derived_from: FEAT_LIST_TAKEN_SHORT
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a binding's table holds most, Topology reader shall read its whole number as the most parts that binding takes of its list, and refuse it without each = true, below 1 or beside rounds.

   Refused where it is written, as ``rounds`` is
   (``CREQ_READER_READS_ROUNDS``).

   Failure modes:

   - **The key read past**, and every item worked.
   - **0 read**, a list never taken.
   - **Read beside rounds**, items left in one round listed by no later one.

.. comp_req:: The most parts taken of a list are written back with it
   :id: CREQ_WRITER_WRITES_MOST
   :derived_from: FEAT_LIST_TAKEN_SHORT
   :allocated_to: COMP_TOPOLOGY_WRITER
   :ears_pattern: event
   :statement: When Topology writer writes a binding naming the most parts it takes of its list, Topology writer shall write that number beside each, leave it as written where unchanged and refuse one the reader would refuse.

   Failure modes:

   - **The number dropped**, and every item worked after an editor's change.
   - **A binding written anew for holding a number**, as one with ``rounds``
     was whatever had changed.

.. comp_req:: No part of a list is offered past the most its binding takes
   :id: CREQ_SCHEDULER_TAKES_NO_FURTHER
   :derived_from: FEAT_LIST_TAKEN_SHORT
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When a binding names the most parts of its list it takes, Run scheduler shall offer that many of the list's first parts at most and name the list for gathering once they have their outputs.

   With how many were taken and how many the list has, where it left any. A
   part that stops the list before is the list's end as ever
   (``CREQ_SCHEDULER_PART_ENDING_ELSEWHERE``).

   Failure modes:

   - **A part past it offered.**
   - **The gathering waited for the parts left**, the run ending stuck.
   - **Said of a list taken whole**, or of one a part stopped.

.. comp_req:: The record holds how much of a list was taken where it was taken short
   :id: CREQ_RECORD_HOLDS_LISTS_TAKEN_SHORT
   :derived_from: FEAT_LIST_TAKEN_SHORT
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: event
   :statement: When a gathering is of a list taken short, Run record shall write with it how many parts were taken and how many the list has, give them to whoever reads the record alone, and refuse on resume a record saying otherwise than the run does.

   ``DEC_RECORD_HOLDS_WHAT_A_LIST_CAME_TO``. Neither is written of a list taken
   whole.

   Failure modes:

   - **Left out**, what was left seen by nobody.
   - **A record of another most resumed**, its items worked by one rule and
     its rest by another.

.. comp_req:: The runner hands back every list a run and those it invoked took short
   :id: CREQ_RUNNER_TELLS_LISTS_TAKEN_SHORT
   :derived_from: FEAT_LIST_TAKEN_SHORT
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a run stops, Runner shall hand back each list that the records of the run and of every run it invoked say was taken short, by the path of its instance, with how many of how many parts were taken.

   ``DEC_SHORT_LIST_TOLD_WHERE_THE_RUN_STOPS``: the run's own first, then each
   invoked run's in the order they were invoked, on every stop. Nothing is
   read again where no workflow the run may invoke names a most.

   Failure modes:

   - **Those of an invoked run left out**, or named as the run's own.
   - **Those from before a resume left out**, the result read without them.

.. comp_req:: The command line tells each list taken short
   :id: CREQ_COMMAND_TELLS_LISTS_TAKEN_SHORT
   :derived_from: FEAT_LIST_TAKEN_SHORT
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: event
   :statement: When the runner hands back lists taken short, Command line shall tell on standard error, for each, its instance, the parts taken and the parts the list has.

   Failure modes:

   - **Told on standard output**, among the result a script reads.

===============================
A workflow ending in named ways
===============================

A workflow ending in one of several ways it names, the run saying which
(``STKH_WORKFLOW_ENDS_IN_NAMED_WAYS``). Each ending is a name and the instance
whose output ends a run there; a workflow names its endings in place of its one
output. A node type names endings too, and a step of it takes one of them as a
fork takes a branch.

.. feat_req:: A run ends at the first of its workflow's endings made, named
   :id: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :derived_from: STKH_WORKFLOW_ENDS_IN_NAMED_WAYS
   :ears_pattern: event
   :verification_method: test
   :statement: When an instance makes the output one of a workflow's endings names, Agconflo shall end the run at that ending, its output the run's result and the ending named with it.

   Written ``endings = { committed = "push", not_shown = "report" }`` in place
   of ``output`` (``DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW``). An ending may pass
   on one an instance reaches, ``{ from = "check", ending = "fail" }``
   (``FEAT_NODE_ENDS_IN_NAMED_WAYS``), made only where that instance reached
   it. The first ending made ends the run, whatever has not run
   (``DEC_RUN_ENDS_AT_A_NAMED_ENDING``); the result stands alone on standard
   output, the ending named on standard error and in the record
   (``DEC_ENDING_NAMED_BESIDE_THE_RESULT``). An ending naming nothing, a
   router and no branch of it (``FEAT_RUN_ENDS_ON_A_BRANCH``), or what another
   ending names, and an output beside endings, are refused before the run.

.. feat_arch:: Endings are read with the workflow, checked by the validator and reached by the run
   :id: ARCH_ENDINGS
   :realises: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :uses: COMP_TOPOLOGY_READER, COMP_TOPOLOGY_WRITER, COMP_WIRING_VALIDATOR, COMP_WORKFLOW_RUN, COMP_RUN_RECORD, COMP_COMMAND_LINE
   :statement: Agconflo shall allocate ending a run at a named ending to the topology reader and writer, the wiring validator, the workflow run, the run record and the command line.

   - The topology reader and writer read and write ``endings``.
   - The wiring validator refuses an ending that cannot end a run.
   - The workflow run ends at the first ending made.
   - The run record names the ending reached, and the command line tells it.

.. feat_req:: A step ends at one of its node type's endings, and what takes that ending reads it
   :id: FEAT_NODE_ENDS_IN_NAMED_WAYS
   :derived_from: STKH_WORKFLOW_ENDS_IN_NAMED_WAYS
   :ears_pattern: event
   :verification_method: test
   :statement: When an instance whose node type declares endings makes its output at one of them, Agconflo shall give that output to what takes that ending of it and to nothing else reading it.

   Written ``endings = ["pass", "fail"]`` beside ``output`` in the node type,
   and ``{ from = "check", ending = "fail" }`` in a binding, in ``either``, or
   in a workflow's ending passing it on (``DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE``).
   A script returns the ending after its output
   (``DEC_SCRIPT_RETURNS_ITS_ENDING``); a node type invoking a workflow
   declares that workflow's endings, and its step reaches the one the run
   ended at. Refused before the run: a binding of such an instance naming no
   ending or one its node type lacks, an ending nothing takes or passes on,
   such an instance as the workflow's output, endings on a router's type or
   a person's, endings other than the invoked workflow's, a failure declared
   beside endings, and an ending beside a router's input.

.. feat_req:: A part of a list ending where the list does not go on stops the list
   :id: FEAT_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST
   :derived_from: STKH_WORKFLOW_ENDS_IN_NAMED_WAYS
   :ears_pattern: event
   :verification_method: test
   :statement: When a part an instance takes part by part ends at an ending its list does not go on at, Agconflo shall run no later part of that list and give that part's output to what takes the ending it reached.

   ``DEC_LIST_GOES_ON_AT_NAMED_ENDINGS``: a list goes on at its node type's
   first ending and at those its binding names
   (``FEAT_LIST_GOES_ON_AT_NAMED_ENDINGS``). A pass a part ended elsewhere
   gathers nothing. Changed by ``DEC_CHANGE_PART_ENDING_ELSEWHERE_GOES_ON``:
   the first ending alone had let a list go on.

.. feat_arch:: A node type's endings are read and checked as branches, routed by the scheduler and held by the record
   :id: ARCH_NODE_ENDINGS
   :realises: FEAT_NODE_ENDS_IN_NAMED_WAYS, FEAT_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST
   :uses: COMP_TOPOLOGY_READER, COMP_TOPOLOGY_WRITER, COMP_WIRING_VALIDATOR, COMP_RUN_SCHEDULER, COMP_WORKFLOW_RUN, COMP_RUN_RECORD
   :statement: Agconflo shall allocate a node type's endings to the topology reader and writer, the wiring validator, the run scheduler, the workflow run and the run record.

   - The topology reader and writer read and write a node type's endings and
     the ending a binding takes.
   - The wiring validator refuses an ending no run could take.
   - The run scheduler gives an output to the readers of the ending reached,
     and stops a list at a part ending elsewhere.
   - The workflow run takes an output only with an ending its node type
     declares, and the run record holds that ending.

.. feat_arch:: A step reaches its ending by its script or by the workflow it invokes
   :id: ARCH_ENDINGS_REACHED
   :realises: FEAT_NODE_ENDS_IN_NAMED_WAYS
   :uses: COMP_SCRIPT_HOST, COMP_RUNNER, COMP_PROJECT_READER
   :statement: Agconflo shall allocate reaching a node type's ending to the script host, the runner and the project reader.

   - The script host takes the ending a script returns after its output
     (``DEC_SCRIPT_RETURNS_ITS_ENDING``).
   - The runner takes an invoked run's ending as its step's, and the project
     reader holds an invoking node type to its workflow's endings and refuses
     endings on a person's step.

.. feat_req:: An order naming an ending is kept where its instance reached that ending
   :id: FEAT_ORDER_AFTER_AN_ENDING
   :derived_from: STKH_ORDER_WITHOUT_DATA, STKH_WORKFLOW_ENDS_IN_NAMED_WAYS
   :ears_pattern: event
   :verification_method: test
   :statement: When an order names an ending of the instance it comes after, Agconflo shall keep it on each pass on which that instance reached that ending and on no other.

   Written ``after = [{ from = "judge", ending = "none" }]``
   (``DEC_ORDER_AFTER_AN_ENDING``). An order naming the instance alone is kept
   on its every pass, whichever ending it reached. An ending only an order
   names is taken: a run goes on from there. Refused before the run: an
   ending the instance's node type does not declare.

.. feat_arch:: An order's ending is read, checked and followed where the order is
   :id: ARCH_ORDER_AFTER_AN_ENDING
   :realises: FEAT_ORDER_AFTER_AN_ENDING
   :uses: COMP_TOPOLOGY_READER, COMP_TOPOLOGY_WRITER, COMP_WIRING_VALIDATOR, COMP_RUN_SCHEDULER, COMP_COMMAND_LINE
   :statement: Agconflo shall allocate keeping an order at an ending to the topology reader and writer, the wiring validator, the run scheduler and the command line.

   - The topology reader and writer read and write the ending beside the
     order.
   - The wiring validator refuses one not declared, and counts the ending
     taken.
   - The run scheduler keeps the order on that ending's passes.
   - The command line prints it with the structure.

.. feat_req:: A run ends where a router takes a branch the workflow ends on
   :id: FEAT_RUN_ENDS_ON_A_BRANCH
   :derived_from: STKH_WORKFLOW_ENDS_IN_NAMED_WAYS, STKH_ROUTING
   :ears_pattern: event
   :verification_method: test
   :statement: When a router takes a branch that one of its workflow's endings names, Agconflo shall end the run at that ending, its result the context the router was given for the input the ending names.

   Written ``endings = { stop = { from = "ask", branch = "stop", input =
   "failed" } }`` (``DEC_WORKFLOW_ENDS_ON_A_BRANCH``), the router a script's or
   a person's. It ends as at any ending (``FEAT_RUN_ENDS_AT_A_NAMED_ENDING``),
   an invoking step going on along it. Refused before the run: a branch or
   an input the router does not declare, a branch of what is no router, one
   that names instances (``DEC_ENDING_BRANCH_NAMES_NO_INSTANCE``), and two
   endings on one branch.

.. feat_req:: A route may name a branch in place of its instances
   :id: FEAT_BRANCH_TAKEN_BY_NAME
   :derived_from: STKH_ROUTING
   :ears_pattern: event
   :verification_method: test
   :statement: When a router's activation names a branch its instance declares, Agconflo shall go on as where it names that branch's instances and hold in the run's record which branch naming none was taken.

   Written ``host.route("stop")`` in a script and ``stop`` in a person's answer
   (``DEC_BRANCH_TAKEN_BY_ITS_NAME``). Two branches naming no instance, one of
   them a workflow's ending, are told apart by nothing else. Refused: a name
   the instance does not declare, no name at all where more than one branch
   names no instance, and before the run, where the workflow ends on a
   branch of the router, a branch naming none called as an instance another
   names.

.. feat_arch:: An ending on a branch is read and checked with the workflow's endings and reached by the run
   :id: ARCH_ENDING_ON_A_BRANCH
   :realises: FEAT_RUN_ENDS_ON_A_BRANCH
   :uses: COMP_TOPOLOGY_READER, COMP_TOPOLOGY_WRITER, COMP_WIRING_VALIDATOR, COMP_WORKFLOW_RUN, COMP_PROJECT_READER, COMP_COMMAND_LINE
   :statement: Agconflo shall allocate ending a run on a router's branch to the topology reader and writer, the wiring validator, the workflow run, the project reader and the command line.

   - The topology reader and writer read and write the branch and the input
     of an ending.
   - The wiring validator refuses a branch no run could end on.
   - The workflow run ends when the router takes the branch.
   - The project reader holds the input's type to an invoking node type's
     output, and the command line prints the branch with the structure.

.. feat_arch:: A branch's name is taken by the host and the runner, resolved by the run and kept by the record
   :id: ARCH_BRANCH_TAKEN_BY_NAME
   :realises: FEAT_BRANCH_TAKEN_BY_NAME
   :uses: COMP_WIRING_VALIDATOR, COMP_WORKFLOW_RUN, COMP_RUN_RECORD, COMP_SCRIPT_HOST, COMP_RUNNER
   :statement: Agconflo shall allocate taking a branch by its name to the wiring validator, the workflow run, the run record, the script host and the runner.

   - The wiring validator refuses a name that could mean an instance.
   - The workflow run takes the branch named, and the run record holds one
     naming no instance.
   - The script host reports the name a script or a person gave.
   - The runner hands back the names a person may give, and answers with a
     default's.

.. feat_req:: A list gone through gives each ending it goes on at the parts that ended there
   :id: FEAT_LIST_GOES_ON_AT_NAMED_ENDINGS
   :derived_from: STKH_ITEMS_APART_BY_ENDING
   :ears_pattern: event
   :verification_method: test
   :statement: When every part of a list has ended at an ending the list goes on at, Agconflo shall give what takes each such ending the outputs of the parts that ended there, in the parts' order, and a list of none where none did.

   Written ``item = { from = "rules", each = true, goes_on = ["broken"] }``
   (``DEC_LIST_GOES_ON_AT_NAMED_ENDINGS``); the node type's first ending needs
   no naming. All are given on one pass
   (``DEC_LIST_GONE_THROUGH_ENDS_TOGETHER``): a step may read two, an order
   after one is kept there, and a workflow passes on one of them. A list with
   no part is gone through. Refused before the run: ``goes_on`` without
   ``each``, naming no ending, one twice, the first or one the node type does
   not declare; two of a workflow's endings passing on endings made together;
   two of them in one ``either``.

.. feat_req:: A list no ending stops is taken in rounds, each ending given every round's parts so far
   :id: FEAT_LIST_NEVER_STOPPING_IN_ROUNDS
   :derived_from: STKH_ITEMS_NAMED_BY_RESULTS, STKH_ITEMS_APART_BY_ENDING
   :ears_pattern: event
   :verification_method: test
   :statement: When a list going on at every ending of its instance's node type is taken in rounds, Agconflo shall go round as for a step ending one way and give what takes each ending the parts that ended there in every round so far.

   ``DEC_LIST_NEVER_STOPPING_IS_NO_FORK``. The step making the list may read
   one of the endings back, its first context declared. With one ending the
   list stops at, ``rounds`` is refused, as the loop is a fork's.

.. feat_arch:: The endings a list goes on at are read, checked, followed and recorded where its parts are
   :id: ARCH_LIST_GOES_ON
   :realises: FEAT_LIST_GOES_ON_AT_NAMED_ENDINGS, FEAT_LIST_NEVER_STOPPING_IN_ROUNDS
   :uses: COMP_TOPOLOGY_READER, COMP_TOPOLOGY_WRITER, COMP_WIRING_VALIDATOR, COMP_RUN_SCHEDULER, COMP_WORKFLOW_RUN, COMP_RUN_RECORD, COMP_COMMAND_LINE
   :statement: Agconflo shall allocate a list going on at named endings to the topology reader and writer, the wiring validator, the run scheduler, the workflow run, the run record and the command line.

   - The topology reader and writer read and write ``goes_on``.
   - The wiring validator refuses an ending a list cannot be said to go on
     at, and workflow endings made together.
   - The run scheduler offers the next part, puts every such ending on the
     pass the list was gone through on, and gives each its parts.
   - The workflow run has a composition made for each, and the run record
     holds them.
   - The command line prints the endings with the structure.

.. feat_req:: A list is taken no further than the most parts its binding names, and that is said
   :id: FEAT_LIST_TAKEN_SHORT
   :derived_from: STKH_LIST_TAKEN_SHORT
   :ears_pattern: event
   :verification_method: test
   :statement: When a binding names the most parts of its list it takes, Agconflo shall take no part past that many of the first and say on standard error and in the run's record how many of how many it took where it left any.

   Written ``finding = { from = "findings", each = true, most = 3 }``
   (``DEC_LIST_TAKEN_SHORT_BY_ITS_BINDING``). It narrows
   ``FEAT_EACH_PART_ON_A_PASS`` where a workflow asks for it. A list of as many
   parts or fewer is taken whole and nothing is said, and so is nothing of one
   a part stopped before. Refused before the run: ``most`` without ``each``,
   below 1, and beside ``rounds``.

.. feat_arch:: A list's most is read with its binding, kept by the scheduler and told from the records
   :id: ARCH_LIST_TAKEN_SHORT
   :realises: FEAT_LIST_TAKEN_SHORT
   :uses: COMP_TOPOLOGY_READER, COMP_TOPOLOGY_WRITER, COMP_RUN_SCHEDULER, COMP_RUN_RECORD, COMP_RUNNER, COMP_COMMAND_LINE
   :statement: Agconflo shall allocate taking a list short to the topology reader and writer, the run scheduler, the run record, the runner and the command line.

   - The topology reader and writer read and write ``most``, the reader
     refusing it where it says nothing.
   - The run scheduler offers no part past it.
   - The run record holds how much was taken, and the runner hands it back
     from the records of a run and of those it invoked.
   - The command line tells it, and prints ``most`` with the structure.

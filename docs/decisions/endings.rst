=======================================
Decisions on a workflow's named endings
=======================================

How a workflow ends in one of several named ways, and how the instance
invoking it goes on along the one reached (Felix-Ruh/agconflo-issues#62).
All seven were taken on 2026-12-20 in ``PR_160``, on the measurement of
``EVD_INVOKED_ENDING_EARLY_FAILS``; the last supersedes the signature of one
designated output.

.. dec:: A workflow names its endings, each by what ends a run there
   :id: DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW
   :dec_status: proposed
   :decided_on: 2026-12-20
   :decided_in: PR_160
   :supported_by: EVD_INVOKED_ENDING_EARLY_FAILS
   :statement: Agconflo shall read a workflow's endings from one key naming each ending and the instance whose output, or the named ending of an invoked instance, ends a run there.

   Written ``endings = { committed = "push", not_shown = { from = "phase1",
   ending = "not_shown" } }`` in place of ``output``, which stays for a
   workflow ending one way (``DEC_ONE_OUTPUT_KEY``); an entry's table may
   carry a ``label`` as an order's does. The board's endings sit after a
   step ("ends 0: committed") or on a fork's route inside a phase, each
   phase a workflow the top one invokes, whose ending the top one passes
   on.

   The alternatives lose:

   - **On the instance, as ``ends = "committed"``.** An ending passed on
     from an invoked instance has no instance of its own, and a
     workflow's ways out would be read off every instance.
   - **An ending as an instance with no node type**, carrying what it is
     given: a kind of instance the engine runs without behaviour, for
     what a key says.
   - **``output`` kept beside the endings as one more.** Two keys for one
     fact.

.. dec:: A node type's endings are branches its instance takes with its output
   :id: DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE
   :dec_status: proposed
   :decided_on: 2026-12-20
   :decided_in: PR_160
   :supported_by: EVD_INVOKED_ENDING_EARLY_FAILS
   :statement: Agconflo shall run an instance whose node type declares endings as a router of those endings making its output on each pass, and give a binding naming one of them that output on the passes ending there.

   Written ``endings = ["committed", "not_shown"]`` beside ``output`` in
   the node type, and ``{ from = "phase1", ending = "not_shown" }`` in a
   binding. As for an instance declaring its failure
   (``DEC_PASS_FAILURE_A_BRANCH``), the readers of each ending lie on
   that ending's passes, and ``either`` meets them. A node type invoking
   a workflow declares that workflow's endings.

   The alternatives lose:

   - **``branches`` on the invoking instance, each naming instances.**
     They would be given the router's inputs
     (``DEC_ROUTER_OUTPUT_IS_ITS_DECISION``), not what the invoked run
     ended with.
   - **A binding by name taking every ending.** A reader of "committed"
     would run where the phase ended "not shown".

.. dec:: A run ends at the first of its endings made, named
   :id: DEC_RUN_ENDS_AT_A_NAMED_ENDING
   :dec_status: proposed
   :decided_on: 2026-12-20
   :decided_in: PR_160
   :statement: Agconflo shall end a run of a workflow declaring endings at the first of them made, its result that ending's output and the ending named with it.

   As a run completes on its designated output whatever else has not run
   (``DEC_COMPLETION_IS_DESIGNATED_OUTPUT``). A workflow without endings
   ends as it does, its one way unnamed. The board's "then: the run
   fails" is a failure and not an ending.

   The alternatives lose:

   - **The run going on until nothing can run, its last ending counted.**
     A run would go on past where its workflow said it ends.
   - **An ending ending the run as failed, with its name.** The run would
     read as broken where it decided as designed, as
     ``DEC_BOARD_ENDINGS_GIVEN_STATUS_BY_THE_LAUNCHER`` found.

.. dec:: A part ending other than at its node type's first ending stops its list
   :id: DEC_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST
   :dec_status: proposed
   :decided_on: 2026-12-20
   :decided_in: PR_160
   :statement: Agconflo shall gather the parts of a list while each ends at the first ending its node type declares, and end the pass at another with the output of the first part ending there, running no later part.

   The board leaves the failed tests' loop by "code wrong" and the
   hypotheses' loop by "the change's own" at the first item found so, to
   "What went wrong?"; the first ending declared is the loop's way on, its
   results gathered.

   The alternatives lose:

   - **Every part run and the pass gathered, each part's ending kept in
     its text.** The loop would go on past a part that ended it, and a
     step after it would read endings back out of text.
   - **The pass ending where most parts ended.** No ending outweighs
     another, and one "code wrong" is the board's exit.

.. dec:: A script returns its ending's name after its output
   :id: DEC_SCRIPT_RETURNS_ITS_ENDING
   :dec_status: proposed
   :decided_on: 2026-12-20
   :decided_in: PR_160
   :statement: Agconflo shall take the ending of a scripted step whose node type declares endings from the name its script returns after its output, and fail the step on a name its node type does not declare.

   Written ``return host.text(host.output, verdict), "code_wrong"``. A
   router's script names its route and returns nothing
   (``DEC_CHANGE_HOST_ROUTE_NAMED``); a step with endings returns both,
   in the one place a script hands back what it made.

   The alternatives lose:

   - **A host function naming the ending before the script returns.** A
     second place the step's result is said, which a script could call
     twice or forget.
   - **The ending read from the output's text.** A model's text would
     decide the route by its wording.

.. dec:: The ending is named beside the result, which stands alone on standard output
   :id: DEC_ENDING_NAMED_BESIDE_THE_RESULT
   :dec_status: proposed
   :decided_on: 2026-12-20
   :decided_in: PR_160
   :statement: Agconflo's command line shall print a run's result alone on standard output and name the ending it reached on standard error and in the run's record.

   A launcher reads the ending from the record and gives it the status
   the board writes beside it
   (``DEC_BOARD_ENDINGS_GIVEN_STATUS_BY_THE_LAUNCHER``); a resume of a
   finished record ends at the same ending. The record names the ending
   of each output an instance with endings made, at record version 14.

   The alternatives lose:

   - **The ending as standard output's first line.** Standard output
     holds what the run produced and nothing else
     (``DEC_RESULT_ON_STANDARD_OUTPUT``), which a script reading a result
     relies on.
   - **An exit status for each ending.** It would collide with
     Agconflo's own, 3 for a step awaiting a person.
   - **Standard error alone.** A launcher would parse text written for a
     person.

.. dec:: A workflow's signature is its unbound parameters and one output or its endings
   :id: DEC_SIGNATURE_WITH_ENDINGS
   :dec_status: proposed
   :decided_on: 2026-12-20
   :decided_in: PR_160
   :supersedes: DEC_SIGNATURE_IS_WHAT_NOTHING_BINDS
   :supported_by: EVD_INVOKED_ENDING_EARLY_FAILS
   :statement: Agconflo shall take a workflow's signature to be the typed parameters of its nodes that nothing binds and exactly one designated output or the endings it names in its place.

   The parameters are as ``DEC_SIGNATURE_IS_WHAT_NOTHING_BINDS`` read them.
   Its "exactly one designated output" made a workflow ending early fail the
   step invoking it (``EVD_INVOKED_ENDING_EARLY_FAILS``); a workflow naming
   its endings declares its result as one designating an output does, each
   ending's instance named by its author, and a caller binds to each ending
   (``DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE``). Each global its nodes read and
   no instance of it supplies is given beside the parameters, under its type
   (``DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT``).

   The alternative loses:

   - **The endings kept outside the signature,** the workflow still
     designating one output and saying its ending beside it. Which output a
     workflow ends with would then differ from what its signature says.

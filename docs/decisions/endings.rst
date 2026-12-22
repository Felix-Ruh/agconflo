=======================================
Decisions on a workflow's named endings
=======================================

How a workflow ends in one of several named ways, and how the instance
invoking it goes on along the one reached (Felix-Ruh/agconflo-issues#62).
The first seven were taken on 2026-12-20 in ``PR_160``, on the measurement of
``EVD_INVOKED_ENDING_EARLY_FAILS``; the last of them supersedes the signature
of one designated output. The ten after them were taken on 2026-12-21 in
``PR_168``: an ending that lets a list go on, one on a router's branch, an
order after one, and a list taken no further than its first parts
(Felix-Ruh/agconflo-issues#71).

.. dec:: A workflow names its endings, each by what ends a run there
   :id: DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW
   :dec_status: accepted
   :decided_on: 2026-12-22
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

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A node type's endings are branches its instance takes with its output
   :id: DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE
   :dec_status: accepted
   :decided_on: 2026-12-22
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

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A run ends at the first of its endings made, named
   :id: DEC_RUN_ENDS_AT_A_NAMED_ENDING
   :dec_status: accepted
   :decided_on: 2026-12-22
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

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A part ending other than at its node type's first ending stops its list
   :id: DEC_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST
   :dec_status: superseded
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
   :dec_status: accepted
   :decided_on: 2026-12-22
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

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The ending is named beside the result, which stands alone on standard output
   :id: DEC_ENDING_NAMED_BESIDE_THE_RESULT
   :dec_status: accepted
   :decided_on: 2026-12-22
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

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A workflow's signature is its unbound parameters and one output or its endings
   :id: DEC_SIGNATURE_WITH_ENDINGS
   :dec_status: accepted
   :decided_on: 2026-12-22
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

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A list goes on past a part ending at an ending its binding names
   :id: DEC_LIST_GOES_ON_AT_NAMED_ENDINGS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_168
   :supported_by: EVD_LIST_STOPS_AT_A_JUDGED_ITEM
   :supersedes: DEC_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST
   :statement: Agconflo shall go on with a list past a part ending at its node type's first ending or at one its binding names as going on, and end its pass at any other with that part's output, running no later part.

   Written ``item = { from = "rules", each = true, goes_on = ["broken"] }``.
   Which endings leave a loop is the loop's to say: the same step judging one
   item may stop one list at "broken" and sort another by it. What
   ``DEC_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST`` decided holds where nothing
   is named, so no workflow written before changes. Its rejected alternative
   "every part run" was rejected for a list one part ends; where every item
   is to be judged, the list stopping there is the defect
   (``EVD_LIST_STOPS_AT_A_JUDGED_ITEM``).

   The alternatives lose:

   - **On the node type, beside its endings.** The type would say how it is
     used in a list, and a type used in two lists could not differ.
   - **Every ending going on, and one that stops named instead**
     (``stops_at``). Every list with endings written so far would change.
   - **The first ending named as going on too.** It always does, so naming
     it says nothing; refused, as a reader would take the others for
     stopping.
   - **The items' endings written into their texts**, one ending for all. A
     step after the list would read endings back out of text.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A list gone through ends at its first ending and at every one it goes on at together
   :id: DEC_LIST_GONE_THROUGH_ENDS_TOGETHER
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_168
   :supported_by: EVD_LIST_STOPS_AT_A_JUDGED_ITEM
   :statement: Agconflo shall make, once a list was gone through, the outputs of the parts that ended at its first ending and at each it goes on at on one pass, each composed in the parts' order and with no part where none ended there.

   The readers of all of them lie on the passes the first ending's lie on
   (``DEC_PASS_CLOCKS``): one step may read two, an order after one is kept
   where the list was gone through, and two of them in one ``either`` are
   refused as made on one pass. A part ending at any other ending is a
   branch of its own, as before. A list with no part ends the same way, each
   ending with no part, so what reads the kept items part by part runs for
   none and gives back none. An ending named as going on that nothing reads
   is no defect, naming it saying it is meant; the first one is taken where
   any of them is, a run going on from there.

   The alternatives lose:

   - **Each ending made only where a part ended there.** A step reading two
     would wait for ever where one had none, and a step after "kept" would
     not run where nothing was kept: the branch taken would turn on the
     items, and ``check`` could not tell which steps run.
   - **One composition, each part's ending beside it.** A new kind of
     context, or endings read back out of text.
   - **The passes of a reader counted by the parts ending there.** A list
     is taken part by part by its reader already, with ``each = true``.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A list no ending stops is no fork, and may be taken in rounds
   :id: DEC_LIST_NEVER_STOPPING_IS_NO_FORK
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_168
   :supported_by: EVD_LIST_STOPS_AT_A_JUDGED_ITEM
   :statement: Agconflo shall take an instance whose list goes on at every ending of its node type as no fork, put what takes its endings on its own passes, and let that list be taken in rounds.

   ``DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE`` runs an instance with endings as a
   router of them, and a loop through a router takes no ``rounds``, as the
   router ends it. Where no ending stops the list there is one way on from
   it, so nothing is chosen: the loop ends as any does that no router is on,
   on a list with no part or at its cap
   (``DEC_ROUNDS_END_ON_AN_EMPTY_LIST``), and each ending is given every
   round's parts so far, as one output is
   (``DEC_ROUNDS_GIVE_EVERY_PART_SO_FAR``). The need was met while a
   development workflow's documents were written: a loop asking what each
   round's items came to, and reading one kind back.

   The alternatives lose:

   - **Rounds on every list with endings.** Where a part stops the list, the
     round is left half gone through, and whether the rounds go on would
     have to be said by a second rule beside the ending's readers.
   - **Kept a fork, with rounds let through one branch of it.** The passes
     of a cycle and of a branch are of two kinds (``DEC_PASS_CLOCKS``), and a
     cycle on one branch is what a router's loop is.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A workflow ends on a router's branch, given one of the router's inputs
   :id: DEC_WORKFLOW_ENDS_ON_A_BRANCH
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_168
   :supported_by: EVD_NO_ENDING_ON_A_BRANCH
   :statement: Agconflo shall end a run at an ending naming a router and one of its branches when the router takes that branch, its result the context the router was given for the input that ending names.

   Written ``endings = { stop = { from = "ask", branch = "stop", input =
   "failed" } }``. A router makes no context
   (``DEC_ROUTER_PASSES_ON_ITS_INPUTS``), so the ending names which of its
   inputs the run ends with, as a binding after a router does
   (``DEC_ROUTED_INPUT_BOUND_BY_TABLE``). Where a person's "stop" ends a
   workflow, no step is left whose only work is to end.

   The alternatives lose:

   - **A step on the branch passing its input on.** A step that does
     nothing, in every place a question can be answered "stop", which its
     author has to write and name.
   - **The input left out where the router has one.** An input added to the
     router later would change what the document means, or refuse it.
   - **The branch's name as the result.** The run's result would be a
     context nothing made, which the engine makes none of.
   - **The router keyed by the ending in its branches** (``stop = "ends"``).
     A workflow's endings would be found in two places.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A branch a workflow ends on names no instance
   :id: DEC_ENDING_BRANCH_NAMES_NO_INSTANCE
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_168
   :statement: Agconflo shall refuse a workflow ending on a router's branch that names instances.

   A run ends at the first ending made before anything else is offered
   (``DEC_RUN_ENDS_AT_A_NAMED_ENDING``), so an instance on that branch could
   never run: the document would say something no run does.

   The alternatives lose:

   - **The branch's instances run first, then the end.** What "first" is
     would turn on what they lead to, and a workflow that ends after a step
     names that step's output as its ending already.
   - **The instances left unrun without a word.** As a step after an
     ending is today, but that step may run on another branch; these never
     do.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A route may name a branch, where its instances cannot say which it is
   :id: DEC_BRANCH_TAKEN_BY_ITS_NAME
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_168
   :supported_by: EVD_NO_ENDING_ON_A_BRANCH
   :statement: Agconflo shall take a branch a router's script names as a string, or a person's answer names where it is no route of instances, as a route naming that branch's instances, and refuse a name its instance does not declare.

   Written ``host.route("stop")`` beside ``host.route({ "drafter" })``, and
   ``--route stop`` or the line ``stop`` beside an instance's name.
   ``DEC_ROUTER_BRANCHES_DECLARED`` turned naming the branch down "for a name
   the run can find from the instances"; two branches naming none, one
   ending the workflow, are found by nothing but their names. Its statement
   stands: a route of instances is still one of the declared sets. Naming
   nothing takes the one branch naming none where there is one, goes nowhere
   where there is none, as before, and is refused where there are more. Two
   branches naming none stay refused where the workflow ends on neither, as
   both go nowhere. A person is told the names of the branches naming none
   with the instances they may answer with.

   The alternatives lose:

   - **A new option for a person's answer** (``--branch``). A second way to
     answer one question, and none for a line on standard input.
   - **A string in the list of instances meaning a branch.** ``{ "a" }``
     names the instance ``a`` today, and a branch called ``a`` beside it
     would change what a script says; the script says which it means.
   - **A person's name taken for a branch first.** A workflow whose branch
     is called as another branch's instance would route otherwise than it
     does today. Instances come first, and a workflow ending on a branch is
     refused where a branch naming none is called as an instance another
     names.
   - **Every branch always named, never its instances.** Every script,
     answer and record that routes would change.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: An order may name the ending it is kept on
   :id: DEC_ORDER_AFTER_AN_ENDING
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_168
   :supported_by: EVD_ORDER_KEPT_AT_EVERY_ENDING
   :statement: Agconflo shall keep an order naming an ending of the instance it comes after on the passes on which that instance reached that ending, and one naming the instance alone on every pass of it.

   Written ``after = [{ from = "judge", ending = "none" }]``. The order's
   passes are those of a binding taking that ending
   (``DEC_ORDER_WAITS_AS_A_BINDING``), so an instance ordered after an
   ending never reached never runs, and one ordered after an ending its list
   goes on at runs where the list was gone through. Such an order takes the
   ending: a step runs from there, so no run is left there with nothing to
   do. An order naming the instance alone means what it meant: every pass,
   whichever ending it reached.

   The alternatives lose:

   - **An order by name refused after an instance with endings**, as a
     binding is. A binding by name would hand on either ending's output as
     one; an order hands on nothing, and "after it, however it ended" is an
     order someone may mean.
   - **A binding whose context the later step leaves unread.** Refused
     unless its type declares a parameter for it, and then an order hidden
     in data (``DEC_ORDER_WAITS_AS_A_BINDING``).
   - **Several orders after one instance, one for each ending.** One name
     stays named once (``CREQ_VALIDATOR_ORDER_ONCE``); two endings share no
     pass, unless one list goes on at both, where one order says it.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The most parts taken of a list are declared on the binding taking them
   :id: DEC_LIST_TAKEN_SHORT_BY_ITS_BINDING
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_168
   :supported_by: EVD_LIST_STOPS_AT_A_JUDGED_ITEM
   :statement: Agconflo shall take of a list whose binding names the most parts it takes that many of the first parts and leave the rest, saying so in the run's record and on standard error.

   Written ``finding = { from = "findings", each = true, most = 3 }``. The
   list is taken as it was made, and its maker decides its order. A list of
   as many parts or fewer is taken whole and nothing is said; one a part
   stops is left there, which its ending says. Below 1 and without ``each =
   true`` it is refused, and beside ``rounds``: the rounds end on a list with
   no part or at their own cap (``DEC_ROUNDS_END_ON_AN_EMPTY_LIST``), and a
   round's list cut short would leave new items unworked while the next
   round's list no longer names them.

   The alternatives lose:

   - **The step making the list told to give no more.** A model gives four
     where three were asked for, and a script cutting the list says so to
     nobody.
   - **The run failing on a longer list.** The items taken are worked for
     nothing, and the workflow asked for the first ones.
   - **The rest dropped without a word.** What was found and left would be
     lost unseen.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The record says what a list came to and which branch naming no instance was taken
   :id: DEC_RECORD_HOLDS_WHAT_A_LIST_CAME_TO
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_168
   :supported_by: EVD_NO_ENDING_ON_A_BRANCH
   :statement: Agconflo shall record with a gathering the composition of each ending its list goes on at and the parts taken of those the list held where it was taken short, and with a route naming no instance the branch it took, at record version 15.

   ``going_on = { broken = "14" }`` and ``short = { taken = "3", of = "5" }``
   beside ``gathered``, and ``branch = "stop"`` beside ``route = []``. The
   record cannot stay as it is: a resumed source issues no recorded
   identifier again, so each composition is recorded as the one gathering
   is (``DEC_RECORD_HOLDS_GATHERINGS``), and ``route = []`` does not say
   which of two branches naming none was taken. The parts taken follow from
   the workflow, and are written for whoever reads the record; a resume
   refuses a record saying otherwise than the run would. An order's ending
   needs nothing recorded. A reader of version 14 would not know the keys,
   so the version moves.

   The alternatives lose:

   - **One event for each composition.** They are made together, and a
     record cut between two would hold a pass half made.
   - **The branch recorded with every route.** Every other route's
     instances say it already (``DEC_ROUTE_RECORDED_ALONE``).

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A list taken short is told from the records once the run stops
   :id: DEC_SHORT_LIST_TOLD_WHERE_THE_RUN_STOPS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_168
   :statement: Agconflo shall tell every list a run and the runs it invoked took short, read from their records, each time that run stops, naming each by the path of its instance with the parts taken and held.

   Read from what the records hold, a list taken short before a person was
   asked is told again beside the result, where whoever reads the result
   reads it. A workflow no binding of which names a most reads nothing
   again.

   The alternatives lose:

   - **Told as it happens.** Nothing else of a run is told while it runs,
     and a run answered in five processes would tell it in the first alone.
   - **Told by the top run alone, of its own lists.** A list inside an
     invoked workflow would be cut unseen.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

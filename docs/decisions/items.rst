========================================================
Decisions on running a step once for each item of a list
========================================================

How a workflow says that a step runs once for each item of a list, and what the
engine does to run it (``STKH_EACH_ITEM``). They were planned and measured on a
prototype on 2026-12-17 (Felix-Ruh/agconflo-issues#2) and ruled on by the
coordinating agent of that day's round, to whom the maintainer handed the
decisions evidence or logic can settle. The last five, taken on 2026-12-20
in ``PR_159`` (Felix-Ruh/agconflo-issues#61), are about a list taken in
rounds, its results naming the items of the next round.

.. dec:: Which input is taken part by part is said on its binding
   :id: DEC_EACH_DECLARED_ON_THE_BINDING
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_122
   :statement: Agconflo shall take the input an instance runs once per part of from a binding declaring each = true, and never infer it from what that input holds.

   Written ``item = { from = "split", each = true }``. A composition cannot by
   itself mean a list: a tool step's output, a prompt a script builds and a
   step's text made of one part are compositions too, so which input is a list
   is said in the workflow document.

   On the instance, as ``each = "item"``, was the alternative: as much to check
   - a parameter named that nothing binds, in the place of two bindings of one
   instance both taken part by part - and further from the edge whose behaviour
   changes. On the node type, it lost because a type declaring a list could only
   be used per item, where running per item is how one instance is wired.

.. dec:: One input of an instance is taken part by part, and only a node's output
   :id: DEC_EACH_ONCE_OF_A_NODE_OUTPUT
   :dec_status: superseded
   :decided_on: 2026-12-17
   :decided_in: PR_122
   :supported_by: EVD_TWO_EACH_SILENTLY_WRONG
   :statement: Agconflo shall let an instance that does not route take at most one input part by part, and that one only from another node's output bound with no input and no first context.

   One list drives an instance's runs. Two taken part by part would need their
   parts paired, the lists of equal length or the shorter one's end decided, or
   every part of one run with every part of the other; no workflow has needed
   either, and left unchecked the second is given whole
   (``EVD_TWO_EACH_SILENTLY_WRONG``).

   A list is checked as one when the node making it reports it
   (``DEC_EACH_TAKES_PARTS_OF_ITS_TYPE``). A router's input passed on and a
   declared first context never are: the first is a text, which has no part,
   and the second may be an argument of the run. Following a router's input
   back to the node that made it, and checking arguments at the start, was the
   alternative: more to build, for a list a node in between can hand on. A
   router's instance run once per part would take a branch per part, where a
   run goes one way.

.. dec:: Each part of a list is given on a pass of its own, nested in the pass the list was made on
   :id: DEC_EACH_PART_ON_A_PASS
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_122
   :supersedes: DEC_LIST_HANDLED_IN_ONE_NODE
   :supported_by: EVD_EACH_HAND_LOOP_REMEASURED, EVD_EACH_PART_PROTOTYPE
   :statement: Agconflo shall run an instance taking an input part by part once for each part, part k given on the k-th of passes of its own nested in the pass the list was made on, its other inputs read from that pass.

   A workflow was shown to need it (``STKH_EACH_ITEM``): a list gone through
   by hand cost 4n + 2 activations and ran its body once on an empty list
   (``EVD_EACH_HAND_LOOP_REMEASURED``); taken part by part, n + 1 and none for
   an empty list (``EVD_EACH_PART_PROTOTYPE``). The node handling the whole
   list in its script, ``DEC_LIST_HANDLED_IN_ONE_NODE``, gave way: nothing in
   the document says it, one item's calls spend the whole call limit, and its
   items can never run side by side (Felix-Ruh/agconflo-issues#11).

   Read so, every requirement of passes stays literally true: an instance is
   offered when its inputs hold a context on its pass, and the binding taken
   part by part holds part k on pass k; its readers read the outputs of those
   passes, composed (``DEC_GATHERING_COMPOSED_BY_THE_CALLER``). Lustre's
   ``map`` iterator is the same idea over arrays; passes are used instead
   because the clock and the record already speak of them.

   Lost: a nested clock on which the instances after it run per item too,
   which changes the clock and its pairing rules for chains a workflow
   invoked per item already gives; a script calling a node type per part,
   which the document would not show and which still runs for an empty list;
   and the runner splitting per item, which decides nothing about what
   activates (``DEC_RUN_IS_DRIVEN``).

.. dec:: The run asks for a gathering and its caller composes it
   :id: DEC_GATHERING_COMPOSED_BY_THE_CALLER
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_122
   :statement: Agconflo shall have a run hand its caller each gathering due and take the composition its caller makes from its own source of identifiers, and on resume take the recorded composition after checking it.

   It follows ``DEC_RUN_IS_DRIVEN``: the run says what is due and its caller
   does it, as for an activation, and the caller is what holds the source of
   identifiers. A resumed source cannot issue a recorded identifier again, so
   a resume takes the recorded composition rather than making it anew
   (``DEC_RECORD_HOLDS_GATHERINGS``).

   Lost: the run owning or borrowing a source in every step, which changes
   about sixty places and still needs the recorded path for a resume; a
   gathering performed as an activation of the node's own performer, which
   spends a step on an empty list and hands a tool, a person or an invoked
   workflow a step that is no work; and a gathering node the author writes,
   two instances for each list.

.. dec:: A gathering is no activation: it is not counted and has no number
   :id: DEC_GATHERING_UNCOUNTED
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_122
   :statement: Agconflo shall count a gathering against no budget, give it no activation number, and hand it over before checking the budget.

   Nothing is performed in a gathering, and an empty list must cost nothing
   (Felix-Ruh/agconflo-issues#2: "an empty list gives an empty result and no
   activation"). Activation numbers name an invoked run's record, and a test
   of nested loops holds them literally, so a gathering numbered would move
   them for workflows that take nothing part by part. Checked before the
   budget, so a run whose budget allowed exactly its last part completes
   rather than ending over budget with nothing left to do.

.. dec:: An instance is gathered again only once something has been made since
   :id: DEC_NO_GATHERING_WITHOUT_PROGRESS
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_122
   :supported_by: EVD_GATHERING_CYCLE_SPINS
   :statement: Agconflo shall not gather an instance again until an activation's output or route has been accepted since its last gathering.

   A cycle on which every instance takes an empty list part by part made
   gatherings and nothing else, for ever: never counted, never quiescent
   (``EVD_GATHERING_CYCLE_SPINS``). With this rule the run then quiesces or
   completes. Counting gatherings was the alternative, lost with
   ``DEC_GATHERING_UNCOUNTED``; a wiring defect for such a cycle would need
   the clock's own reading of cycles and is less exact.

.. dec:: The results are joined as the list was
   :id: DEC_GATHERED_WITH_THE_LIST_SEPARATOR
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_122
   :statement: Agconflo shall join the outputs of an instance taken part by part with the separator of the list it took.

   A list is a composition (``DEC_EACH_TAKES_PARTS_OF_ITS_TYPE``), so it always
   has one, and a list of lines gives back its results one a line. Lost: no
   separator, which runs the results together when rendered; a fixed line end,
   a value with no reason; a key on the binding, more to write for nothing a
   workflow needs.

.. dec:: A list is a composition whose parts are of the type its reader takes
   :id: DEC_EACH_TAKES_PARTS_OF_ITS_TYPE
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_122
   :supported_by: EVD_TEXT_TAKEN_PART_BY_PART_GIVES_NOTHING
   :statement: Agconflo shall take as a list only a composition all of whose parts are of the type of the parameter taking it part by part, checked when the node making it reports it.

   The binding's type rule stays: the list's declared type is the parameter's.
   A text has no part and gave nothing, silently
   (``EVD_TEXT_TAKEN_PART_BY_PART_GIVES_NOTHING``), and a part of another type
   would reach a typed parameter. The output of an instance that itself takes
   an input part by part is one part of its gathering, of the type its node
   type declares, and is not checked; its gathering is the list its readers
   take. Lost: no check, and a separate type of the parts declared on node
   types, a new declaration for nothing a workflow needs.

.. dec:: A record holds each gathering as an event naming its composition
   :id: DEC_RECORD_HOLDS_GATHERINGS
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_122
   :statement: Agconflo shall record each gathering as an event naming the instance and the composition, the composition held as any context, the activations of the parts recorded as any activation, and write the record at version 11.

   No item's index is written: each part's activation names the part it was
   given, and only one activation is outstanding at a time, so the order is
   the events'. An index is for when items run side by side and their outputs
   arrive out of order (Felix-Ruh/agconflo-issues#11). A reader of version 10
   would not know the event, so the version moves, as it moved for routes.

.. dec:: An item's failure is its result only where the binding taking the list says so
   :id: DEC_ITEM_FAILURE_DECLARED_ON_THE_BINDING
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_125
   :supported_by: EVD_ITEM_FAILURE_ENDS_THE_LIST
   :statement: Agconflo shall take an item's failure as that item's result only where the binding taking the list part by part names, as failed, the type of a failed part.

   Planned in Felix-Ruh/agconflo-issues#33 and approved by the maintainer on
   2026-12-17: "note the gaps for later. then proceed with the plan as you
   proposed". Written ``item = { from = "split", each = true, failed =
   "unchecked" }``: where the list is taken is where its items are told
   apart, and one binding of an instance takes parts
   (``DEC_EACH_OF_AN_OUTPUT_OR_AN_ARGUMENT``).

   Said where a workflow is invoked was the alternative, and lost twice: the
   step's output would be a failure where its readers take the type its node
   type declares, and a script failing inside an item, with no workflow
   invoked, would not be covered. A failure branch on any step, meeting the
   step's readers again through ``either`` (``DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON``),
   was the other: it makes a failing instance a router in the clock, as large
   a change again as the one that brought ``either``, for a need only lists
   have shown; it can still come beside this one, as a repetition's pass may
   need it (Felix-Ruh/agconflo-issues#39).

.. dec:: A failed item is given back as a text of its own type in its part's place
   :id: DEC_FAILED_ITEM_A_PART_OF_ITS_TYPE
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_125
   :supported_by: EVD_ITEM_FAILURE_ENDS_THE_LIST
   :statement: Agconflo shall hold a failed item as a text of the type its binding names, saying the failure, as that part's output, and refuse that type where it is the output's own and a list holding such parts taken part by part again.

   Approved with ``DEC_ITEM_FAILURE_DECLARED_ON_THE_BINDING``. Held as the
   part's output, it is gathered in its place, so the list given back holds
   every item's outcome in order and ``FEAT_EACH_RESULTS_COMPOSED`` stays
   true as written. A script reading the list tells a failure from an output
   by its type, which it reads today (``context:type()``); a composition may
   hold parts of any type (``CREQ_VALUE_DECLARED_TYPE``).

   The failure's text under the output's own type lost: a later step takes it
   for a result, the reason ``FEAT_INVOKED_FAILURE_FAILS_STEP`` fails a step
   rather than answering it with the failure. A mark on every context lost: a
   field in the value, the record and the scripts' view for what a type
   already says. A node turning the failure into the part's output lost: an
   activation and its wiring for what the step reading the list does anyway.
   Two parts' types in one list is why such a list is not taken part by part
   again: no parameter is of both.

.. dec:: An item's failure is an event of the record, taken back on resume
   :id: DEC_FAILED_ITEM_RECORDED
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_125
   :supported_by: EVD_ITEM_FAILURE_ENDS_THE_LIST
   :statement: Agconflo shall record an item's failure as an event naming its instance, its inputs, the failure and the call it was performing, take it back on resume without offering the item again, and write it at a record version of its own.

   Approved with ``DEC_ITEM_FAILURE_DECLARED_ON_THE_BINDING``. Left out, a
   resumed run would work the failed item again and spend again; and what the
   item spent elsewhere, an invoked workflow's activations, is already an
   event before it (``DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION``), so it is
   counted once. The call is named so that a resume reaches the activation
   that failed beneath it before taking the failure. A reader of version 11
   would not know the event, so the version moves to 12.

.. dec:: An item's failure is every failure of its activation but the whole run's
   :id: DEC_ITEM_FAILURE_IS_ITS_OWN
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_125
   :supported_by: EVD_ITEM_FAILURE_KEPT_BUILT
   :statement: Agconflo shall take as an item's failure every failure of its activation but the run's spending limit, a priced call of unknown cost, identifiers run out, an exchange or a resume its record cannot hold, and those reported as the run's.

   Approved with ``DEC_ITEM_FAILURE_DECLARED_ON_THE_BINDING``. The item's own:
   its script's error, its limits of instructions, memory and model calls, its
   output refused, a model call failing, a call it made failing, and a step
   performed elsewhere failing - an invoked workflow failing, stuck, or
   stopped at its own budget (``DEC_INVOKED_ENDING_SETTLES_THE_STEP``). The
   run's: what would fail every item after it as well, or what says the run
   and its record no longer agree. The budget, the run's or the one handed
   on, ends the run before any of this is asked.

   Every failure the item's was the alternative, and lost: the spending limit
   is shared by every run of a tree, and taken as an item's it fails each item
   after the first, each costing a step, before a step outside the list ends
   the run anyway. Only an invoked workflow's failure was the other: a model
   step failing inside an item, with no workflow invoked, would end the run.
   A failure inside an invoked run crosses as its reason, a text
   (``DEC_INVOKED_ENDING_SETTLES_THE_STEP``), so whether it is the run's
   crosses beside it.

.. dec:: Rounds are declared with their cap on the binding taking the list
   :id: DEC_ROUNDS_DECLARED_ON_THE_EACH_BINDING
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_159
   :supported_by: EVD_ROUNDS_NEVER_END
   :statement: Agconflo shall run in rounds the cycle through an instance and the list it takes part by part where that binding declares rounds as the most rounds there may be.

   Written ``item = { from = "candidates", each = true, rounds = 5 }``. The
   board draws six loops as a list step, a "for each" and an arrow back with
   no router (``DEC_BOARD_RECORDED_AS_IT_STANDS``); built so, the cycle
   runs for ever (``EVD_ROUNDS_NEVER_END``). The binding already says which
   input is a list (``DEC_EACH_DECLARED_ON_THE_BINDING``), and the cap is a
   value each loop sets for itself, quality first (#4's ruling 16). One
   binding's rounds go round a cycle: two on one cycle are refused, whose
   cap and whose list end it being unsaid, as the review of ``PR_159``
   found them run with one cap and the other's earlier rounds lost.

   The alternatives lose:

   - **Every list taken part by part on a cycle run in rounds, under one
     cap.** A cap is a value of its loop, and a cycle through a list built
     for another purpose would change meaning unasked.
   - **On the instance.** Further from the edge whose behaviour changes,
     and a second key to check against the binding taking parts.
   - **A router ending the cycle.** A step the board does not draw.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: Rounds end where a round's list has no part, or at the cap, and the engine judges nothing new
   :id: DEC_ROUNDS_END_ON_AN_EMPTY_LIST
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_159
   :statement: Agconflo shall end the rounds on a pass after the first whose list has no part, or once the declared rounds have run, judging no item new or old itself.

   What is new is the list step's to say: it reads what the rounds gave
   back so far and lists what is left, as the board's "new items it saw"
   and "a case it noticed" say. Reaching the cap ends the rounds as an
   empty list would, their results kept; the first pass, whatever its
   list, is a round, so an empty first list gathers an empty composition
   as any list does.

   The alternatives lose:

   - **The engine taking only items whose text no earlier round took.**
     Equal text is not the same item, nor a different text a new one, for a
     model naming a file two ways; and an instance would then not run once
     for each part of its list (``FEAT_EACH_PART_ON_A_PASS``). The cap
     ends a careless list step's rounds either way.
   - **Reaching the cap failing the run, or the instance.** The cap bounds
     work, as the board's other caps do; what the rounds found stands.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: Each round gives every part's output of every round so far
   :id: DEC_ROUNDS_GIVE_EVERY_PART_SO_FAR
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_159
   :statement: Agconflo shall give as the output of an instance taking its list in rounds, on each pass, the outputs of every part of every round so far composed in the parts' order.

   The step answering after research's loop answers from all the facts
   found, not the last query's alone; the list step reads what it has
   already been given back; and a step after the rounds is given every
   round's results, as ``STKH_EACH_ITEM`` gives a list's results back as one
   list in the items' order.

   The alternatives lose:

   - **A round's parts alone.** The step after the loop on the cycle would
     answer from one round, and a step after the rounds would need every
     round's composed apart.
   - **A composition of every round given only after the end.** The steps
     on the cycle would still see one round at a time.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: What reads the rounds from off their cycle is given them once they have ended
   :id: DEC_ROUNDS_READ_ONCE_ENDED
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_159
   :supported_by: EVD_ROUNDS_NEVER_END
   :statement: Agconflo shall give an instance off the rounds' cycle that reads an instance on it that instance's last output on one pass once the rounds have ended, and keep an order after one only then.

   On the passes enclosing the cycle, as an input made on enclosing passes
   is read (``DEC_PASS_CLOCKS``): once at the top of a workflow. The board's
   steps after its loops (the decision, the run of all new tests, the
   evidence recorded) each take the loop's results once. A binding
   declaring its first context gives it on the pass before, as any does
   (``DEC_FIRST_CONTEXT_DECLARED``); the review of ``PR_159`` found such a
   binding given the rounds' output on every pass, its instance run until
   the budget was spent.

   The alternatives lose:

   - **On each pass of the cycle, as today.** Measured: the step after the
     loop never ran, the cycle always ready first; written before it, it
     would run on the first round alone.
   - **A key on the binding of what reads the rounds.** The board draws a
     plain arrow, and a binding into rounds from off their cycle means
     their result whichever way it is written.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The record of a run in rounds holds what any run's holds
   :id: DEC_ROUNDS_KEPT_BY_THE_RECORD_AS_IT_IS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_159
   :statement: Agconflo shall record a run in rounds with the events any run records, the end of its rounds following from them, and keep the record at version 13.

   Each round's activations and gathering are recorded as any; whether a
   pass's list has a part, and how many rounds have run, follow from them.
   A resume of a finished record ends the rounds where the run did, and one
   taken mid-round goes on.

   The alternatives lose:

   - **An event for the end of the rounds.** It restates what the record
     shows, and moves the record to version 14.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

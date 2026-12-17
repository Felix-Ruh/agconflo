========================================================
Decisions on running a step once for each item of a list
========================================================

How a workflow says that a step runs once for each item of a list, and what the
engine does to run it (``STKH_EACH_ITEM``). They were planned and measured on a
prototype on 2026-12-17 (Felix-Ruh/agconflo-issues#2) and ruled on by the
coordinating agent of that day's round, to whom the maintainer handed the
decisions evidence or logic can settle.

.. dec:: Which input is taken part by part is said on its binding
   :id: DEC_EACH_DECLARED_ON_THE_BINDING
   :dec_status: accepted
   :decided_on: 2026-12-17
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
   :dec_status: accepted
   :decided_on: 2026-12-17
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
   :statement: Agconflo shall record each gathering as an event naming the instance and the composition, the composition held as any context, the activations of the parts recorded as any activation, and write the record at version 11.

   No item's index is written: each part's activation names the part it was
   given, and only one activation is outstanding at a time, so the order is
   the events'. An index is for when items run side by side and their outputs
   arrive out of order (Felix-Ruh/agconflo-issues#11). A reader of version 10
   would not know the event, so the version moves, as it moved for routes.

===========================
A workflow repeating itself
===========================

A node activated again on each pass of a repetition, given every input from
the pass it is on, and a workflow whose nodes could not be given that refused
before it runs. Every requirement here derives from ``STKH_REPETITION`` and is
written against the decisions in ``decisions/run`` and ``decisions/workflow``,
which record the model each node's passes are worked out by
(``DEC_PASS_CLOCKS``, ``DEC_CYCLE_STARTED_BY_A_FIRST``).

What decides that a repetition ends is not here: it is a router's, in
``features/routing``, and a repetition no router ends is what the step budget
stops. Nor is a list handled item by item, which one node does by looping
over the list itself (``DEC_LIST_HANDLED_IN_ONE_NODE``).

Each requirement was checked by hand against the two questions every body here
answers: could it be false while its parent holds, and could the parent hold
while it is false? The first three are ``event``, the last ``unwanted``. The
third derives from ``STKH_WIRING_CHECKED`` as well: it is how a
repetition's first pass is given what its later passes are given by the
edges, said of the workflow, where a check can see it. The feature's
architecture closes the file.

.. feat_req:: A node runs again on each pass its inputs reach
   :id: FEAT_REPEAT_ON_NEW_CONTEXTS
   :derived_from: STKH_REPETITION
   :ears_pattern: event
   :verification_method: test
   :statement: When the inputs of a node instance hold the contexts of a pass it has not run, Agconflo shall activate the instance with the contexts of that pass.

   The parent lets a workflow repeat part of itself, and a part is repeated by
   walking its edges again (``DEC_CYCLE_STARTED_BY_A_FIRST``): a node runs again
   when what it reads has moved on to another pass. The parent leaves how one
   pass's contexts are kept apart from the next's to a decision
   (``DEC_PASS_CLOCKS``); what it needs of every way of keeping them is that a
   pass is given its own, for a repeated node given two passes' contexts
   answers a question nobody asked (``EVD_PASSES_MISPAIRED_ACROSS_A_BRANCH``).

   It can be false while the parent holds. A run activating each node once,
   which is what the engine did, meets the parent for a workflow repeating by
   some other means - a node looping inside one activation - and leaves the
   workflow unable to show the step that was repeated.

   It claims no more than the parent: it says when a node runs again and what
   it is given, not how many times, which is a router's to decide and the
   budget's to bound.

   Restated by ``DEC_CHANGE_REPEAT_ON_NEW_CONTEXTS``.

.. feat_req:: A repeated node reads what was made outside its passes from the pass it is on
   :id: FEAT_ENCLOSING_PASS_SERVES
   :derived_from: STKH_REPETITION
   :ears_pattern: event
   :verification_method: test
   :statement: When a node instance reads an output made on passes enclosing its own, Agconflo shall give each of its activations the context made on the enclosing pass that activation belongs to.

   A pass reads what changes and what does not: a draft revised each time,
   and the brief it was drafted from, made once before the repetition began.
   A node on a branch the repetition takes on some passes reads what was made
   on every pass of it: the draft of the pass the branch was taken. Each is
   made on passes enclosing the reader's own - the run's one pass encloses
   every other, and a router's passes its branches' - and the reader's pass
   belongs to exactly one of them.

   It can be false while the parent holds. A workflow can repeat a part that
   reads nothing from outside it, and meets the parent; every part that reads
   something from outside - nearly every useful one - then runs once and
   stops, or is given the brief or the draft of another pass.

   It replaces ``FEAT_STANDING_SERVES_LATER_PASSES``, which met the same need
   through an output declared standing (``DEC_CHANGE_STANDING_SERVES_LATER_PASSES``).

.. feat_req:: A first context a binding declares comes first
   :id: FEAT_FIRST_CONTEXT_DECLARED
   :derived_from: STKH_REPETITION, STKH_WIRING_CHECKED
   :ears_pattern: event
   :verification_method: test
   :statement: When a binding declares its first context, Agconflo shall give that context to the binding's instance before any context walked along the binding.

   ``STKH_REPETITION`` lets a workflow repeat part of itself, and a node in a
   loop reads what comes back round, which cannot come back before the node
   has run: something has to come before it. ``STKH_WIRING_CHECKED`` rejects
   an invalid workflow before any node runs, and a loop nothing starts is
   one, whose nodes can never run; the check can tell only if what starts a
   loop is part of the workflow. A binding saying what comes first is both
   (``DEC_FIRST_CONTEXT_DECLARED``). It is the binding's pass 0, and what the
   binding carries its passes after (``DEC_PASS_CLOCKS``).

   It can be false while both parents hold only if a loop could start from
   something else a check could see, which would be a declaration by another
   name.

   It claims no more than they need: it says what the declared context is
   given before, not how many passes follow, which the edges decide, nor
   what the declaration is written as, which the decision says.

   It replaces ``FEAT_ARGUMENT_FIRST_ON_ITS_EDGE``, which took the first
   context from the run's arguments
   (``DEC_CHANGE_ARGUMENT_FIRST_ON_ITS_EDGE``).

.. feat_req:: A workflow whose nodes cannot be given one pass's contexts does not run
   :id: FEAT_PASSES_PAIRED_BEFORE_RUN
   :derived_from: STKH_REPETITION, STKH_WIRING_CHECKED
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a node instance's inputs cannot be given contexts of one pass, then Agconflo shall refuse to start the run before any node in it runs.

   ``FEAT_REPEAT_ON_NEW_CONTEXTS`` gives a node the contexts of one pass,
   and some wiring leaves a node none: a node joining two branches no route
   takes together, a loop's own node reading what a branch of it makes on
   some passes alone, or a node on a cycle no first context starts, which
   has no pass at all. Run, such a node waits for ever or is given two
   passes' contexts. ``STKH_WIRING_CHECKED`` rejects an invalid workflow
   before any node runs, and this is the invalidity repetition adds.

   Every instance's passes follow from the workflow alone, its first contexts
   among them (``DEC_FIRST_CONTEXT_DECLARED``), so it is a defect of the
   workflow, which a check finds as well as a run
   (``DEC_NEVER_TOGETHER_IS_WIRING``, ``DEC_CYCLE_STARTED_BY_A_FIRST``).

   It can be false while both parents hold only if a node could always be
   given one pass's contexts, which the first case above shows it cannot.

.. feat_arch:: Repetition splits between the topology reader, the wiring validator, the run scheduler and the workflow run
   :id: ARCH_REPETITION
   :realises: FEAT_REPEAT_ON_NEW_CONTEXTS, FEAT_ENCLOSING_PASS_SERVES, FEAT_FIRST_CONTEXT_DECLARED, FEAT_PASSES_PAIRED_BEFORE_RUN
   :uses: COMP_TOPOLOGY_READER, COMP_WIRING_VALIDATOR, COMP_RUN_SCHEDULER, COMP_WORKFLOW_RUN
   :statement: Agconflo shall allocate repetition to the topology reader, the wiring validator, the run scheduler and the workflow run.

   - The topology reader answers for what the workflow document declares:
     the first context a binding gives.
   - The wiring validator answers for what the wiring allows: a cycle no
     declared first context starts, and an instance whose inputs share no
     pass, each a defect before anything runs.
   - The run scheduler answers for passes: which passes each instance runs
     on, worked out from the wiring, and for each activation the contexts of
     its pass, a binding's declared first context on its pass 0.
   - The workflow run answers for what it holds: each output as its
     instance's next pass, and each declared first context, made when the
     run starts.

   Its links were changed by ``DEC_CHANGE_ARCH_REPETITION``,
   ``DEC_CHANGE_ARCH_REPETITION_PASSES`` and
   ``DEC_CHANGE_ARCH_REPETITION_FIRST``.

   The decisions it is built against are named here rather than linked:
   ``DEC_PASS_CLOCKS``, ``DEC_NEVER_TOGETHER_IS_WIRING`` (superseding
   ``DEC_UNPAIRED_IS_WIRING``), ``DEC_CYCLE_STARTED_BY_A_FIRST``,
   ``DEC_FIRST_CONTEXT_DECLARED`` and ``DEC_RUN_IS_DRIVEN``.

.. feat_req:: A step's failure declared where it can be its pass's result, and taken where it is declared
   :id: FEAT_PASS_FAILURE_WIRING_CHECKED
   :derived_from: STKH_PASS_FAILURE_KEPT, STKH_WIRING_CHECKED
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a workflow declares a step's failure where it cannot be its pass's result or takes a failure that no step declares or leaves one to no binding, then Agconflo shall refuse the workflow before any node runs.

   The parent's failure told apart, and a run that would stop unseen
   refused before it starts. A failure of the type its step gives back
   could not be told apart; a router's, a list step's and the output's have
   no pass result it could stand in for; one no binding takes would end its
   pass silently, the run then ending as quiescent with nothing saying why.

   It can be false while the parents hold: a run that goes on from such a
   failure where it can and stops, saying why, where it cannot.

.. feat_req:: A step's failure kept as its pass's result where the workflow declares it
   :id: FEAT_PASS_FAILURE_KEPT
   :derived_from: STKH_PASS_FAILURE_KEPT
   :ears_pattern: event
   :verification_method: test
   :statement: When a step declaring its failure fails on a pass for a reason of its own, Agconflo shall hold a text of the declared type saying the failure as that pass's result and go on with the steps taking it.

   Said on the failing step (``DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE``),
   as ``failed = "lost"``, and taken with ``{ failure = "<instance>" }``.
   The failure stands where the pass's output would, given on that pass to
   the bindings taking it and to none taking the output
   (``DEC_PASS_FAILURE_A_BRANCH``), and of a type of its own, by which it is
   told apart (``DEC_FAILURE_TOLD_APART_BY_TYPE``). A failure of the run
   rather than of the pass - its spending limit, a budget handed on and run
   out, a resume that diverged - still ends the run
   (``DEC_PASS_FAILURE_IS_ITS_OWN``).

   It can be false while its parent holds: a step written never to fail,
   returning its failure as an ordinary output, goes on, and a later step
   takes it for a result.

.. feat_arch:: A step's failure as its pass's result splits between the reader, the writer, the validator, the scheduler, the run, the record and the host
   :id: ARCH_PASS_FAILURE_TOLD
   :realises: FEAT_PASS_FAILURE_WIRING_CHECKED, FEAT_PASS_FAILURE_KEPT
   :uses: COMP_TOPOLOGY_READER, COMP_TOPOLOGY_WRITER, COMP_WIRING_VALIDATOR, COMP_RUN_SCHEDULER, COMP_WORKFLOW_RUN, COMP_RUN_RECORD, COMP_SCRIPT_HOST
   :statement: Agconflo shall allocate declaring, taking and keeping a step's failure to the topology reader and writer, the wiring validator, the run scheduler, the workflow run, the run record and the script host.

   - The topology reader and writer answer for ``failed`` on an instance and
     ``{ failure = … }`` as a source, alone or in ``either``.
   - The wiring validator answers for where a failure may be declared, that
     a binding takes it, and the types it is taken as.
   - The run scheduler answers for the passes of what reads such a step: a
     router's two branches, the step's output and its failure.
   - The workflow run takes the step's failure, reported by its caller, as
     its pass's result, with any call the pass was performing.
   - The run record writes it and takes it back on resume.
   - The script host reports to the run, as the pass's, the failures of the
     step's activation that are its own.

   The decisions it is built against: ``DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE``,
   ``DEC_PASS_FAILURE_A_BRANCH``, ``DEC_FAILURE_TOLD_APART_BY_TYPE``,
   ``DEC_PASS_FAILURE_IS_ITS_OWN`` and ``DEC_PASS_FAILURE_RECORDED``.

.. feat_req:: What follows a loop reads what the loop made on its last pass
   :id: FEAT_ENDED_LOOP_SERVES
   :derived_from: STKH_REPETITION
   :ears_pattern: event
   :verification_method: test
   :statement: When a loop has ended, Agconflo shall give what was made on its last pass to each activation that comes after its exit and reads it, on every pass of a later loop as on a pass made once.

   The parent lets a workflow repeat part of itself until a node decides it
   is done, and what is done is then worked on: a plan is drafted until it
   is approved, and built until it passes. The second repetition reads what
   the first came to, on each of its passes, and the last pass is the one
   the node decided on (``DEC_LOOP_EXIT_COMES_ONCE``).

   It can be false while the parent holds: a workflow repeating one part of
   itself and ending there meets the parent, and so did one whose every
   later repetition was a workflow of its own
   (``EVD_LOOPS_IN_A_ROW_REFUSED``).

   It claims no more: which pass is the last is the routes' to say, and a
   repetition started again by another is not promised
   (``DEC_NEVER_TOGETHER_IS_WIRING``).

.. feat_arch:: Loops following one another split between the wiring validator and the run scheduler
   :id: ARCH_LOOPS_FOLLOWED
   :realises: FEAT_ENDED_LOOP_SERVES
   :uses: COMP_WIRING_VALIDATOR, COMP_RUN_SCHEDULER
   :statement: Agconflo shall allocate loops following one another to the wiring validator and the run scheduler.

   - The run scheduler answers for which routes leave a loop, when it has
     ended, and what is read of its last pass.
   - The wiring validator answers for what no pass brings together: two
     loops going round apart, and routes that part.

   The decisions it is built against: ``DEC_LOOP_EXIT_COMES_ONCE``,
   ``DEC_PASSES_ARE_A_LOOPS_ROUTES``, ``DEC_ROUTES_AS_DECISION_DIAGRAMS`` and
   ``DEC_NEVER_TOGETHER_IS_WIRING``.

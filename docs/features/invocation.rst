============================
A workflow invoked as a node
============================

A node type performed by another workflow: a run reaching a step of it runs
that workflow with the step's inputs, and goes on with its result as the
step's output. Every requirement here derives from ``STKH_WORKFLOW_AS_NODE``,
most with a second parent, and each is written against the decisions in
``decisions/invocation``.

What this does not do is what keeps it a slice. The two runs share no context
and no identifier: what crosses is made anew on the other side
(``DEC_PARTS_ACROSS_AN_INVOCATION``); an invoked workflow's signature is filled
by naming its instances, with no mapping of its own
(``DEC_PARAMETER_NAMES_ITS_INSTANCE``); and nothing is shown of a run but its
records and what the command line prints. The core gains two things a caller
reports for an outstanding activation, activations spent elsewhere and a
budget that ran out there, and the scripted run gains answering a step with
them or with a failure. The rest is the runner's
(``DEC_WORKFLOW_PERFORMED_BY_THE_RUNNER``).

Much of what an invoked step needs is already required of every step, in
words that cover one, and is not said again here. The step is a step of the
run, so its answer becomes its output (``FEAT_PERSON_TEXT_IS_THE_OUTPUT``), a
model may call it (``FEAT_YIELD_CALL_PERFORMED``), and a resumed run performs
no step again whose output its record holds (``FEAT_RESUME_REPEATS_NO_OUTPUT``).
A run is stopped at its budget (``FEAT_RUN_BUDGET_STOPS``), and a tool's step
of an invoked workflow is kept to the grants of the run it belongs to
(``FEAT_TOOL_KEPT_TO_ITS_GRANT``). Each gains test cases in
``tests/invocation`` and nothing else.

Each requirement was checked by hand against the two questions every body
here answers: could it be false while its parents hold, and could they hold
while it is false? Three statements are ``event``, three ``unwanted`` and two
``ubiquitous``.

The feature's architecture closes the file, that of the parts that cross
apart from the rest. It names the components the requirements are divided
between, all of them existing; ``components/invocation`` holds the
requirements this feature allocates to them, but for the context value's,
which is in ``components/context``.

.. feat_req:: A step a workflow performs runs that workflow and goes on with its result
   :id: FEAT_INVOKED_PERFORMED
   :derived_from: STKH_WORKFLOW_AS_NODE
   :ears_pattern: event
   :verification_method: test
   :statement: When a run reaches a step of a node type its manifest names as performed by a workflow, Agconflo shall run that workflow with the step's inputs as its arguments and continue the run with that workflow's result as the step's output.

   The parent's sentence where a run meets it: a workflow is a node because a
   step of it is performed by running the workflow, and what the workflow
   gives back is what the node produced.

   It can be false while the parent holds in its letter alone: a host that
   accepts such a node type in a workflow and refuses the run when it is
   reached lets a workflow be named as a node and never invoked. It claims no
   more than the parent: how the arguments are filled, what crosses and where
   the invoked run is kept are decisions.

.. feat_req:: An invocation that cannot run as written refuses the run before it starts
   :id: FEAT_INVOKED_MISMATCH_REFUSED
   :derived_from: STKH_WORKFLOW_AS_NODE, STKH_WIRING_CHECKED
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a workflow a manifest names to perform a node type cannot be read or its signature does not match that node type's parameters and output, then Agconflo shall refuse the run before any node in it runs and say which node type and why.

   ``STKH_WIRING_CHECKED`` refuses what cannot run before anything runs, and
   the parent says what has to agree: a workflow invoked as a node has a
   signature, the parameters nothing binds and one designated output, and the
   node it stands in for has parameters and an output of its own. Where the
   two do not agree, no step of that node type can ever be performed.

   It can be false while both parents hold. A host that finds the mismatch
   when the step is reached, and fails the step there, refuses an invalid
   workflow in the end and invokes every workflow that does match - after
   every step before it has been paid for. A workflow invoking itself, or one
   that invokes it, is not a mismatch: the parent's body leaves recursion to
   the budget.

.. feat_req:: An invoked workflow's activations count against the budget of the run that invoked it
   :id: FEAT_INVOKED_BUDGET_SHARED
   :derived_from: STKH_WORKFLOW_AS_NODE, STKH_STEP_BUDGET
   :ears_pattern: ubiquitous
   :verification_method: test
   :statement: Agconflo shall count every activation of an invoked workflow's run against the budget of the run that invoked it.

   ``STKH_STEP_BUDGET`` stops a run that exceeds its budget, and both parents
   name the budget as the valve for recursion. A run is the one a person
   asked for, together with everything it invoked: what it spends is what
   all of them spend.

   It can be false while both parents hold in their letter: with a budget per
   run, every run stops at its own, and a workflow invoking itself never
   exceeds any - while invoking itself without end.

.. feat_req:: An invoked run's record is kept under the step that invoked it
   :id: FEAT_INVOKED_RECORD_SCOPED
   :derived_from: STKH_WORKFLOW_AS_NODE, STKH_PROVENANCE
   :ears_pattern: ubiquitous
   :verification_method: test
   :statement: Agconflo shall keep the record of each invoked workflow's run under the step that invoked it and name that record in the step's own.

   The parent's body: the invoked workflow must not become an opaque box, so
   its activations appear under the invoking one. ``STKH_PROVENANCE`` records
   where each byte of a node's input came from, and the bytes of an invoked
   step's output came from the invoked run.

   It can be false while both parents hold: a host keeping invoked runs'
   records in a place of their own, findable by searching, records every
   byte and shows every activation, and leaves a reader of the invoking
   run's record no way from a step to what performed it.

.. feat_req:: A run interrupted inside an invoked workflow resumes inside it
   :id: FEAT_INVOKED_RESUMED
   :derived_from: STKH_WORKFLOW_AS_NODE, STKH_RESUMABLE_RUN
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a run is interrupted while a workflow it invoked is running, then Agconflo shall resume that workflow's run when the run is resumed without performing again any step whose output its record holds.

   ``STKH_RESUMABLE_RUN`` resumes an interrupted run, and a run interrupted
   inside an invoked one was interrupted in the middle of a step: the
   invoking step has no output yet. ``FEAT_RESUME_REPEATS_NO_OUTPUT`` holds
   for each run on its own, and the invoked run is a run.

   It can be false while both parents hold: a host that resumes the invoking
   run and performs its step again from the start resumes every run in the
   letter of the parent - paying again for every model call the invoked run
   had already made.

.. feat_req:: A person's step inside an invoked workflow is awaited by the run that invoked it
   :id: FEAT_INVOKED_PERSON_STEP
   :derived_from: STKH_WORKFLOW_AS_NODE, STKH_HUMAN_IN_RUN
   :ears_pattern: event
   :verification_method: test
   :statement: When an invoked workflow's run reaches a step a person performs, Agconflo shall stop the run that invoked it awaiting that step and continue both runs with the person's answer.

   ``STKH_HUMAN_IN_RUN`` lets a person supply a context while a run is in
   progress, and a run invoking a workflow is in progress while the invoked
   one is. The person answers the run they asked for.

   It can be false while both parents hold: a host that fails the invoking
   step when the invoked run awaits a person keeps every run whole and lets a
   person into every run it started itself - and into no workflow invoked as
   a node.

.. feat_req:: An invoked run ending without its result fails the step that invoked it
   :id: FEAT_INVOKED_FAILURE_FAILS_STEP
   :derived_from: STKH_WORKFLOW_AS_NODE, STKH_TYPED_FAILURE
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If an invoked workflow's run fails or can make no further progress or stops at a budget of its own, then Agconflo shall fail the step that invoked it and say how that run ended.

   A node that cannot produce its output fails, and ``STKH_TYPED_FAILURE``
   reports how. An invoked run that ends without its result has nothing for
   the step to produce. A run that ran out of the budget its invoking run
   handed on is not in this list: the invoking run is over its budget too,
   and ``FEAT_RUN_BUDGET_STOPS`` stops it.

   It can be false while both parents hold: a host answering the step with
   the text of the failure gives the invoking run a context, typed as its
   result, that is no result - and every failure is still reported, as text
   a later node may take for data.

.. feat_req:: Runs invoking one another without end stop at a failed step
   :id: FEAT_NESTING_ENDS_AT_A_FAILED_STEP
   :derived_from: STKH_WORKFLOW_AS_NODE, STKH_TYPED_FAILURE
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If the record of a run that a step invokes cannot be kept, then Agconflo shall fail that step and end the run a person asked for, saying how deep it had gone and why it went no further.

   A workflow invoked as a node may invoke itself, and two may invoke each
   other. Where no budget holds the run (``STKH_STEPS_BOUNDED_BY_COST``) what
   cannot go on for ever is the records, each of which lies deeper than the
   last (``FEAT_INVOKED_RECORD_SCOPED``).

   It can be false while both parents hold: a host whose process ends at some
   depth has invoked every workflow as a node up to there, and no node of its
   has failed that it could report.

.. feat_req:: What crosses an invocation keeps its parts
   :id: FEAT_INVOKED_PARTS_KEPT
   :derived_from: STKH_WORKFLOW_AS_NODE, STKH_EXPLICIT_CONTEXT
   :ears_pattern: event
   :verification_method: test
   :statement: When a workflow performs a step, Agconflo shall give that workflow's run the step's inputs and the step that run's result with the parts they had, parts of parts included and each of the type it had.

   ``STKH_EXPLICIT_CONTEXT`` gives a node exactly the contexts wired to it,
   and a workflow invoked as a node stands where a script's node would, which
   is given a composition with its parts and gives one back.

   It can be false while both parents hold in their letter: a host handing
   the text across invokes the workflow and gives it every byte wired to it,
   and a list is a list on one side of the invocation only. It claims no more
   than its parents: under which identifiers the parts are held on either
   side is a decision, and what never had a part, a person's answer or a text
   typed for a run, has none to keep.

.. feat_arch:: Invoking a workflow is answered by the runner, counted by the run and kept by the record
   :id: ARCH_INVOCATION
   :realises: FEAT_INVOKED_PERFORMED, FEAT_INVOKED_MISMATCH_REFUSED, FEAT_INVOKED_BUDGET_SHARED, FEAT_INVOKED_RECORD_SCOPED, FEAT_INVOKED_RESUMED, FEAT_INVOKED_PERSON_STEP, FEAT_INVOKED_FAILURE_FAILS_STEP
   :uses: COMP_WORKFLOW_RUN, COMP_RUN_RECORD, COMP_SCRIPT_HOST, COMP_PROJECT_READER, COMP_RUNNER, COMP_COMMAND_LINE
   :statement: Agconflo shall allocate invoking a workflow as a node to the workflow run, the run record, the script host, the project reader, the runner and the command line.

   No new component; six existing ones are each given one more thing to do,
   each answerable for one question:

   - The workflow run answers what an activation cost: it numbers each
     activation it offers, counts activations its caller reports spent
     elsewhere for one, and ends over its budget when its caller reports the
     budget ran out there.
   - The run record answers what a resumed run must count: it writes what
     was spent elsewhere, and where, and replays it.
   - The script host answers a step handed to its caller with what the caller
     brings back: a context with what was spent for it, a failure, or a budget
     run out.
   - The project reader answers what performs each node type: it reads the
     manifest's workflows, every manifest reachable once, and refuses an
     invocation whose signature does not match.
   - The runner answers an invoked step: it starts or resumes the invoked
     run with its record beside the invoking one's and the budget left,
     performs that run's own tools and invocations the same way, and settles
     the step by how the run ended.
   - The command line names a step awaited inside an invoked run by its path,
     and takes that path in an answer.

   The core knows nothing of workflows invoking each other: it is told what
   was spent and where, as a string it records and does not read. The
   decisions this is built against are named here rather than linked:

   - ``DEC_WORKFLOW_PERFORMED_BY_THE_RUNNER``,
     ``DEC_INVOKED_RECORD_BESIDE_ITS_STEP``,
     ``DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION``,
     ``DEC_INVOKED_ENDING_SETTLES_THE_STEP``, ``DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN``,
     ``DEC_PARTS_ACROSS_AN_INVOCATION``: the runner.
   - ``DEC_INVOKED_NAMED_IN_THE_MANIFEST``,
     ``DEC_FILLS_SAID_WHERE_NAMES_DO_NOT``: the project reader.
   - ``DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION``: the workflow run and the run
     record.
   - ``DEC_INVOKED_ENDING_SETTLES_THE_STEP``: the script host and the command
     line.

.. feat_arch:: A context crosses an invocation by the context value, the script host and the runner
   :id: ARCH_INVOKED_PARTS
   :realises: FEAT_INVOKED_PARTS_KEPT
   :uses: COMP_CONTEXT_VALUE, COMP_SCRIPT_HOST, COMP_RUNNER
   :statement: Agconflo shall allocate keeping parts across an invocation to the context value, the script host and the runner.

   - The context value makes a context anew from another source of
     identifiers, its parts with it.
   - The runner gives an invoked run each of the step's inputs so, from that
     run's source, and hands back the context that run ended with.
   - The script host makes that one anew from the invoking run's source,
     which only it holds (``DEC_TOOL_ANSWER_MADE_BY_THE_HOST``), and reports
     it as the step's output.

   Built against ``DEC_PARTS_ACROSS_AN_INVOCATION``. The run and its record
   meet an argument or an output that is a composition as any other.

.. feat_arch:: Runs nested without end are ended by the runner
   :id: ARCH_NESTING_ENDED
   :realises: FEAT_NESTING_ENDS_AT_A_FAILED_STEP
   :uses: COMP_RUNNER
   :statement: Agconflo shall allocate ending runs that invoke one another without end to the runner.

   The runner alone holds more than one run at a time. It holds those of a
   nesting beside one another, so that none stands on the stack of the next
   (``DEC_NESTED_RUNS_IN_A_LIST``), and the record file of each before it is
   started, so that it knows first where a nesting can go no further
   (``DEC_NESTING_ENDS_WHERE_NO_RECORD_FITS``). The script host fails the step
   as it fails any other, and the record keeper says why it holds no file.

=================
A person in a run
=================

A person performing a step of a run: handed what the step was given, answering
with text, and the run going on from its record with that text as the step's
output - in another process, hours later, if that is when the answer comes.
Every requirement here derives from a goal in ``stakeholder/execution`` or
``stakeholder/context``, and each is written against the decisions in
``decisions/person``.

What this does not do is what keeps it a slice. Nothing reaches a person: the
scripted run hands its caller the step, and how a person is shown it and how
their answer comes back are the caller's. A person answers with text and
nothing else (``DEC_PERSON_SUPPLIES_TEXT``), and cannot decline a step. And the
core is not changed at all: measured, a caller driving the core alone already
has a person perform an activation across a restart
(``EVD_CORE_PARKS_FOR_A_PERSON``). What was missing is the scripted run, which
refused any workflow with a step no script performs
(``EVD_SCRIPTED_RUN_REFUSES_A_PERSON``).

Each requirement was checked by hand against the question no rule can ask:
could this be false while its parent is true? The body of each says how. Two
statements are ``event``, one is ``unwanted`` and one is ``state``, the first
``state`` in this project: a run awaiting a person is a condition that holds for
as long as nobody answers, rather than something that happens.

Two requirements of ``features/behaviour`` took every node type to have a
script: that each activation runs one, and that a type without one is refused.
Both are narrowed to the node types the caller gave a script, in the same
change.

The feature's architecture closes the file. It realises all four requirements
and names the components they are divided between, which are defined in
``components/behaviour``; ``components/person`` holds the requirements this
feature allocates to them.

.. feat_req:: A step a person performs is handed to the caller
   :id: FEAT_PERSON_STEP_HANDED_OVER
   :derived_from: STKH_HUMAN_IN_RUN
   :ears_pattern: event
   :verification_method: test
   :statement: When a scripted run reaches an activation of a node type its caller named as performed by a person, Agconflo shall hand that activation to the run's caller without running a script for it.

   The parent lets a person supply a context while a run is in progress. The
   activation is what tells them what to supply it for: which step, what that
   step was given, and what type of context it produces.

   It can be false while the parent holds, and it is today. A caller driving the
   core itself can already have a person perform any activation
   (``EVD_CORE_PARKS_FOR_A_PERSON``), which meets the parent word for word, and
   the scripted run - the one caller in this project that runs a workflow from
   its start to its end - refuses a workflow with such a step before it starts
   (``EVD_SCRIPTED_RUN_REFUSES_A_PERSON``).

.. feat_req:: A person's text becomes the step's output
   :id: FEAT_PERSON_TEXT_IS_THE_OUTPUT
   :derived_from: STKH_HUMAN_IN_RUN
   :ears_pattern: event
   :verification_method: test
   :statement: When a person's text is supplied for the activation a scripted run's record awaits and its node type declares an output, Agconflo shall continue that run from the record with a context holding that text as the activation's output.

   The parent's context, supplied into the run rather than beside it. From the
   record, because a person's answer arrives on no schedule the run keeps, and
   the process that handed the step over may have gone
   (``DEC_SCRIPTED_RUN_RETURNS_TO_AWAIT``).

   It can be false while the parent holds. A person's text taken in as the
   argument of a second run started for the rest of the workflow is a context
   a person supplied, and the two runs' lineages then meet nowhere - the
   fragmented provenance chain the parent's own body refuses. So can a person's
   text given to the process that handed the step over and to no other, which
   holds only for as long as that process does.

   The parent asks that a person can supply a context, not that every step a
   person performs makes one: a step whose node type declares no output has
   no context to supply, and a router's is answered with the instances the run
   goes on to (``FEAT_PERSON_ROUTES``). Revised under
   ``DEC_CHANGE_PERSON_TEXT_IS_THE_OUTPUT``: it had made text the output of
   every step a person answers, which is more than the parent asks.

.. feat_req:: An answer for a step the run does not await is refused
   :id: FEAT_PERSON_ANSWER_ELSEWHERE_REFUSED
   :derived_from: STKH_PROVENANCE
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a person's text is supplied for an instance whose activation a run's record does not await, then Agconflo shall refuse it without continuing the run.

   The parent records which context each byte of a node's input came from, and
   the record says so by naming the instance that produced each context. A
   person's text recorded as another instance's output credits their bytes to a
   node that did not produce them.

   It can be false while the parent holds. A run that takes the text as the
   output of whatever activation it offers next records it faithfully, as that
   activation's output - of a script's step, perhaps, or of a person's step
   further on whose question this person never saw - and every lineage through
   it is recorded exactly and is false.

.. feat_req:: A run awaiting a person is not a stuck run
   :id: FEAT_PERSON_WAIT_NOT_STUCK
   :derived_from: STKH_STUCK_RUN
   :ears_pattern: state
   :verification_method: test
   :statement: While a scripted run awaits a person, Agconflo shall report it as awaiting that person's step rather than as a run in which no node can make further progress.

   The parent's own caveat, which it says decides whether it is correct at all:
   a run parked on a person is live, and the two stakeholder requirements have
   to agree about that.

   It can be false while the parent holds. A run that reports every stuck run,
   and reports a run awaiting a person as stuck as well, has reported each run
   the parent names, and one more. The one more is a run whose caller, told it
   can make no further progress, throws it away.

.. feat_arch:: A person in a run splits into the behaviour set and the script host
   :id: ARCH_PERSON
   :realises: FEAT_PERSON_STEP_HANDED_OVER, FEAT_PERSON_TEXT_IS_THE_OUTPUT, FEAT_PERSON_ANSWER_ELSEWHERE_REFUSED, FEAT_PERSON_WAIT_NOT_STUCK
   :uses: COMP_BEHAVIOUR_SET, COMP_SCRIPT_HOST
   :statement: Agconflo shall allocate a person's part in a run to the behaviour set and the script host.

   The two components ``ARCH_BEHAVIOUR`` named, each answerable for the same
   kind of thing it was there:

   - The behaviour set answers for what performs each node type a run
     instantiates, before the run starts. A person is one more answer to that
     question (``DEC_PERSON_NAMED_BY_CALLER``), and a node type given two is the
     fault it already refuses.
   - The script host answers for the loop performing activations: handing a
     person's step to the caller instead of running a script, and taking the
     person's text back into a resumed run.

   The workflow run and the run record are not among them. Measured, a run
   already waits for an activation's output for as long as nobody reports one,
   and a record already resumes a run offering again the activation it was
   waiting on (``EVD_CORE_PARKS_FOR_A_PERSON``), so every requirement of
   ``components/run`` and ``components/resume`` holds of a run a person takes
   part in, and none is added.

   ``FEAT_PERSON_WAIT_NOT_STUCK`` needs nothing of its own. The run reports
   quiescence only when no instance can activate, and a person's step is an
   instance that could: it is the one the run is offering. What the requirement
   rules out is a host that, handed that activation and unable to perform it,
   reports anything but the activation.

   The decisions this is built against are named here rather than linked:

   - ``DEC_PERSON_PERFORMS_AN_ACTIVATION``: a person performs a whole
     activation, never a call inside a script.
   - ``DEC_PERSON_NAMED_BY_CALLER``: which node types a person performs is given
     with the scripts.
   - ``DEC_SCRIPTED_RUN_RETURNS_TO_AWAIT``: the scripted run returns the
     activation rather than awaiting the caller.
   - ``DEC_PERSON_SUPPLIES_TEXT``: the person's output is text, made into a
     context of the declared type from the resumed source.
   - ``DEC_PERSON_HOLDS_THE_RUN``: nothing else is offered while a person's
     step is outstanding.
   - ``DEC_ANSWER_ONCE_BY_THE_KEEPER``: answering a record once is the caller's.

.. feat_req:: A person performing a router names where its run goes on to
   :id: FEAT_PERSON_ROUTES
   :derived_from: STKH_HUMAN_IN_RUN, STKH_ROUTING
   :ears_pattern: event
   :verification_method: test
   :statement: When a person answers a router's step naming instances for its run to go on to, Agconflo shall continue the run walking the router's edges into those instances and no other.

   ``STKH_ROUTING`` lets a node decide which branch a run takes, and
   ``STKH_HUMAN_IN_RUN`` lets a person supply what a run needs while it is in
   progress. The decision is often theirs: a review that sends a change back
   or on is the ordinary case of both. A router's script names the branch
   (``FEAT_ROUTE_WALKS_CHOSEN_EDGES``); a person performing the router has to
   be able to as well, or a workflow routing on a person's word has no way to
   be written.

   It can be false while both parents hold. A person can take part in a run
   through any node that does not route, and a node can route through a
   script: each parent is met, and a router a person performs is refused at
   its answer, which is what the engine did.

   It claims no more than they need: which instances there are to choose is
   the workflow's, and the same edges and refusals apply to a person's route
   as to a script's.

.. feat_arch:: A person's route splits between the script host, the runner and the command line
   :id: ARCH_PERSON_ROUTES
   :realises: FEAT_PERSON_ROUTES
   :uses: COMP_SCRIPT_HOST, COMP_RUNNER, COMP_COMMAND_LINE
   :statement: Agconflo shall allocate a person's route to the script host, the runner and the command line.

   - The script host answers for the answer: taking the names beside the
     text for a router's step, and refusing an answer whose route is missing,
     not the step's, or names an instance no edge out of the router enters.
   - The runner answers for carrying the names from the person to the
     scripted run, and for telling the person which instances a router's
     step may name.
   - The command line answers for reading the names the person types and
     printing the choices with the awaited step.

   The workflow run needs nothing new: it walks a route and refuses a bad
   one whoever named it (``CREQ_RUN_WALKS_ROUTED``,
   ``CREQ_RUN_REFUSES_BAD_ROUTE``).

   The decisions this is built against are named here rather than linked:
   ``DEC_PERSON_ROUTE_IS_THE_ANSWER``, ``DEC_PERSON_SUPPLIES_TEXT`` and
   ``DEC_ROUTER_PASSES_ON_ITS_INPUTS``, which superseded the
   ``DEC_PERSON_ROUTE_IN_THE_ANSWER`` and ``DEC_ROUTER_OUTPUT_IS_ITS_DECISION``
   it was first built against.

.. feat_req:: A person's step is answered from standard input in the same run
   :id: FEAT_PERSON_ANSWERED_IN_THE_SAME_RUN
   :derived_from: STKH_RUN_ASKS_ITS_CALLER, STKH_HUMAN_IN_RUN
   :ears_pattern: optional
   :verification_method: test
   :statement: Where a run takes its answers from standard input, Agconflo shall ask on standard error for each step a person performs and go on in the same process with the answer standard input gives.

   ``STKH_RUN_ASKS_ITS_CALLER`` asks for a run that asks its caller over the
   standard streams and goes on, and a person's step is how a workflow
   already asks (``DEC_PERSON_ANSWERED_FROM_STANDARD_INPUT``). Its
   containers, and the copies its steps worked on, are kept: an answer in a
   later process finds them gone (``EVD_HELD_RUN_LOSES_ITS_COPY``).

   It can be false while both parents hold. A tool of its own that asks over
   the streams meets the first, and a person's step answered from its record
   the second, which is the way that lost in
   ``DEC_PERSON_ANSWERED_FROM_STANDARD_INPUT``.

   Only where the caller asks for it: a caller that leaves its standard input
   open and never writes to it would hold the run where it is held today.

.. feat_arch:: A person's step answered in the same run splits between the runner and the command line
   :id: ARCH_PERSON_ANSWERED_IN_THE_SAME_RUN
   :realises: FEAT_PERSON_ANSWERED_IN_THE_SAME_RUN
   :uses: COMP_RUNNER, COMP_COMMAND_LINE
   :statement: Agconflo shall allocate a person's step answered in the same run to the runner and the command line.

   - The runner answers for the run: handing back the run it holds beside
     where it stopped, its record file held and its containers kept, and
     answering it in place as an answer through its record file is.
   - The command line answers for the streams: asking on standard error,
     reading the answer to its dot line, asking again after a refusal, and
     holding the run where its input ends.

   The script host and the sandbox need nothing new: an answer in place is
   the answer a record already takes, and the sandbox keeps a run's
   containers until it is dropped or asked to release them.

   The decisions this is built against are named here rather than linked:
   ``DEC_PERSON_ANSWERED_FROM_STANDARD_INPUT``, ``DEC_ANSWER_ENDS_AT_A_DOT``
   and ``DEC_UNANSWERED_STEP_HOLDS_THE_RUN``.

.. feat_req:: A person's router's default is taken where nobody answers
   :id: FEAT_DEFAULT_TAKEN_WHERE_NOBODY_ANSWERS
   :derived_from: STKH_DEFAULT_WHERE_NOBODY_ANSWERS
   :ears_pattern: event
   :verification_method: test
   :statement: When a run not answering from standard input reaches a person's router whose instance declares a default branch, Agconflo shall take that branch as the person's answer and go on.

   ``DEC_DEFAULT_ROUTE_WHERE_NOBODY_ANSWERS``: taken by a run started,
   resumed or answered without ``--answers-from-stdin``, recorded as any
   route answered, and said; a run answering from standard input asks.

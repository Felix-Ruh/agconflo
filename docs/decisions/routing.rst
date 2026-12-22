========================================
Decisions about a model choosing a route
========================================

How a node's script asks a model to choose, what reaches the model, what
comes back, and where the choice may be asked for; then how a router takes
the branch it chose. The first eight are written for
``FEAT_ROUTE_CHOSEN_BY_MODEL`` against the measurements in
``evidence/routing``, the last four for ``FEAT_ROUTE_WALKS_CHOSEN_EDGES`` and
``FEAT_ROUTE_RECORDED`` on the model ``DEC_ONE_GRAPH`` recorded.

Five rest on those measurements, or on those ``decisions/models`` rested on.
The other seven are judgements between the alternatives each names. One
supersedes a decision in ``decisions/models``.

What they do not settle is named here: the score and yes-or-no questions the
decisions model also answers, and a stuck run's report telling an instance on
a branch not taken from one that cannot proceed.

The last, taken on 2026-10-04, makes a router's branches part of its
instance's declaration, so that the passes each branch runs on are known
before a run starts. One more, taken on 2026-12-17 on the measurements of a
development workflow, lets alternative branches meet again in one binding.

.. dec:: A decision is a model call, recorded as an exchange offering nothing
   :id: DEC_DECISION_IS_A_MODEL_CALL
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_61
   :supported_by: EVD_EXCHANGE_WITHOUT_OFFER_REPLAYS
   :statement: Agconflo shall treat a decision a script asks for as one of its model calls, recorded as an exchange whose window is the state and the questions, whose offer is empty and whose answer is the model's.

   A decision is something sent to a model by a role and an answer back, and
   everything the project requires of such a thing already holds of model
   calls: the role mapping, exactly the contexts sent, the answer as a
   context, the call limit, a failure carrying the role and the provider's
   answer, the record and the replay. The engine already records and replays
   an exchange that offered nothing and made no call
   (``EVD_EXCHANGE_WITHOUT_OFFER_REPLAYS``), so the core is unchanged.

   A kind of request of its own was the alternative: each of those
   requirements written again for it, and a second counter a script could
   spend beside the call limit.

.. dec:: A decision's questions are contexts in its window
   :id: DEC_QUESTIONS_ARE_CONTEXTS
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_61
   :statement: Agconflo shall make each question a script asks a model a context of the state's type, compose them after the state as the decision's window, and send each question as its rendering.

   A script writes its questions as strings, as it writes the text it gives
   ``host.text``, and the host makes each a context, as it makes the tools it
   offers from their declarations. Each question's rendering is the question
   as the decisions endpoint reads it: its type, its instructions and a
   record from each option to what it means.

   A model is shown exactly the contexts a call is made with
   (``FEAT_MODEL_WINDOW_IS_THE_PROMPT``), and a question is shown to it, so a
   question outside every context was ruled out: it would be text the record
   does not hold and replay does not compare. Asking the script to make each
   string a context itself was the other alternative, and gives the same
   window for more of the script's code.

.. dec:: A decision asks choice questions only
   :id: DEC_CHOICE_QUESTIONS_ONLY
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_61
   :supported_by: EVD_DECISIONS_MODEL_SHAPE, EVD_DECISIONS_REPEAT
   :statement: Agconflo shall let a script ask a decisions model choice questions of two or more named options, and no other kind.

   The goal is choosing a branch, and a choice among named options is that:
   a yes-or-no is a choice of two. The decisions model also answers scores
   and yes-or-no values as numbers (``EVD_DECISIONS_MODEL_SHAPE``), and those
   moved between repeats where its choices did not (``EVD_DECISIONS_REPEAT``);
   they wait for a goal that needs a number.

.. dec:: A decision may be asked only where the instance declares no calls
   :id: DEC_DECIDING_WITHOUT_CALLS
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_61
   :statement: Agconflo shall let a script ask a model to choose only in an activation whose instance declares no calls.

   ``CREQ_HOST_OFFERS_DECLARED`` offers every model call the node types its
   instance declares, and a decisions model takes no tools. Where the
   instance declares none, a decision's empty offer is what every call is
   offered, and nothing is held back from the model or sent that it cannot
   use. A router makes no content of its own (``STKH_ROUTING``), so its
   instance has nothing to declare.

   Changing that requirement to let a decision offer nothing beside calls
   that offer tools was the alternative. It would be a change raised by this
   work rather than by the requirement's own parents, and a node that both
   calls node types and chooses a route is two steps, each a node of its own.

.. dec:: host.decide gives the answer as a context and each choice as a value
   :id: DEC_DECIDE_GIVES_ANSWER_AND_CHOICES
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_61
   :statement: Agconflo shall give a script asking for a decision the model's answer as a new context of a type the script must name, and a table from each question's name to the option chosen and its confidence.

   ``host.decide(role, state, questions, answer_type)`` returns the two. The
   table is what a router branches on - ``chosen.verdict.choice`` - and the
   context is where the model's bytes stay the model's
   (``FEAT_MODEL_ANSWER_IS_A_CONTEXT``). The type is required rather than
   defaulted, as a node's inputs are (``DEC_EVERY_INPUT_REQUIRED``).

   A table alone was the alternative, and leaves the answer with no
   provenance; a context alone makes every router parse it.

.. dec:: A role's entry names a decisions model with its endpoint and key
   :id: DEC_DECISIONS_ROLE_IN_THE_MAP
   :dec_status: superseded
   :decided_on: 2026-09-26
   :decided_in: PR_61
   :supported_by: EVD_DECISIONS_MODEL_SHAPE
   :statement: Agconflo shall read a decisions model from a role's entry in the model mapping naming it under decisions, with an endpoint ending in a slash and a key variable, both required.

   One table of roles, whatever kind of model plays each, so a role is looked
   up in one place. The name goes under its own key because a chat model's
   is refused without a ``genai`` adapter's name before its double colon, and
   ``~typesafe/jev-latest`` has none. The endpoint is required because a
   decisions model has no provider ``genai`` knows a default for, and it ends
   in a slash because ``decisions`` is joined to it.

   A table of decisions models apart from the roles was the alternative: two
   places to look a role up, and a role that could be in both.

.. dec:: A chat model is reached through genai and a decisions model through its own endpoint
   :id: DEC_DECISIONS_THROUGH_THEIR_ENDPOINT
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_61
   :supersedes: DEC_MODELS_THROUGH_GENAI
   :supported_by: EVD_GENAI_TWO_FORMATS_EXACT, EVD_GENAI_ERROR_STATUS, EVD_GENAI_BUILD_COST, EVD_DECISIONS_MODEL_SHAPE, EVD_REQWEST_THROUGH_GENAI
   :statement: Agconflo shall reach chat models through genai, and decisions models by posting to the decisions endpoint with the HTTP client genai already builds.

   Everything ``DEC_MODELS_THROUGH_GENAI`` rested on still holds for chat
   models, and they are still reached that way. A decisions model is not
   one: it answers only on its own endpoint, refusing the chat endpoint with
   400 (``EVD_DECISIONS_MODEL_SHAPE``), and ``genai`` speaks chat formats and
   nothing else. ``reqwest`` is already in the build as ``genai``'s
   dependency (``EVD_REQWEST_THROUGH_GENAI``), so a direct dependency on it
   adds no crate.

   Wrapping the decisions model as a chat model was the alternative, and it
   is not one: ``genai`` would send it a chat request, which it refuses.

.. dec:: A decisions model's answer is checked against the questions asked
   :id: DEC_DECISION_ANSWER_CHECKED
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_61
   :supported_by: EVD_DECISIONS_MODEL_SHAPE
   :statement: Agconflo shall fail a decision whose answer lacks a question asked or chooses an option that was not asked, naming the question.

   The endpoint is alpha, and its answer's shape is the day's
   (``EVD_DECISIONS_MODEL_SHAPE``). A router given an option nobody asked
   takes a branch that does not exist, and one given nothing branches on an
   absent value; either is a failure the script cannot see from the answer.

.. dec:: A node type routes by declaring it
   :id: DEC_ROUTER_DECLARED
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_64
   :statement: Agconflo shall treat a node type as a router only when its declaration says routes = true, and let only a router's script name the instances its run goes on to.

   Declared in the node type, a router is known before anything runs: the
   validator can check what is bound to its inputs, and a rendering of the
   graph can draw its edges as the branches they are. Letting any node's
   script route was the alternative, and leaves every edge in a workflow
   possibly not walked, which nothing but a run could tell.

   Nothing makes a router a type Agconflo ships (``STKH_NO_PRIVILEGED_TYPES``):
   any workflow's node type declares it.

.. dec:: A router's one output is its decision, and its inputs go on by name
   :id: DEC_ROUTER_OUTPUT_IS_ITS_DECISION
   :dec_status: superseded
   :decided_on: 2026-09-26
   :decided_in: PR_64
   :statement: Agconflo shall take a router's output as its decision, and walk along each of its edges either that output or the one of its inputs the edge names.

   ``STKH_ONE_OUTPUT`` keeps deciding apart from producing, and one output is
   one context with one identity. A router's output is therefore the context
   its decision is held in - a decisions model's answer, or text its script
   wrote - and not new content for what comes after. What the branch needs is
   what the router was given: a draft sent back to be revised is the draft,
   not a copy of it. So an edge out of a router carries its output, bound as
   any output is, or one of its inputs, bound by name
   (``DEC_ROUTED_INPUT_BOUND_BY_TABLE``).

   Bundling its inputs into one composed output was the alternative, and
   hands each consumer a list to take apart by position.

.. dec:: A binding takes a router's input by naming the router and the input in a table
   :id: DEC_ROUTED_INPUT_BOUND_BY_TABLE
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_64
   :statement: Agconflo shall read a binding written as a table of from and input as the edge carrying the named input of the named router, and a binding written as a name as the edge carrying that instance's output.

   ``draft = { from = "router", input = "draft" }`` rather than
   ``draft = "router.draft"``: an instance's name may hold a dot, so a dotted
   name cannot tell an instance called ``router.draft`` from the input
   ``draft`` of ``router``. Refusing dots in instance names was the other way,
   and would refuse workflows that are sound today for a syntax.

.. dec:: A router's naming is held in the record beside its output
   :id: DEC_ROUTE_RECORDED
   :dec_status: superseded
   :decided_on: 2026-09-26
   :decided_in: PR_64
   :statement: Agconflo shall write the instances a router's activation named beside that activation's output in the run's record, and resume a run walking the recorded names.

   Resuming takes a finished activation's output from the record
   (``CREQ_RECORD_CONTINUES_THE_RUN``) and runs no script again, so which
   edges a router walked has to be there too. Beside its output, in the same
   entry, because the two are one act of the router's and a record holding
   one without the other is not a record of it.

.. dec:: A router's instance declares its branches, and a route names one of them
   :id: DEC_ROUTER_BRANCHES_DECLARED
   :dec_status: accepted
   :decided_on: 2026-10-04
   :decided_in: PR_72
   :supported_by: EVD_RECORD_GOALS_NEEDS_BRANCHES
   :statement: Agconflo shall have a router's instance declare its branches, each a named set of the instances its edges enter, and refuse a route naming instances that are not one of those sets.

   Which instances a router names together decides which of them run on the
   same passes (``DEC_PASS_CLOCKS``), and a script naming them while the run
   goes says it too late for the run to be checked before it starts. Taken
   one instance at a time, every instance a router names would run on passes
   of its own, and a node reading two of them could be given no pass: the
   first development workflow is refused that way, and accepted with its
   router's two branches as its script names them
   (``EVD_RECORD_GOALS_NEEDS_BRANCHES``).

   They are declared in the workflow document, on the router's instance,
   because the instances a branch names are that workflow's:
   ``branches = { again = ["head", "judge"], done = ["approval"] }``. Every
   instance an edge out of the router enters is in a branch, a branch names
   no instance no edge out of it enters, and no two branches name the same
   instances, so a route picks out one branch. Naming nothing is not a
   branch, and stays allowed: the run goes nowhere from there.

   A route still names instances, as ``FEAT_ROUTE_WALKS_CHOSEN_EDGES`` and
   ``FEAT_PERSON_ROUTES`` have it, and the record keeps the names it always
   did; the run refuses a set that is not a declared branch, as it refuses a
   name no edge enters. Naming the branch instead, ``host.route('again')``,
   was the alternative: shorter to write, and a change to two requirements
   that are right for their own parents, to the record and to every script
   and answer that routes, for a name the run can find from the instances.

.. dec:: A router makes no context, and its edges carry what it was given
   :id: DEC_ROUTER_PASSES_ON_ITS_INPUTS
   :dec_status: accepted
   :decided_on: 2026-10-06
   :decided_in: PR_80
   :supersedes: DEC_ROUTER_OUTPUT_IS_ITS_DECISION
   :statement: Agconflo shall take a router's activation as the instances it names and no context, and walk along each edge out of the router into an instance named the one of its inputs the edge names.

   ``STKH_ROUTING`` says a router "passes on the contexts it was given rather
   than making new ones", and ``DEC_ONE_GRAPH`` that "a router creates no
   content". ``DEC_ROUTER_OUTPUT_IS_ITS_DECISION`` made a router's output the
   context its decision is held in - "a decisions model's answer, or text its
   script wrote" - and that is a context a router made: the judge of the
   workflow proposed in #71 wrote its loop's whole state into it, which is
   producing content in a router. The maintainer's word of 2026-10-06 is the one the
   goal already says: a route gives no text, and routes its inputs onward.

   So a router's one output is the decision itself, the instances named
   (``STKH_ONE_OUTPUT``), and every edge out of it carries one of its inputs,
   bound by name (``DEC_ROUTED_INPUT_BOUND_BY_TABLE``). A context a router
   would have written - a verdict, a state, a note on why - is a node of its
   own before the router, whose output the router is given and passes on.
   What a decisions model answered stays where every model call's answer is,
   in the activation's exchange, and the script still reads its choices.

   Following from it: the run refuses an output reported for a router's
   activation; a router's node type declares no output
   (``DEC_ROUTER_DECLARES_NO_OUTPUT``); a workflow binding a router's output,
   designating a router as its output or declaring a call to a router is
   refused before it runs, since each takes from a router something it does
   not make; and a person performing a router answers with the route alone
   (``DEC_PERSON_ROUTE_IS_THE_ANSWER``).

.. dec:: A router's node type declares no output
   :id: DEC_ROUTER_DECLARES_NO_OUTPUT
   :dec_status: accepted
   :decided_on: 2026-10-06
   :decided_in: PR_80
   :statement: Agconflo shall refuse a node type document declaring an output for a node type that routes or none for any other node type.

   A declared output type says what a node of the type produces, and a router
   produces no context (``DEC_ROUTER_PASSES_ON_ITS_INPUTS``). Declared anyway,
   it would be a type nothing can ever be of, and a reader of the document
   would take the router for a node that writes one. Refused at reading, the
   mistake is found where it is written, with its line.

   Leaving it optional for a router and ignoring it was the other way, and
   keeps a declaration that says something untrue.

.. dec:: A router's naming is the whole of its entry in the record
   :id: DEC_ROUTE_RECORDED_ALONE
   :dec_status: accepted
   :decided_on: 2026-10-06
   :decided_in: PR_80
   :supersedes: DEC_ROUTE_RECORDED
   :statement: Agconflo shall write the instances a router's activation named as that activation's entry in the run's record, and resume a run walking the recorded names.

   What ``DEC_ROUTE_RECORDED`` decided, without the output it was written
   beside: a router's activation produces none
   (``DEC_ROUTER_PASSES_ON_ITS_INPUTS``). Resuming runs no script again
   (``CREQ_RECORD_CONTINUES_THE_RUN``), so the names are what a resumed run
   walks. The record's format changes with it, and its version with the
   format.

.. dec:: Alternative branches meet in one binding naming a source on each
   :id: DEC_ALTERNATIVES_IN_ONE_BINDING
   :dec_status: superseded
   :decided_on: 2026-12-17
   :decided_in: PR_124
   :supported_by: EVD_STEPS_SKIP_THEMSELVES, EVD_BRANCHES_MEET_PROTOTYPE
   :statement: Agconflo shall join alternative branches in a binding naming a source on each, refused unless no two of its sources could be made on one pass and every branch beneath their top router makes one.

   A binding names its sources as ``shows = { either = ["shows", { from =
   "ran", input = "usable" }] }``: each an instance's output or a router's
   input, as a binding naming one names it, and the table holds ``either``
   alone. A source's passes are a path down routers: the branches of its
   own router, those of that router's router, and so on. Two sources are
   alternatives where their paths part on disjoint branches of one router
   before either ends; the binding carries contexts on the passes of the
   router all its sources' paths start from, on the branches they start
   on; and on each pass it is given the one source made, found down the
   routes taken. Every branch beneath that router that names an instance
   must make one of them, or on its passes the node waits for ever; a
   branch naming none is never taken. A route to nowhere gives the node
   nothing, as it gives every branch's node. The coordinator of the
   parallel round of 2026-12-17 chose this, the nested rule, on
   ``EVD_BRANCHES_MEET_PROTOTYPE``.

   Rejected:

   - **A merging node type.** An activation more for every meeting, and its
     parameters optional by nature, which ``DEC_EVERY_INPUT_REQUIRED`` rules
     out.
   - **A declared text given where the source was not made** (``otherwise``).
     It needs contexts held from the start and checked on resume, a change
     to the record, and still does not give the output of whichever branch
     ran; no stage measured needs it once a broken attempt has its own step.
   - **A merge naming the router and a source for each branch.** The
     branches already say which instances each takes, so it restates them
     and needs a check of its own that the two agree.
   - **A node with a plain binding to each branch run on either.** Every
     parameter would become optional.
   - **One router's branches only.** The least that joins two branches, and
     it refuses the early endings of a workflow written as one run and an
     "only if" inside another, which a development workflow needs
     (``EVD_BRANCHES_MEET_PROTOTYPE``).
   - **A bare array, or ``from`` holding an array.** An array is how a list
     of items is written, and ``from`` would then hold ``from``.
   - **``sources`` replacing a binding's ``source`` and ``input`` in the
     definition.** Every reader of a binding would be checked by the
     compiler, at the price of renaming a field two other changes of the
     same round read; ``alternatives`` beside them is what was built.

.. dec:: A step's failure is declared on its instance and taken as a source of its own
   :id: DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_129
   :supported_by: EVD_PASS_FAILURE_ENDS_THE_LOOP
   :statement: Agconflo shall take a step's failure as its pass's result only where its instance names its type as failed, give it to bindings naming it as failure, and refuse it where it cannot be told apart or nothing takes it.

   A pass's failure is not one reader's: several steps may read it, the
   loop's state among them, so it is said once, on the step that fails, as
   ``failed = "<type>"``, and taken with ``{ failure = "<instance>" }``,
   alone or in ``either`` beside the step's output
   (``DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON``). Refused: a failure of the type the
   step gives back, which could not be told apart; one on a router, which
   makes nothing it could stand in for; one on a step taking a list part by
   part, whose binding says it (``DEC_ITEM_FAILURE_DECLARED_ON_THE_BINDING``);
   one on the workflow's output, whose result is what it made; and one no
   binding takes, which would end its pass unseen.

   Lost: declaring it on a reader's binding, as an item's is, which says it
   once for each reader; a handler instance the failing step names, one
   reader only and still in need of ``either`` to meet the normal path; and
   declaring it where a workflow is invoked, which leaves out a script step
   failing its tries. Chosen in the plan for Felix-Ruh/agconflo-issues#39,
   approved on 2026-12-17.

.. dec:: A step declaring its failure is a router of two branches to what reads it
   :id: DEC_PASS_FAILURE_A_BRANCH
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_129
   :supported_by: EVD_PASS_FAILURE_LOOP_GOES_ON
   :statement: Agconflo shall put what reads a step declaring its failure on that step's passes that made its output, or that failed, or both for an either naming both, as a router's branches are, the step's own passes following from its inputs.

   A reader counts its own passes in order, so a reader of the output
   skipping a failed pass would wait for ever on it and hold up every later
   one; and pairing a reader's passes with its other inputs is what the
   pass clocks do (``DEC_PASS_CLOCKS``). As the two branches of a router,
   a reader of the output has no pass where the step failed, its later
   passes stay paired through the enclosing ones, and an output and a
   failure in one ``either`` are alternatives by the rule already kept for
   routers, nested under them as well; checking that every branch makes a
   source counts both of the step's.

   Lost: skipping a failed pass for readers of the output, which stalls
   them; giving them the failure, a type they are not declared for; and a
   rule of its own for a failure in ``either``, which would not combine with
   a router's branches the rewrite needs (Felix-Ruh/agconflo-issues#2).

.. dec:: A failure beside an output in one binding comes as the type it is declared
   :id: DEC_FAILURE_TOLD_APART_BY_TYPE
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_129
   :statement: Agconflo shall give a binding naming a step's failure beside other kinds of source the failure as the type it is declared, its parameter's type that of the other sources, and check a failure taken alone against its parameter's type.

   A reader of either is given one context a pass, and a failure of the
   output's own type is refused so that it can be told apart, so the two
   cannot share the parameter's type; the script tells them apart by the
   context's type. The run checks no binding's type when it activates a
   step, so nothing else changes; a failure taken alone is typed as every
   source is (``CREQ_VALIDATOR_TYPES_AGREE``).

   Lost: one type for both, which says by nothing that the step failed; and
   a parameter declared for the failure's type beside the output, which
   gives the ordinary pass a type it is not.

.. dec:: A pass's own failures are those an item's would be
   :id: DEC_PASS_FAILURE_IS_ITS_OWN
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_129
   :statement: Agconflo shall take as a pass's failure every failure of its activation that it takes as an item's, and end the run on those it ends it on as the run's.

   The failures are told apart once, in ``DEC_ITEM_FAILURE_IS_ITS_OWN``,
   and for the same reason: the spending limit is shared by every run of a
   tree and would fail each pass after the first, and a resume that
   disagrees with its record says the run, not the pass, has gone wrong. A
   budget handed on and run out ends the run before either is asked.
   Chosen in the plan for Felix-Ruh/agconflo-issues#39, approved on
   2026-12-17.

   Lost: a budget run out inside the pass taken as the pass's, which would
   stop the run's budget bounding the run.

.. dec:: A pass's failure is recorded as an item's is, at version 13
   :id: DEC_PASS_FAILURE_RECORDED
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_129
   :supported_by: EVD_OLDER_ENGINE_ON_A_PASS_FAILURE
   :statement: Agconflo shall record a pass's failure as the event an item's failure is recorded as, take it back on resume without performing the pass again, and write it at record version 13.

   The event already names the instance, the inputs, the failure and the
   call it was performing (``DEC_FAILED_ITEM_RECORDED``), which is all a
   resume needs to reach the pass that failed and take it there; what the
   pass spent elsewhere is an event before it, counted once. The engine
   before refuses a workflow declaring the failure; given the workflow
   without it, it read such a record, labelled version 12, as a divergence
   naming an item, so the version moves to 13 and an older engine says
   the record is of another version. Records of version 12, which this
   engine no longer resumes, were the cost named in the plan for
   Felix-Ruh/agconflo-issues#39, approved on 2026-12-17.

   Lost: no new version, an older engine then misreporting the record; an
   event of its own, which says again what the item's event says.

.. dec:: Sources meet in one binding wherever the run goes on past the branches making none
   :id: DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_167
   :supersedes: DEC_ALTERNATIVES_IN_ONE_BINDING
   :supported_by: EVD_STEPS_SKIP_THEMSELVES, EVD_BRANCHES_MEET_PROTOTYPE, EVD_LOOPS_IN_A_ROW_REFUSED
   :statement: Agconflo shall join in one binding sources no two of which could be made on one pass, run its node on the passes one of them is made on, and refuse it where a branch making none of them leads the run to no end.

   What ``DEC_ALTERNATIVES_IN_ONE_BINDING`` decided stands, its form and
   what it rejected among it, but for three things.

   **A branch may make none of them.** Every branch beneath the sources'
   topmost router had to make one, "or on its passes the node waits for
   ever". The node is now on the passes one is made on and on no other
   (``DEC_PASSES_ARE_A_LOOPS_ROUTES``), as the node of a plain binding is, so
   nothing waits. What the rule also did was to name a branch its author
   forgot. That is kept where it matters: where such a branch goes back
   round no loop and no output or ending of the workflow can be made once it
   is taken, the run could only stop there, and the binding is refused
   naming the branch. A forgotten branch whose own steps reach an end is one
   the document says a run may end by. The other branches of the topmost
   router above them were never asked, and are not now, so no binding
   accepted before is refused.

   **They may be exits of several loops**, one of which can be reached only
   where the others were not taken (``DEC_LOOP_EXIT_COMES_ONCE``).

   **The binding may declare its first context.** Written ``back = { either
   = [{ from = "passed", input = "v" }, "hint"], first = { text = "" } }``:
   the first pass reads the text, each later one whichever source sent the
   loop round. A branch making none of them leaves the loop.

   The alternatives lose:

   - **Every branch still covered.** A step after the bad exits of two forks
     is refused, as measured, its good exits leading elsewhere.
   - **Any branch accepted.** A branch added to a router and forgotten in
     the binding would show as a run that stops with nothing left to run,
     after its models were paid for.
   - **A branch left out named in the binding.** The author would list what
     the routers already say, and a list can go stale.
   - **A binding for each way back, each with its first context.** Each
     starts passes of its own, and a node reading two is refused.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A binding says what is read on a pass that makes nothing of what it carries
   :id: DEC_OTHERWISE_DECLARED_ON_THE_BINDING
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_167
   :supported_by: EVD_LOOPS_IN_A_ROW_REFUSED
   :statement: Agconflo shall give a binding declaring a text as otherwise that text on each pass of its node on which the routes taken make nothing the binding carries, and have the node wait on every other pass for what they make.

   Written ``hint = { from = "hint", first = { text = "" }, otherwise = {
   text = "" } }``, in the form of ``first``, beside ``from`` or ``either``.
   An edit is gone back to after a failed build, or on a person's hint: it
   reads the history on both ways and the hint on the second alone. The
   node's passes are those its other bindings give it; where none does, a
   loop goes round on each pass one of its bindings' sources is made on.

   The text is given once the routes taken settle that nothing will be made
   for the pass, never while it may still come, so the node is given no
   context of another pass and never the text in place of one on its way.
   Refused: a binding whose source is made on a pass of the loop the node
   does not run after, where a hint would go unread without a word, and one
   whose source is made on none of the node's passes.

   ``DEC_ALTERNATIVES_IN_ONE_BINDING`` passed this over as a way for
   branches to meet, for which it still would not do, and because no stage
   measured needed it. A loop with several ways back does
   (``EVD_LOOPS_IN_A_ROW_REFUSED``).

   The alternatives lose:

   - **A step on the other branch making an empty hint, both met in**
     ``either``. An activation on every way back that has none, by a step
     whose only work is to say nothing.
   - **``first`` serving for it.** The first pass and a pass without a hint
     may read different texts, and a binding outside a loop has no first.
   - **The parameter left out on such a pass.** Every input is given
     (``DEC_EVERY_INPUT_REQUIRED``), and each script would ask whether it was.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A run's record holds the texts read otherwise as it holds the first contexts
   :id: DEC_OTHERWISE_RECORDED_AS_A_FIRST
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_167
   :statement: Agconflo shall make each text a binding declares as otherwise one context when its run starts, hold it in the record under a table of its own where there is one, and refuse on resume a record whose text is not the declared one.

   As a declared first context is made and kept
   (``DEC_FIRST_CONTEXT_DECLARED``): one context, given on every pass that
   reads it, its identifier in each such event's inputs. The table is
   ``[[otherwise]]``, written only for a workflow declaring one, so every
   other record is what it was and the record's version stays. An older
   engine refuses such a workflow at the key, and such a record at its
   table, naming each.

   The alternatives lose:

   - **A context made anew on each pass.** The run would issue identifiers
     its caller's source does not, on passes nothing is performed on.
   - **An entry of** ``[[first]]``. A binding may declare both, and the
     entry would not say which it is.
   - **The version moved.** It would refuse every record written until now,
     and no engine misreads a table it refuses.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

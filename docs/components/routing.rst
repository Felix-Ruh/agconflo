======================================
Components of a model choosing a route
======================================

The requirements ``ARCH_ROUTE_BY_MODEL`` allocates to the three components it
uses, and after them those ``ARCH_ROUTING`` allocates to five. Each component
is defined where its first feature put it: the model roster in
``components/models``, the script host in ``components/behaviour``, the model
map in ``components/runner``, the topology reader in ``components/topology``,
the wiring validator in ``components/wiring``, the workflow run in
``components/run`` and the run record in ``components/resume``. Each title is the grammatical subject of the
requirements allocated to it, and the gate in ``scripts/gates`` refuses a
component requirement whose subject is anything else.

A decision is a model call (``DEC_DECISION_IS_A_MODEL_CALL``), so the
requirements every model call is held to hold of it and are not repeated:
``CREQ_ROSTER_ROLE_TO_MODEL``, ``CREQ_ROSTER_CONTEXTS_WHOLE``,
``CREQ_ROSTER_UNMAPPED_ROLE``, ``CREQ_ROSTER_PROVIDER_FAILURE``,
``CREQ_HOST_PROMPT_IS_A_CONTEXT``, ``CREQ_HOST_MODEL_CALL_LIMIT``,
``CREQ_HOST_MODEL_FAILURE``, ``CREQ_HOST_REPORTS_EXCHANGES``,
``CREQ_HOST_ANSWERS_FROM_RECORD`` and ``CREQ_HOST_REPLAY_DIVERGED``. A
decision's offer is empty, which ``CREQ_HOST_OFFERS_DECLARED`` allows only
where the instance declares no calls, and that is where a decision may be
asked for.

.. comp_req:: A script is given the option chosen for each question it asked
   :id: CREQ_HOST_GIVES_CHOICE
   :derived_from: FEAT_ROUTE_CHOSEN_BY_MODEL
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When a script asks a model to choose, Script host shall give it the option chosen and its confidence for each question asked, with the answer as a new context of the type the script names.

   ``DEC_DECIDE_GIVES_ANSWER_AND_CHOICES``: the choices are values a script
   branches on, and the answer is the context the model's bytes stay in.

   Failure modes:

   - **The choice given as text to parse**, the shape the feature exists to
     end.
   - **One question's choice given for another's**, answers read by position
     where the model may give them in any order.
   - **The answer's type chosen by the host**, or left out, so that the
     model's bytes have no context of their own.

.. comp_req:: A decision asked with malformed questions fails before it is sent
   :id: CREQ_HOST_REFUSES_BAD_QUESTIONS
   :derived_from: FEAT_ROUTE_CHOSEN_BY_MODEL
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: unwanted
   :statement: If a script asks a model to choose with no question or with a question lacking instructions or a second option or holding a value that is not a string, then Script host shall fail that activation as a script error without sending a request.

   ``DEC_CHOICE_QUESTIONS_ONLY``: a question is a choice among named options,
   and one option is no choice.

   Failure modes:

   - **The request sent and refused by the provider**, spending a call on a
     question the host could see was malformed, and reporting it as the
     provider's failure rather than the script's.
   - **A question with one option answered**, a route that was never a choice.
   - **A number or a table taken as text**, and a question sent that the
     script did not write.

.. comp_req:: A decision asked where the instance declares calls fails before it is sent
   :id: CREQ_HOST_REFUSES_CHOICE_WITH_CALLS
   :derived_from: FEAT_ROUTE_CHOSEN_BY_MODEL
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: unwanted
   :statement: If a script asks a model to choose in an activation whose instance declares calls, then Script host shall fail that activation as a script error without sending a request.

   ``DEC_DECIDING_WITHOUT_CALLS``. The feature gives a choice to a router's
   script, and a router's instance declares no calls; a decisions model is
   offered nothing, which ``CREQ_HOST_OFFERS_DECLARED`` allows only there.

   Failure modes:

   - **The decision sent without the declared offer**, an exchange whose
     offer differs from what every other call of the activation was offered.
   - **The declared node types sent to a decisions model**, which takes no
     tools and refuses the request, or ignores them.

.. comp_req:: A decision goes to its role's decisions endpoint as its contexts
   :id: CREQ_ROSTER_SENDS_DECISION
   :derived_from: FEAT_ROUTE_CHOSEN_BY_MODEL
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: event
   :statement: When a decision is sent for a role mapped to a decisions model, Model roster shall send it to the decisions path of that role's endpoint with the state's rendering and each question's rendering, whole.

   ``DEC_DECISIONS_THROUGH_THEIR_ENDPOINT``: the path is ``decisions`` joined
   to the endpoint the map gives, and the request is the model, the state and
   the questions (``EVD_DECISIONS_MODEL_SHAPE``). ``DEC_QUESTIONS_ARE_CONTEXTS``
   makes each question a context whose rendering is what is sent for it.

   Failure modes:

   - **The chat path used**, which a decisions model refuses with 400.
   - **A question rebuilt from its parts** rather than sent as its rendering,
     so that the window recorded is not what the model was sent.

.. comp_req:: A decision and a chat call each fail at a role mapped to the other kind
   :id: CREQ_ROSTER_REFUSES_KIND_MISMATCH
   :derived_from: FEAT_ROUTE_CHOSEN_BY_MODEL
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: unwanted
   :statement: If a decision names a role mapped to a chat model or a chat call names a role mapped to a decisions model, then Model roster shall fail that call naming the role without reaching any provider.

   Measured, each kind is refused on the other's endpoint
   (``EVD_DECISIONS_MODEL_SHAPE``, ``EVD_DECISIONS_REFUSALS``), so a mismatch
   sent is a call billed or refused for a fault the mapping already shows.

   Failure modes:

   - **The mismatch sent**, and the provider's 400 reported as though the
     model had failed.
   - **Failed without the role**, where a caller mapping several cannot tell
     which entry to fix.

.. comp_req:: A decisions model's answer that does not answer what was asked fails the call
   :id: CREQ_ROSTER_REFUSES_BAD_ANSWER
   :derived_from: FEAT_ROUTE_CHOSEN_BY_MODEL
   :allocated_to: COMP_MODEL_ROSTER
   :ears_pattern: unwanted
   :statement: If a decisions model's answer lacks a question that was asked or chooses an option that was not, then Model roster shall fail that call naming the question.

   ``DEC_DECISION_ANSWER_CHECKED``. The endpoint is alpha
   (``EVD_DECISIONS_MODEL_SHAPE``), and an answer of another shape is the
   first sign it has moved.

   Failure modes:

   - **An option not asked given to the script**, and a router taking a
     branch that does not exist.
   - **A missing question given as nothing**, and a script branching on an
     absent value.
   - **Failed without the question**, leaving the caller to find which of
     several went wrong.

.. comp_req:: A role mapped to a decisions model reaches it at its endpoint with its key
   :id: CREQ_MODEL_MAP_READS_DECISIONS
   :derived_from: FEAT_ROUTE_CHOSEN_BY_MODEL
   :allocated_to: COMP_MODEL_MAP
   :ears_pattern: event
   :statement: When a model mapping names a decisions model for a role, Model map shall send the role's decisions to that model at the endpoint the entry names, with the key from the variable it names.

   ``DEC_MODELS_LISTED_BY_ROLE``, superseding
   ``DEC_DECISIONS_ROLE_IN_THE_MAP``: a model's table names ``decisions``
   where a chat model's names ``model``, in the same table of models, and a
   role names it as it names a chat model, so a role is looked up in one
   place whatever kind it is.

   Failure modes:

   - **The decisions model's name read as a chat model's**, and refused for
     lacking an adapter's name, or sent to the chat endpoint.
   - **The key taken from anywhere but the variable named.**

.. comp_req:: A decisions entry that is incomplete or also names a chat model is refused
   :id: CREQ_MODEL_MAP_REFUSES_BAD_DECISIONS_ENTRY
   :derived_from: FEAT_ROUTE_CHOSEN_BY_MODEL
   :allocated_to: COMP_MODEL_MAP
   :ears_pattern: unwanted
   :statement: If a model mapping's entry names both a model and a decisions model or names a decisions model without a key variable or without an endpoint ending in a slash, then Model map shall refuse the mapping at that entry.

   ``DEC_MODELS_LISTED_BY_ROLE``, superseding
   ``DEC_DECISIONS_ROLE_IN_THE_MAP``: the entry is a model's in the table of
   models. A decisions model has no default endpoint, and a URL joined to an
   endpoint without its last slash loses the endpoint's last segment.

   Failure modes:

   - **Both names accepted**, and one of them used without a word.
   - **An endpoint without its slash accepted**, and every decision sent one
     segment short of the path.
   - **A missing key variable read as an empty key**, and the first decision
     refused by the provider as unauthorised.

.. comp_req:: A node type may declare that it routes
   :id: CREQ_READER_READS_ROUTES
   :derived_from: FEAT_ROUTE_WALKS_CHOSEN_EDGES
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a node type declares routes = true, Topology reader shall read that type as a router.

   ``DEC_ROUTER_DECLARED``. A value that is not a boolean is refused as any
   value of the wrong type is (``CREQ_READER_FAULT_LOCATED``).

   Failure modes:

   - **The key read past**, and a router's script refused for naming where
     its run goes.
   - **``routes = false`` read as a router.**

.. comp_req:: A binding may take an instance's input by name
   :id: CREQ_READER_READS_ROUTED_INPUT
   :derived_from: FEAT_ROUTE_WALKS_CHOSEN_EDGES
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a binding is written as a table of from and input, Topology reader shall read it as the edge carrying the input so named of the instance so named.

   ``DEC_ROUTED_INPUT_BOUND_BY_TABLE``, and of an instance that does not route
   ``DEC_INPUT_OF_ANY_STEP``, where ``ending`` may stand beside them. A table
   with a key no binding takes, or without one of the two, is refused as a
   document that cannot be read (``CREQ_READER_FAULT_LOCATED``).

   Failure modes:

   - **The table read as a binding of the router's output**, which a router
     does not make, and the binding refused where it was bound to the draft.
   - **``from`` and ``input`` swapped.**

.. comp_req:: A binding taking an input its instance does not declare is a defect
   :id: CREQ_VALIDATOR_ROUTED_INPUT
   :derived_from: FEAT_ROUTE_WALKS_CHOSEN_EDGES, FEAT_INPUT_AMISS_REFUSED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If a binding takes an input that the node type of the instance it names does not declare, then Wiring validator shall report a defect naming that binding.

   A router passes on what it was given (``DEC_ROUTER_PASSES_ON_ITS_INPUTS``)
   and what any other step was given is read of it (``DEC_INPUT_OF_ANY_STEP``),
   so an input its type does not declare names an edge that will never carry
   anything. A global the type reads is none of its parameters. A context type
   disagreement on such a binding is compared against the input's declared
   type, as any wire's is. Changed by ``DEC_CHANGE_VALIDATOR_ROUTED_INPUT``: an
   input of an instance that does not route was one too.

   Failure modes:

   - **The binding passed**, and its consumer waiting for ever on an edge
     nothing walks.
   - **The input's type not compared**, and a note given where a diff is
     declared.

.. comp_req:: A router's script names where its run goes
   :id: CREQ_HOST_ROUTE_NAMED
   :derived_from: FEAT_ROUTE_WALKS_CHOSEN_EDGES, FEAT_ROUTER_MAKES_NO_CONTEXT
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When a router's script names the instances its run goes on to, Script host shall report those names as the activation's route and no output.

   ``DEC_ROUTER_DECLARED``: through ``host.route``, with none or several
   names, once in an activation, or a branch by its name
   (``CREQ_HOST_ROUTE_BY_BRANCH``). Naming none is a router deciding its run
   goes nowhere from here. The script returns nothing
   (``CREQ_HOST_ONE_CONTEXT``), and nothing is reported as its output
   (``DEC_ROUTER_PASSES_ON_ITS_INPUTS``).

   Failure modes:

   - **The names dropped**, and the router's step reported with no route.
   - **The names reported in another order than named**, which a record
     compared on resuming would take for a different route.
   - **A context reported for the router all the same**, made by the host
     where the script made none.

   Revised under ``DEC_CHANGE_HOST_ROUTE_NAMED``: it had reported the names
   beside the router's output.

.. comp_req:: A route named where none may be, or not named where one must be, fails
   :id: CREQ_HOST_REFUSES_ROUTE
   :derived_from: FEAT_ROUTE_WALKS_CHOSEN_EDGES
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: unwanted
   :statement: If the script of a node type that does not route names instances to go on to or a router's script names them twice or ends without naming them, then Script host shall fail that activation as a script error.

   Failure modes:

   - **A transform's script routing**, and a node that makes content deciding
     where it goes (``STKH_ONE_OUTPUT``).
   - **A router ending without a route read as every edge**, and a branch
     taken nobody chose.
   - **The second naming kept**, and a route a script meant to replace
     treated as its first.

.. comp_req:: A router's inputs go along its edges into the instances named
   :id: CREQ_RUN_WALKS_ROUTED
   :derived_from: FEAT_ROUTE_WALKS_CHOSEN_EDGES, FEAT_ROUTER_MAKES_NO_CONTEXT
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When the caller reports a router's route, Workflow run shall walk along each edge out of the router into an instance named the input the edge names and along no other edge.

   ``DEC_ROUTER_PASSES_ON_ITS_INPUTS``. An input walked is the context the
   router's activation was given for it, by reference: the router makes none.
   Revised under ``DEC_CHANGE_RUN_WALKS_ROUTED``: an edge had carried the
   router's output where it took no input.

   Failure modes:

   - **Every edge walked**, and a branch not chosen run all the same.
   - **An input walked as a copy**, a new context whose bytes the router did
     not write (``STKH_PROVENANCE``).
   - **The input of another pass walked**, one the router was not given in
     this activation.

.. comp_req:: A route the run cannot take is refused
   :id: CREQ_RUN_REFUSES_BAD_ROUTE
   :derived_from: FEAT_ROUTE_WALKS_CHOSEN_EDGES, FEAT_ROUTER_MAKES_NO_CONTEXT
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: unwanted
   :statement: If the caller reports an output for a router's activation or a route naming an instance no edge from the router enters or a route for a node that does not route, then Workflow run shall refuse that report.

   ``DEC_ROUTER_PASSES_ON_ITS_INPUTS``: a router's activation is reported as
   its route alone, and a node that does not route as its output alone.

   Failure modes:

   - **A context taken for a router**, and a context the router made held by
     the run.
   - **A name no edge enters ignored**, and a misspelt branch taken as no
     branch.
   - **A transform's output walked only where named**, a caller routing a
     node the workflow does not declare a router.

   Revised under ``DEC_CHANGE_RUN_REFUSES_BAD_ROUTE``: it had refused a
   router's output reported without a route, where a router's output is now
   refused outright.

.. comp_req:: A router's naming is kept and resumed
   :id: CREQ_RECORD_HOLDS_ROUTES
   :derived_from: FEAT_ROUTE_RECORDED
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: ubiquitous
   :statement: Run record shall write the instances each router's activation named as that activation's entry and resume the run walking those names.

   ``DEC_ROUTE_RECORDED_ALONE``: the names are the entry, which holds no
   output.

   Failure modes:

   - **The entry resumed without its names**, and the router's step taken
     for a node's output.
   - **A record naming an instance the workflow no longer has resumed**,
     where resuming it would refuse as a divergence
     (``CREQ_RECORD_REFUSES_DIVERGENCE``).

   Revised under ``DEC_CHANGE_RECORD_HOLDS_ROUTES``: it had written the names
   beside the router's output.

.. comp_req:: A router's instance may declare its branches
   :id: CREQ_READER_READS_BRANCHES
   :derived_from: FEAT_BRANCHES_CHECKED
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When an instance declares branches, Topology reader shall read each branch's name and the instances it names in the order written.

   ``DEC_ROUTER_BRANCHES_DECLARED``: ``branches`` is a table keying an array
   of instance names by the branch's name, in either of TOML's ways of writing
   a table. A value of another kind is refused where it is written, as any
   value of the wrong type is (``CREQ_READER_FAULT_LOCATED``).

   Failure modes:

   - **The key read past**, and every router refused for leaving its edges in
     no branch.
   - **A branch's instances read out of order or one dropped**, and a route
     naming the branch as written refused.

.. comp_req:: Branches that are not the branches after a router are defects
   :id: CREQ_VALIDATOR_BRANCHES
   :derived_from: FEAT_BRANCHES_CHECKED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If an instance declares branches that leave out an instance its edges enter or name one they do not enter or repeat a branch or belong to no router, then Wiring validator shall report a defect naming the instance and what is at fault.

   An edge is a binding whose source is the router, carrying one of its
   inputs; one taking the router's output is refused as a defect of its own
   (``CREQ_VALIDATOR_ROUTER_GIVES_ONLY_INPUTS``). A branch repeats another when it
   names the same instances, in whatever order and however often, none among
   them; one the workflow ends on repeats none, its name telling it apart
   (``DEC_BRANCH_TAKEN_BY_ITS_NAME``). An instance
   named twice in one branch is reported once.

   Failure modes:

   - **An entered instance left in no branch passed**, and the instance
     waiting for ever on an edge no route walks.
   - **A branch naming an instance no edge enters passed**, and a route naming
     it refused when the router runs.
   - **A repeated branch passed**, and one route read as two branches.
   - **Branches on a node that does not route passed**, a document saying
     something its run never does.

.. comp_req:: A router's naming that is no branch of its instance is refused
   :id: CREQ_RUN_REFUSES_UNDECLARED_BRANCH
   :derived_from: FEAT_ROUTE_IS_A_DECLARED_BRANCH
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: unwanted
   :statement: If the caller reports a router's route naming instances that are not those of one branch its instance declares, then Workflow run shall refuse that route naming the branches declared.

   The same instances in another order, or one named twice, are that branch.
   Naming none is refused only where more than one branch names none, as it
   says not which; it takes the one that does, and goes nowhere where none
   does. As every
   refused output, it leaves the activation outstanding
   (``CREQ_RUN_REFUSED_OUTPUT_OUTSTANDING``), and the refusal lists each
   branch with its instances, so that whoever named it can name one.
   Revised under ``DEC_CHANGE_RUN_REFUSES_UNDECLARED_BRANCH``: it had
   spoken of the route as a router's output.

   Failure modes:

   - **A set of instances that is no branch walked**, and a node on two
     branches' passes given contexts of two passes.
   - **A branch named in another order refused.**

.. comp_req:: A person's route that is no branch of the router is refused
   :id: CREQ_HOST_REFUSES_PERSON_ROUTE_NOT_A_BRANCH
   :derived_from: FEAT_ROUTE_IS_A_DECLARED_BRANCH
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: unwanted
   :statement: If a person's answer to a router's step names instances that are not those of one branch the router's instance declares, then Script host shall refuse it having run nothing.

   As a name no edge enters is (``CREQ_HOST_REFUSES_BAD_PERSON_ROUTE``): a
   person's route is typed, and the person answers again with a branch. A
   router's script naming no branch fails its activation, as any output the
   run refuses does.

   Failure modes:

   - **The whole run failed** for what the person can answer again, which is
     what the host did before this.
   - **The answer taken as given**, and the run walking a set of instances
     that is no branch.

.. comp_req:: A router's node type declaring an output is refused
   :id: CREQ_READER_ROUTER_DECLARES_NO_OUTPUT
   :derived_from: FEAT_ROUTER_MAKES_NO_CONTEXT, FEAT_TOPOLOGY_UNREADABLE_LOCATED
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: unwanted
   :statement: If a node type declares routes = true and an output or declares neither, then Topology reader shall refuse its document at that node type naming the key at fault.

   ``DEC_ROUTER_DECLARES_NO_OUTPUT``. A node type that does not route still
   declares its output, as it always has; the fault is placed as any value's
   is (``CREQ_READER_FAULT_LOCATED``).

   Failure modes:

   - **The output read and ignored**, and a document claiming a router makes
     a context of that type.
   - **A router read as needing an output**, and every router refused.
   - **A node type that does not route read without one**, and its output
     typed by nothing.

.. comp_req:: Taking from a router anything but its inputs is a defect
   :id: CREQ_VALIDATOR_ROUTER_GIVES_ONLY_INPUTS
   :derived_from: FEAT_ROUTER_OUTPUT_TAKEN_REJECTED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If a binding takes a router's output or a definition designates a router as its output or an instance declares a call to a node type that routes, then Wiring validator shall report a defect naming that binding or definition or instance.

   A binding written as an instance's name takes that instance's output
   (``DEC_ROUTED_INPUT_BOUND_BY_TABLE``); from a router it takes nothing, and
   the table naming one of the router's inputs is the binding to write.

   Failure modes:

   - **A binding of a router's output passed**, and its instance waiting for
     ever on an edge nothing walks.
   - **A router passed as the designated output**, and a run that can never
     complete.
   - **A call to a router passed**, and a model's call with nothing to come
     back.
   - **Only the first such fault reported**, where the validator reports
     every defect at once (``CREQ_RUN_REFUSAL_NAMES_EVERY_DEFECT``).

The requirements ``ARCH_BRANCHES_MEET`` allocates follow, the topology reader
defined in ``components/topology`` and the run scheduler in ``components/run``.

.. comp_req:: A binding written with either names each source it lists
   :id: CREQ_READER_READS_EITHER
   :derived_from: FEAT_BINDING_TAKES_WHICHEVER
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a binding is written as a table holding either, Topology reader shall read each entry of its array, an instance's name or a table of from and input, as a source of that binding, in order.

   ``DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON``: ``either`` stands in its table
   with none of the keys saying what one source is, and with a ``first`` where
   the binding declares its first context (``CREQ_READER_READS_FIRST``) and an
   ``otherwise`` where it says what is read when none was made
   (``CREQ_READER_READS_OTHERWISE``). Each
   entry is written as a binding naming that source alone would be,
   an input as a table of ``from`` and ``input``, and any ``ending``
   (``CREQ_READER_READS_NODE_ENDINGS``). Any
   other key beside ``either``, ``each`` among them, fewer than two
   entries, an entry neither a name nor such a table, and a table lacking
   ``from``, or both of the others, are refused where they are written
   (``CREQ_READER_FAULT_LOCATED``). Whether the sources are alternatives is
   the wiring validator's to say (``CREQ_READER_NAMES_UNRESOLVED``).

   Failure modes:

   - **A source read past**, and the node given nothing on that branch's
     passes.
   - **The sources read out of order**, and the document written back, and
     every defect naming them, listing them otherwise than written.
   - **A key beside either read past**, and a first context or parts the
     binding seemed to declare silently dropped.
   - **One entry accepted**, and a binding naming one source written in a
     second way that means the same.

.. comp_req:: A node is given the context of the one source made on its pass
   :id: CREQ_SCHEDULER_GIVES_WHICHEVER
   :derived_from: FEAT_BINDING_TAKES_WHICHEVER
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When a binding names several sources, Run scheduler shall give its instance on each pass the context of the source made on that pass, and none on a pass on which none was made.

   ``DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON``. The instance's passes are those
   on which the routes taken make one of the sources; the others it goes
   past, a pass of a router that named nothing among them. Sources that are
   exits of several loops are made at most once between them, and so is its
   one pass (``CREQ_SCHEDULER_READS_ENDED_LOOP``).

   Failure modes:

   - **A source's context of another pass given**, counted by the binding's
     passes rather than by its own: plausible, and wrong after the first
     branch taken out of turn.
   - **A pass of an inner router counted as the outer one's**, and the
     wrong attempt's context given beneath a second choice.
   - **Something given on a pass that made none of them.**
   - **A pass that made none of them waited on**, and the node held on it
     through every later pass that makes one.

.. comp_req:: Sources of one binding that are not alternatives are a defect
   :id: CREQ_VALIDATOR_REPORTS_SHARED_SOURCES
   :derived_from: FEAT_ALTERNATIVES_CHECKED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If two sources of a binding could be made on one pass or are not under one router or a branch of one above them makes none and leads to no end, then Wiring validator shall report a defect naming the binding and its sources' passes.

   ``DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON``. Asked, as whether inputs share
   a pass is, of a definition carrying no other defect
   (``CREQ_VALIDATOR_REPORTS_UNPAIRED``); each source is first checked as a
   binding naming it alone would be. One router above them may stand above
   loops they leave. A branch leads to an end where it goes back round its
   loop, or where the workflow's output or one of its endings can be made
   once it is taken; a branch naming no instance needs neither, a route to
   it going nowhere. The other branches of the topmost router are not asked.
   Restated by ``DEC_CHANGE_VALIDATOR_REPORTS_SHARED_SOURCES_WHERE_NO_END``.

   Failure modes:

   - **Two sources one branch makes passed**, and the node given one of two
     contexts by no rule.
   - **A source made on every pass passed beside one on a branch**, the
     same fault one level up.
   - **Sources under two routers side by side passed**, when both can run.
   - **A forgotten branch passed**, and a run that can only stop on it.
   - **A branch the run goes on along reported**, and a step after the bad
     exits of two forks refused for their good ones.
   - **The defect reported without the binding or the passes**, and the
     author left to find which source is at fault.
   - **A sound binding looked through for minutes**, the time doubling with
     each of its sources (``EVD_ROUTES_DOUBLE_BESIDE_A_PICK``,
     ``DEC_PARTING_ROUTERS_ASKED_FIRST``).

The requirements ``ARCH_TEXT_READ_OTHERWISE`` allocates follow.

.. comp_req:: What a binding reads otherwise is read as its text
   :id: CREQ_READER_READS_OTHERWISE
   :derived_from: FEAT_TEXT_READ_OTHERWISE
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a binding is written as a table holding otherwise, Topology reader shall read the text otherwise holds as what the binding gives where its sources are not made.

   ``DEC_OTHERWISE_DECLARED_ON_THE_BINDING``: a table holding ``text`` and
   nothing else, as ``first`` is, beside ``from`` or ``either`` and any
   ``first``; not beside ``failure``. Beside ``from`` an ``input`` is then no
   longer needed. A value of another kind is refused where it is written
   (``CREQ_READER_FAULT_LOCATED``).

   Failure modes:

   - **The key read past**, and a node waiting for ever on a way that makes
     nothing.
   - **The text taken for the first context**, or the other way round.

.. comp_req:: What a binding reads otherwise is written back
   :id: CREQ_WRITER_WRITES_OTHERWISE
   :derived_from: FEAT_TEXT_READ_OTHERWISE
   :allocated_to: COMP_TOPOLOGY_WRITER
   :ears_pattern: event
   :statement: When Topology writer writes a definition, Topology writer shall write the text each binding reads otherwise as otherwise beside its sources and refuse one beside a failure taken alone.

   After any ``first``. A binding declaring none has no such key, one
   dropped from the definition goes.

   Failure modes:

   - **The text dropped on the way out**, and the workflow read back refused
     or waiting.
   - **Written beside a failure**, which the reader refuses.

.. comp_req:: A binding read otherwise on the wrong passes is a defect
   :id: CREQ_VALIDATOR_OTHERWISE_FITS
   :derived_from: FEAT_TEXT_READ_OTHERWISE
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If a binding read otherwise is taken part by part or carries what is made on a pass its instance has none for or on none of its instance's passes, then Wiring validator shall report a defect naming that binding.

   ``DEC_OTHERWISE_DECLARED_ON_THE_BINDING``. The instance's passes are
   those its other bindings give it; each pass after the first of a loop
   follows one of the loop's, and a source made on another of those would go
   unread. Named with the passes of the source and of the instance. A text
   read otherwise has no parts to be taken one at a time.

   Failure modes:

   - **A hint nobody reads passed**, made on a way back that does not name
     the node, and lost without a word.
   - **A source never made on the node's passes passed**, and the text always
     read, where the binding names the wrong branch.
   - **What each pass of a loop makes read once from off it passed**, and one
     pass's context given for all of them.

.. comp_req:: A text is read otherwise once nothing can come, and only then
   :id: CREQ_SCHEDULER_GIVES_OTHERWISE
   :derived_from: FEAT_TEXT_READ_OTHERWISE
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When the routes taken settle that none of a binding's sources is made for a pass of its instance, Run scheduler shall give the text the binding reads otherwise on that pass, and wait for what is made on every other.

   Settled as soon as the routes are, whichever other steps are still to
   run: by a route of that pass, by the last of a loop the source is on, or
   by a route that leaves a loop never entered. A pass after a loop's first
   is one only where a binding of the instance that goes round with it
   carries something; where every one of them is read otherwise, the
   instance runs on each pass one of their sources is made on.

   Failure modes:

   - **The text given while the context is still to come**, whichever of the
     two is offered first deciding what the node reads.
   - **A context of another pass given in place of the text**, an earlier
     hint read again.
   - **The node gone round for ever**, on passes nothing came back on.
   - **The node held for ever** by a loop that ended the other way, or was
     never entered.

.. comp_req:: A run holds each text its workflow's bindings read otherwise
   :id: CREQ_RUN_HOLDS_OTHERWISE
   :derived_from: FEAT_TEXT_READ_OTHERWISE
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When a run starts, Workflow run shall hold for each binding read otherwise one context holding the declared text, of the type the binding's parameter is declared for.

   ``DEC_OTHERWISE_RECORDED_AS_A_FIRST``: made as each first context is
   (``CREQ_RUN_HOLDS_DECLARED_FIRST``), after them, and given on every pass
   that reads it.

   Failure modes:

   - **A context made for each pass**, and identifiers issued with nothing
     performed.
   - **Its identifier unchecked against the others the run starts with.**

.. comp_req:: Each text read otherwise is in the record, apart from the first contexts
   :id: CREQ_RECORD_HOLDS_OTHERWISE
   :derived_from: FEAT_TEXT_READ_OTHERWISE
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: event
   :statement: When a run's record is written, Run record shall write each text a binding reads otherwise with the binding's instance and parameter and the context, and nothing of them for a workflow declaring none.

   ``DEC_OTHERWISE_RECORDED_AS_A_FIRST``: as ``[[otherwise]]``, in the form of
   ``[[first]]`` (``CREQ_RECORD_HOLDS_FIRSTS``).

   Failure modes:

   - **Left out**, and a resumed run giving the text under another identifier
     than its events name.
   - **An empty table in every record**, and an engine before this one
     refusing the record of a workflow it runs.

.. comp_req:: A record of another text read otherwise is refused
   :id: CREQ_RECORD_REFUSES_CHANGED_OTHERWISE
   :derived_from: FEAT_TEXT_READ_OTHERWISE
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: unwanted
   :statement: If the text a record holds for what a binding reads otherwise is not the text and type its workflow declares, then Run record shall refuse to resume it naming the binding's instance and parameter.

   One recorded for a binding declaring none, and one declared and not
   recorded, are refused alike, as a first context's are
   (``CREQ_RECORD_REFUSES_CHANGED_FIRST``).

   Failure modes:

   - **The declared text given in place of the recorded one**, and a resumed
     run whose steps read what its record does not say.

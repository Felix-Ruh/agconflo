==================
Running a workflow
==================

What happens when a workflow actually runs: what it can be made of, which way
it goes and how often it goes round, what it may integrate with, what a model
call may reuse, the ways a run is allowed to end, and what a person needs to
run one. Several of these constrain each other, or a goal in
``stakeholder/context``, and the bodies say where.

.. stkh_req:: The provider is not baked in
   :id: STKH_PROVIDER_CHOICE
   :stakeholder: user
   :statement: Agconflo shall let the same workflow run against different LLM providers.

   A workflow encodes reasoning, not a vendor relationship. The model that suits
   a step today may be the wrong price or the wrong shape tomorrow, and rewiring
   the pipeline to follow it would mean the pipeline was never the asset.

   Providers do differ in ways that matter - caching regimes and tool-call
   protocols among them. The requirement is not that those differences vanish,
   but that they stop at the engine rather than reaching the workflow.

.. stkh_req:: A model call reuses what its provider cached for an earlier one
   :id: STKH_PROMPT_CACHE_REUSED
   :stakeholder: user
   :statement: Agconflo shall let a model call reuse what the provider cached for an earlier call that began the same way.

   A workflow sends a model the same beginning again and again: a node type's
   instructions on every pass of a loop, and, while a model calls node types
   and goes on, the whole of its window so far at every turn. A provider
   keeps what it has read for some minutes and charges a fraction of the
   price to read it again. A workflow that never gets that pays in full, and
   waits in full, for text the provider already holds - most of all in the
   steps that call the most.

   Providers reach their caches differently: some match a repeated beginning
   by themselves, others cache only where a request marks it. That is a
   difference of the kind ``STKH_PROVIDER_CHOICE`` keeps at the engine, so a
   workflow gets this without saying anything about caching, on whichever
   provider it runs against.

   It does not ask Agconflo to change what a call is made with so that more
   of it repeats. What a node is given is what was wired to it
   (``STKH_EXPLICIT_CONTEXT``), and the order it puts that in is its own. What
   is reused is what a call already shares with an earlier one.

   It names no mechanism. Whether a call is marked, and where, is for the
   decisions below it to say.

.. stkh_req:: A person can take part in a run
   :id: STKH_HUMAN_IN_RUN
   :stakeholder: user
   :statement: Agconflo shall let a person supply a context while a run is in progress.

   Review, approval and correction are steps in real pipelines rather than
   exceptions to them. Splitting a workflow at every human touchpoint into
   separate runs would fragment the provenance chain, which defeats the point of
   having one.

   This constrains the stuck-run report below: a run parked awaiting a person is
   live, not deadlocked, and the two requirements have to agree about that.

.. stkh_req:: A workflow is invocable as a node
   :id: STKH_WORKFLOW_AS_NODE
   :stakeholder: user
   :statement: Agconflo shall let a workflow be invoked as a node of another workflow.

   Without it every reusable sequence has to be copied, and the copies drift.

   Three consequences follow and none is optional: a workflow needs a
   signature - the typed parameters nothing in it binds, and exactly one
   designated output; the sub-workflow must not become an opaque box,
   so its internal activations appear in the run log scoped under the invoking
   one, or composition silently destroys the guarantee it was added to serve; and
   recursion becomes possible, for which the step budget below is the valve.

.. stkh_req:: A step runs once for each item of a list
   :id: STKH_EACH_ITEM
   :stakeholder: user
   :statement: Agconflo shall let a workflow run a step once for each item of a list an earlier step made, giving each run its own item and none of the others, and give the results back as one list in the items' order.

   The maintainer's words, quoted in Felix-Ruh/agconflo-issues#2 of
   2026-12-12, of the suspicions a review lists: the list is made in one node,
   "and then the list should get split and each hypothesis in the review
   process should get its own follow up and run async and theoretically maybe
   even parallel to the other hypotheses without even knowing about the
   others".

   Without it a list is gone through by a loop the workflow's author builds:
   a step picking the next item, a step gathering the results and a router
   comparing counts, several activations for every item and one for an empty
   list (``EVD_EACH_HAND_LOOP_REMEASURED``), or one node going through the
   whole list in its own code, where the workflow no longer shows a step per
   item.

   Each run knowing nothing of the others is what makes running them side by
   side possible; whether they are is ``STOPGAP_STEPS_ONE_AFTER_ANOTHER``'s
   issue, not this goal. Items that depend on one another, each working on
   what the one before left, are a repetition (``STKH_REPETITION``), not this.

.. stkh_req:: One item's failure can be that item's result
   :id: STKH_ITEM_FAILURE_KEPT
   :stakeholder: user
   :statement: Agconflo shall let a workflow say that the failure of the step run for one item of a list is that item's result, the other items still worked and the failed ones told apart in the list given back.

   A list gone through over hours meets an item whose step cannot be done:
   a model whose answers stay unusable after its retries, an experiment
   that cannot be set up. The item's failure says something about that item
   and nothing about the others, so the list goes on and the failure is
   kept where the item was, to be reported as such. Met first in the review
   of a change, where each suspected defect is checked by an experiment of
   its own and one that cannot be checked is reported as untested
   (Felix-Ruh/agconflo-issues#33); measured on the engine as it was
   (``EVD_ITEM_FAILURE_ENDS_THE_LIST``).

   Said by the workflow, item by item no business of the engine's: a failure
   not declared so still ends the run (``STKH_TYPED_FAILURE``), and a step
   written never to fail, returning its failure as an ordinary result, is
   what this saves a workflow from, since a later step takes such a result
   for real. A repetition's pass failing is not this goal
   (Felix-Ruh/agconflo-issues#39).

.. stkh_req:: A run starts from contexts given for any node
   :id: STKH_RUN_FROM_ANY_PARAMETER
   :stakeholder: user
   :statement: Agconflo shall let a run start from contexts given for the parameters of any of a workflow's nodes.

   Everything a node is given is a context, and what a run is started with is
   no different: contexts, each for one parameter of one node. No node is
   marked as where a run begins. A workflow is invoked by giving each
   parameter nothing in it binds its context, and whichever nodes then hold
   everything they need are the ones that run first.

   This settles where it meets ``STKH_WIRING_CHECKED``, as the maintainer
   decided on 2026-09-26. A parameter nothing binds is not a broken wire: it
   is one of the workflow's inputs, and the workflow is not invalid for having
   it. Leaving one without its context is the invocation's fault, and it is
   refused when the run starts - still before any node runs. A forgotten
   binding therefore shows as an input nobody gave rather than as a defect of
   the graph, which is the cost of not marking inputs.

.. stkh_req:: A run survives an interruption
   :id: STKH_RESUMABLE_RUN
   :stakeholder: user
   :statement: Agconflo shall resume a run that was interrupted before it finished.

   Load-bearing rather than a nicety, and it is the human gate that makes it so. A
   run may sit awaiting a person for hours or days, and a process restart inside
   that window must not throw the work away.

.. stkh_req:: A broken graph never starts
   :id: STKH_WIRING_CHECKED
   :stakeholder: user
   :statement: Agconflo shall reject an invalid workflow before any node in it runs.

   Adjacent to the requirement that topology is data validated without executing
   it, and the boundary is worth stating because the two are easily read as one.
   That one is about the representation: the format permits checking without
   running. This one is about enforcement and timing: the engine actually
   refuses, and refuses before anything has happened.

   Either can hold without the other. A topology stored as data that nobody ever
   checks is perfectly possible, which is what this requirement rules out. The
   value is that a wiring mistake costs a rejection rather than half of an
   expensive run.

.. stkh_req:: A node chooses the branch a run takes
   :id: STKH_ROUTING
   :stakeholder: user
   :statement: Agconflo shall let a node decide which of the branches after it a run takes.

   A pipeline often goes one of several ways depending on what has happened
   in it: a review that accepts a change goes on to describing it, one that
   rejects it goes back to the draft. Wiring says what can happen, not which
   of it does in a given run. Without this every such choice is made outside
   the workflow - a script doing both branches' work, or a person starting a
   second run - where nothing the run keeps records which way it went.

   The node decides because the choice is made from contexts, and a node is
   what is given contexts (``STKH_EXPLICIT_CONTEXT``). Deciding is a step of
   its own, apart from producing content: ``STKH_ONE_OUTPUT`` keeps the two
   apart as what makes a router a router and a transform a transform, so a
   router passes on the contexts it was given rather than making new ones.

   It names no mechanism: how a branch is taken is a decision's to say. Nor
   does it say what makes the decision: a script, a model or a person each
   performs a node. And a router is not a type Agconflo ships, but a node
   type any workflow declares (``STKH_NO_PRIVILEGED_TYPES``).

   A run already completes whatever instances have not run
   (``DEC_COMPLETION_IS_DESIGNATED_OUTPUT``), so a branch not taken leaves
   nothing unfinished. The stuck-run report below still has to tell the
   instances of a branch not taken from instances that cannot proceed, and
   the two requirements have to agree about that.

.. stkh_req:: Alternative branches meet again
   :id: STKH_BRANCHES_MEET
   :stakeholder: user
   :statement: Agconflo shall let a workflow go on from alternative branches in one node, given what the branch its run took made.

   "Check it if the edit was applied, skip the check if not, then record the
   attempt either way": the two ways part at a choice and the work goes on in
   one place. Without this the step after them cannot be written once, so a
   step that should be on one branch runs every time and skips itself in its
   own code, where the graph does not show the choice and a skipped step
   still costs an activation (``EVD_STEPS_SKIP_THEMSELVES``). A development
   workflow was shown to need it, which is the goal's warrant
   (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``).

   It leans on ``STKH_ROUTING``, which parts the ways, and is separate from
   it because branches that never meet are useful on their own. It names no
   mechanism: how a node is given what the branch taken made, and how it is
   known that no two branches made it on one pass, are decisions' to say.

.. stkh_req:: A workflow repeats part of itself
   :id: STKH_REPETITION
   :stakeholder: user
   :statement: Agconflo shall let a workflow repeat part of itself until a node decides it is done.

   Retrying a step until a test passes is an ordinary pipeline
   (``DEC_CYCLE_STARTED_BY_A_FIRST``), and so are drafting, reviewing and
   drafting again, or fixing and building until the build passes. Without
   this the repetition happens inside one node - a model's own calls within
   one activation - or outside the run, and the workflow no longer shows the
   step that was repeated or how often.

   The end of a repetition is a decision like any other: go round again or go
   on. So it leans on ``STKH_ROUTING``, and a repetition ended by a count is a
   node deciding on a count. It is separate from that goal because routing
   holds without it: branches that never return are useful on their own.

   It names no mechanism: how a part of a workflow is repeated, and how one
   pass's contexts are kept apart from the next's, are decisions' to say.

   It does not bound itself. A repetition whose node never decides it is done
   is what the step budget below stops.

.. stkh_req:: A runaway run is stopped
   :id: STKH_STEP_BUDGET
   :stakeholder: user
   :statement: Agconflo shall stop a run that exceeds its configured step budget.

   Back-edges are allowed and loops are legal, so a runaway is a question of when
   rather than whether - and a runaway loop through an LLM spends real money
   while it happens. This is also the valve for the recursion that invoking a
   workflow as a node makes possible, which is why no separate mechanism is
   wanted for it.

.. stkh_req:: A stuck run is reported
   :id: STKH_STUCK_RUN
   :stakeholder: user
   :statement: Agconflo shall report a run in which no node can make further progress.

   The counterpart to the budget above: that one catches a run doing too much,
   this one a run doing nothing.

   One caveat decides whether it is correct at all. A node awaiting something
   external - a person, a network call - has to count as live rather than
   blocked, or a run legitimately parked on a human gate is reported as
   deadlocked. That is the agreement this requirement owes to the human-in-the-run
   requirement above.

.. stkh_req:: A failure says which failure it was
   :id: STKH_TYPED_FAILURE
   :stakeholder: maintainer
   :statement: Agconflo shall report which failure occurred when a node fails.

   This supersedes a placeholder rather than filling a gap. The design so far has
   an erroring node panic and the whole run stop, with no retries, no timeouts and
   no error edges - recorded openly as something to revisit once anything actually
   ran. A panic cannot say which failure occurred.

   The testing policy is what forces the issue: every expected failure mode gets a
   test asserting which error happened and how the system behaved afterwards,
   because a failure mode nobody can assert on is a failure mode nobody designed.
   That is impossible against a panic, so a real typed error model is needed
   earlier than the placeholder assumed, and this is the requirement every
   error-path test case is written against.

.. stkh_req:: A model can yield for more context
   :id: STKH_MODEL_YIELDS
   :stakeholder: user
   :statement: Agconflo shall let a model yield during its node's activation to a node or workflow that node is declared to call and continue with the context that call produces.

   A model working on a step often cannot know in advance everything it will
   need: it looks something up, asks a tool, consults another workflow, and
   carries on with what it got. Wiring can only supply what was known when the
   workflow was written, so without this every such step is either impossible
   or done outside the engine, where nothing records it.

   The shape is a yield rather than a loop inside the node, and that is the
   point of the requirement rather than a detail of it. An earlier view had an
   LLM node run its own tool loop and record each call and result as it went.
   A yield hands control back to the run instead: the thing called runs as a
   step of the run, its output is a context like any other, and the model
   continues with it added. Traceability then comes from how the call happens
   rather than from a log kept beside it, and a call is a point the run can be
   written down at and resumed from, rather than work inside an activation
   that an interruption throws away.

   What may be called is declared for the node, and only that. Which of the
   declared calls a model makes, and when, is the model's choice at run time -
   that is the compromise this requirement makes, and the one it limits.

   This constrains ``STKH_EXPLICIT_CONTEXT``: a node is to be given exactly the
   contexts wired to it, and a context a model yielded for was chosen during
   the run. The two have to agree, and the declaration of what a node may call
   is where they meet. It also leans on ``STKH_STEP_BUDGET``, since a call is
   work the run does, and on ``STKH_WORKFLOW_AS_NODE``, since a workflow is one
   of the things a model may call.

.. stkh_req:: Tools are reached through nodes
   :id: STKH_TOOLS_AS_NODES
   :stakeholder: user
   :statement: Agconflo shall let a model reach an external tool or MCP server only through a node or workflow that wraps it.

   Tools and MCP servers are how models reach the world, and the obvious way to
   support them is as a feature of their own beside the graph. That is exactly
   what is not wanted: a second way for context to reach a model, with its own
   rules, that the graph neither shows nor records.

   Wrapped in a node or a workflow, a tool is called the way anything else a
   model yields to is called, and what it returns is a context with a place in
   the run. The wrapper is ordinary - a node type anyone could write - which is
   what ``STKH_NO_PRIVILEGED_TYPES`` asks of everything Agconflo ships.

   It is separate from the requirement above because either can hold without
   the other. A model could yield to nodes and still be handed tools directly
   on the side, and tools could be wrapped in nodes that no model can call.

.. stkh_req:: A workflow runs from its documents alone
   :id: STKH_RUN_FROM_DOCUMENTS
   :stakeholder: user
   :statement: Agconflo shall let a person run a workflow from the documents that describe it without writing a program that hosts the run.

   A workflow is written as documents: its topology, the node types it uses,
   and the scripts that perform them. Running it has meant writing one thing
   more - a program against the engine's libraries that reads those documents,
   starts the run, keeps its record and hands a person their step - and
   building it before anything runs. Everything a workflow is made of is out
   of reach of the engine's toolchain but the one step that uses it.

   The program meant is the host of a run, not a node's script. A script is
   one of the documents, and writing it is authoring the workflow; what this
   rules out is having to write the host as well.

   Running a workflow includes carrying the run to its end. Resuming it after
   an interruption (``STKH_RESUMABLE_RUN``) and a person answering the step it
   awaits (``STKH_HUMAN_IN_RUN``) are part of running it, so a way of running
   that can start a run but not resume it or take the answer does not meet
   this.

   It is separate from ``STKH_LIVE_BEHAVIOUR`` because either can hold without
   the other. A node's behaviour changes without recompiling the engine while
   every run still needs a host written for it, and a host could be supplied
   for workflows whose behaviour is compiled in. It is also the first thing
   ``STKH_SELF_HOSTING`` asks, which is that the engine be usable before it
   builds itself.

   It names no interface. A command line, a website and a tool a model calls
   can each meet it, and which of them is the main one is a goal of its own.

.. stkh_req:: A tool changes nothing it was not granted
   :id: STKH_TOOLS_CONFINED
   :stakeholder: user
   :statement: Agconflo shall keep a tool a model uses from changing anything outside what the person running the workflow granted it.

   The models this is wanted with are often small local ones, and a small
   model given a tool that can write files or run commands will sooner or
   later use it wrongly: delete a folder it was not asked about, overwrite a
   file it misread, run a command it made up. A workflow that reaches the
   world through tools is only worth running with such a model if its mistakes
   stay inside what the person meant it to touch.

   What is granted is the person's to say when they run the workflow - which
   folders a tool may read, which it may change, what it may run - and not the
   workflow's or the model's. Inside a grant a tool may do anything the grant
   allows, mistakes included; this goal is about everything outside it.

   Accident, not attack. The goal is met against a model that misuses a tool
   it was given, not against code built to break out of whatever confines it -
   an exploit of the operating system's kernel, say. A requirement below it
   that claimed the second would claim more than this goal needs.

   It is separate from ``STKH_TOOLS_AS_NODES`` because either can hold without
   the other. A tool wrapped in a node is reached the way anything else a model
   calls is, and can still change whatever the process running it can; and a
   tool confined to its grant could still be handed to a model directly. It
   leans on ``STKH_NO_PRIVILEGED_TYPES``: granting is the person's for any node
   type alike, one Agconflo ships included, and ``STKH_RUN_FROM_DOCUMENTS``
   says who that person is - the one running the workflow, not a program they
   wrote.

.. stkh_req:: A tool runs in the environment its workflow names
   :id: STKH_TOOL_ENVIRONMENT
   :stakeholder: user
   :statement: Agconflo shall let a workflow name the environment each of its tools runs in, from what the person running it grants.

   Tools differ in what they need to do their work. A node that builds a Rust
   project needs a Rust toolchain, one that runs a project's tests needs its
   interpreter, and one that reads a file needs neither. With one environment
   for every tool of a run, each tool carries everything any of them needs,
   or some of them cannot work at all. And a build and the tests of what it
   built may need to share what the build left, while a third tool should
   see none of it, even where the three use the same environment.

   The workflow names the environment because it knows what its tools do,
   and a workflow handed to someone else says what its tools need in its own
   documents (``STKH_RUN_FROM_DOCUMENTS``). What a tool may touch stays the
   person's to grant (``STKH_TOOLS_CONFINED``), and so does which
   environments a run may use at all: the workflow asks, the person grants.

   It names no mechanism. What an environment is - an image, a container
   shared by name - is for the decisions below it to say.

   It is separate from ``STKH_TOOLS_AS_NODES`` and ``STKH_TOOLS_CONFINED``
   because both can hold without it: tools wrapped in nodes and kept to their
   grant can all run in the one environment the person chose, which is where
   the first slice of tools left them.

.. stkh_req:: A tool can run containers of its own, kept to its grant
   :id: STKH_TOOL_RUNS_CONTAINERS
   :stakeholder: user
   :statement: Agconflo shall let a tool run containers where the person running the workflow grants it, and keep what those containers change within what the tool was granted.

   A project whose build or tests start containers cannot be built or tested
   by a tool that cannot start one, and a check of such a project run by a
   tool is only part of the check. A development workflow was shown to need
   it (``EVD_GATE_NEEDS_A_CONTAINER_ENGINE``), which makes it a goal without
   asking (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``).

   The second half is what the first must not cost. A container started by a
   tool is the tool's own act, and what it changes counts as the tool's under
   ``STKH_TOOLS_CONFINED``; the machine's own container engine reaches the
   whole machine, so handing it over would meet the first half by breaking
   that goal.

   It is separate from ``STKH_TOOL_ENVIRONMENT`` because either can hold
   without the other: a tool can run in the environment its workflow names
   and still be unable to start a container, and a tool given its own
   containers could run in one environment for the whole run.

.. stkh_req:: A workflow gives a tool less than the person granted
   :id: STKH_TOOL_GIVEN_LESS_THAN_GRANTED
   :stakeholder: user
   :statement: Agconflo shall let a workflow keep a tool from changing a folder the person granted for changing, or have the tool's changes to it seen by no other run and gone when its run ends.

   A workflow that reads before it acts, and tries things out before it
   changes anything, holds steps that must not change the work, steps that
   must, and experiments whose files must not reach it and must not disturb
   each other. The person grants a folder for the run, once; which of its
   steps may change it is the workflow's to know. A development workflow was
   shown to need it (Felix-Ruh/agconflo-issues#6): its reading steps and its
   experiments were kept apart from the change only by a shell script that
   wrote a second grants file and copied the project for every check, and a
   step told to change nothing left files that reached the commit
   (``EVD_FIRST_FULL_RUN``). That makes it a goal without asking
   (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``).

   It gives a tool less, never more: what the person granted stays the most
   any tool of the run may change (``STKH_TOOLS_CONFINED``).

   It is separate from ``STKH_TOOLS_CONFINED`` and ``STKH_TOOL_ENVIRONMENT``
   because both can hold without it: every tool of a run kept to one grant,
   each in the environment its workflow names, may change everything that
   grant allows.

.. stkh_req:: A model is offered a tool that runs only the command its workflow fixes
   :id: STKH_TOOL_COMMAND_FIXED
   :stakeholder: maintainer
   :statement: Agconflo shall let a workflow offer a model a tool that runs only a command the workflow fixes, handed what the model fills in as that command's arguments.

   The maintainer's words of 2026-12-17, of the issue workflow offering its
   model a shell: "yes no pure shell. it can still request the additional
   context when it is running (though that too must get tracked; like, it
   has to get it from some other node. that was one of the requirements.
   even if that node is just an entry node giving the context directly from
   the system, effectively asllowing tool calls to get wrapped)", and "yes,
   I want it narrower. else it always reads the files with cat or other
   commands instead of cypher. a node that gets the cypher and returns the
   info for example would bee good etc." (Felix-Ruh/agconflo-issues#42).

   A tool that runs whatever command it is handed gives the model all a
   shell can do. So offered, the issue workflow's model read files with
   commands such as ``cat`` in 211 of its 327 shell calls on a fixture, and,
   by the maintainer's account, does so where a query of the project's
   requirements graph would answer.
   Fixed to one command, what the model fills in is that command's data and
   never shell: what the tool does is the workflow's to say, and when it is
   called and with what is the model's.

   It is separate from ``STKH_TOOLS_AS_NODES`` because either can hold
   without the other: a tool wrapped in a node may still run any command it
   is handed, and a fixed command could be run by no node. It is separate
   from ``STKH_TOOL_GIVEN_LESS_THAN_GRANTED``, which narrows what a tool may
   change, where this narrows what it runs.

.. stkh_req:: A model's calls are bounded by what they cost
   :id: STKH_CALLS_BOUNDED_BY_COST
   :stakeholder: maintainer
   :statement: Agconflo shall bound a run's model calls by what they cost, from a price the person running it gives for each model, and leave unbounded the calls of a model that costs nothing.

   The maintainer's words of 2026-12-13, of the count of model calls that had
   ended the issue workflow's steps: "that limit should be decided by what
   the calls actually cost, which should be specified per model in
   agconflo. the local model costs nothing." A count of calls bounds what a
   run spends only as far as every call costs alike, and a model that costs
   nothing is stopped by it for no saving at all
   (``EVD_AGCONFLO_RUN_ENDED_AT_THE_CALL_LIMIT``).

   What a model costs is the person's to say, as the model is: the person
   pays, at the price their provider charges them, or nothing for a model on
   their own machine. A model whose price nobody gave keeps a count of
   calls, since a bound nobody can compute is no bound.

   It narrows ``STKH_STEP_BUDGET`` for the calls inside a step;
   ``STKH_STEPS_BOUNDED_BY_COST`` narrows it for the steps.

.. stkh_req:: A run's steps are bounded by what its models cost
   :id: STKH_STEPS_BOUNDED_BY_COST
   :stakeholder: maintainer
   :statement: Agconflo shall bound a run's steps by what its models cost, from the price the person running it gives for each model, and leave unbounded the steps of a run whose models cost nothing.

   The maintainer's words of 2026-12-13, of the step budget that had ended
   the issue workflow's first stage: "same as with the model calls. this
   should only be decided by the model price, now part of the model
   definition. the local model is still free and shouldn't be limited in
   calls." Of the 120 steps that stage was allowed, 112 were shell calls,
   and not one of the 120 cost anything
   (``EVD_AGCONFLO_RUN_ENDED_AT_THE_BUDGET``).

   A step costs what its model calls cost and nothing more: a tool's, a
   script's or a person's step costs no money. A run whose models all have a
   price is bounded by what it spends (``STKH_CALLS_BOUNDED_BY_COST``), and
   one whose models cost nothing by nothing. A run that can call a model
   whose price nobody gave keeps its count of steps, since a bound nobody
   can compute is no bound.

   It narrows ``STKH_STEP_BUDGET``: a configured budget holds a run only
   where a model has no price. That goal also called the budget the valve
   for a workflow invoking itself; on models that cost nothing such a run
   goes on until the person stops it or, at the latest, until the record of
   the next run cannot be kept (``DEC_NESTING_ENDS_WHERE_NO_RECORD_FITS``).

.. stkh_req:: A role is played by models in an order of preference
   :id: STKH_MODELS_IN_ORDER_OF_PREFERENCE
   :stakeholder: maintainer
   :statement: Agconflo shall let the person running a workflow give each role several models in an order of preference, and send each request a step makes to the first of them that can take it.

   The maintainer's words of 2026-12-15, of a plan that gave a role one
   larger model to fall back on: "should it be a hardcoded "wider" model?
   Shouldn't it be allowed to just configure all the models you want in
   that and for each node note a sequence of preferences of models defined
   in the models json (it already has to define one model; it would then
   just be a sequence of them, where the first one get prioritized over
   later ones etc)? (which could also include other factors, like being
   able to read images, which could be yet another model capability, so
   it'd then have to fall back to the third model, assuming the first two
   don't have it; then arbitrary capabilities could be defined per model;
   context size just being one)"

   What a model can take is the person's to say, as which model plays a
   role is (``STKH_PROVIDER_CHOICE``): the same weights served with a small
   context are faster and with a large one hold more
   (``EVD_STEPS_PRESET_MEASURED``), and only the person knows what their
   machine or provider serves. The size of a request is the one thing a
   model can be unable to take today; the goal names others to come.

.. stkh_req:: A step whose request outgrows its model goes on with a larger one
   :id: STKH_OUTGROWN_STEP_GOES_ON
   :stakeholder: maintainer
   :statement: Agconflo shall go on with a later model of a role from the request an earlier one could not hold, and switch between models that cannot be loaded at once only between requests, and back only once no step needs the later one.

   The maintainer's words of 2026-12-14, of a run whose step had outgrown
   its model's context: "instead of failing the whole flow, it should just
   fail the latest turn and use the other endpoint; even though that
   unloads the model for other subagents, so instead it has to get a lock
   for the large context one, wait until all other subagents also do a
   toolcall, then those get locked and only that long agent can continue
   until it's finished. then the short context model gets ,loaded again and
   the locked other agents can continue". And of 2026-12-15: "Before
   ejecting the small all agents should pause at tool calls. And the long
   agent should then not fail, but retry from the last toolcall or *step*",
   and "when swapping back it just needs to keep track which requests are
   actually long and only change back once no long requests keep being
   there."

   A step's window only grows, so a step that outgrew a model needs a larger
   one for the rest of its work, and redoing what it did is time spent for
   nothing (``EVD_STEP_OUTGREW_ITS_MODEL``). Two presets of one model on one
   server are loaded one at a time, and loading one loses the other's cache
   (``EVD_SERVER_SWAPS_BETWEEN_REQUESTS``), so a switch at every request
   would cost more than the larger model's slower generation.

.. stkh_req:: A command's exit status is read apart from what it printed
   :id: STKH_COMMAND_STATUS_APART
   :stakeholder: user
   :statement: Agconflo shall give whoever reads what a command run in a workflow came to the command's exit status apart from what it printed.

   A step deciding by a command - whether a check passed, whether an edit
   was applied - decides by its exit status, and what an exit status can
   decide is code's to decide (``RULE_FIX_CODE_BEFORE_A_MODEL``). Handed the
   status as a line of text in front of the output, every reader parses
   that line and holds to where it stands by a convention nothing states. A
   development workflow was shown to need it
   (``EVD_EXIT_STATUS_READ_FROM_TEXT``), which makes it a goal without
   asking (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``).

   It is separate from ``STKH_TOOLS_AS_NODES`` because either can hold
   without the other: a tool reached through a node can give its status
   back inside its text, and a command run by no node could still give its
   status apart.

.. stkh_req:: A run's model calls can be read back afterwards
   :id: STKH_MODEL_CALLS_READ_BACK
   :stakeholder: user
   :statement: Agconflo shall let whoever reviews a run after it ran read, for each model call the run made, what the model reasoned before it answered, how many tokens the call took and how long it took.

   A step asked for one word may think for thousands of tokens before it
   answers, and when the word is wrong, the reason is in the thinking. A
   development workflow was shown to need it: a wrong verdict's reasoning
   could be read only in the files of a logger put between the engine and
   the model server, matched to the run by hand (``EVD_FIRST_FULL_RUN``),
   which makes it a goal without asking (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``).

   It is separate from ``STKH_PROVENANCE`` because either can hold without
   the other: provenance traces the bytes a node was given, and a model's
   reasoning is given to no node; a run could keep every reasoning and still
   lose where an input came from.

.. stkh_req:: A model call that never ends is ended at a ceiling the person sets
   :id: STKH_CALL_CEILING
   :stakeholder: user
   :statement: Agconflo shall let the person running a workflow set for each model the most tokens one of its answers may take, and end a call that reaches it saying which ceiling it reached.

   A call that never comes back holds its run until someone kills it, and
   nothing in a run bounds one call: a step asked for four lines thought for
   588 s and 21,974 tokens before it answered, sent with no request option
   at all (``EVD_A_STEP_THOUGHT_TEN_MINUTES``). The issue workflow was shown
   to need it, which makes it a goal without asking
   (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``). In the maintainer's narrowing of
   2026-12-12 it is a guard set far above what any step needs, and never a
   way to make a step think less (``RULE_NO_CAP_ON_THINKING``).

   It is separate from ``STKH_CALLS_BOUNDED_BY_COST`` because either can
   hold without the other: the calls of a model that costs nothing are left
   unbounded by cost, and a run bounded by what it spends can still wait for
   ever on one call that is not charged until it ends.

.. stkh_req:: A step's failure can be the result of its pass, and the work goes on
   :id: STKH_PASS_FAILURE_KEPT
   :stakeholder: user
   :statement: Agconflo shall let a workflow say that the failure of one of its steps is the result of that step's pass, the failure told apart from what the step makes, and go on from it.

   A repetition whose passes each work on what the one before left, such as
   a series of edits each made on the code the last one committed, meets a
   pass whose step cannot be done. The issue workflow's driver goes on from
   such an edit, noting it failed (Felix-Ruh/agconflo-issues#39), which makes
   it a goal without asking (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``); measured
   on the engine as it was (``EVD_PASS_FAILURE_ENDS_THE_LOOP``). A failure
   not declared so still ends the run (``STKH_TYPED_FAILURE``).

   It is separate from ``STKH_ITEM_FAILURE_KEPT`` because either can hold
   without the other: the items of a list are independent and given back as
   one list, while a pass's failure is read by the steps after it, and a
   list's items could be kept failed while a loop's pass still ends its run.

.. stkh_req:: A credential the person grants reaches only the steps a workflow wires
   :id: STKH_TOOL_SECRET_WIRED_ONLY
   :stakeholder: user
   :statement: Agconflo shall let the steps a workflow wires use a credential the person running it grants, and let no model's call reach it.

   The maintainer's goal for the issue workflow as one run, approved on
   2026-12-18: the grants give a named tool the app's key, only wired steps
   of that tool can use it, and no model's call can ("So the engine needs a
   new, general capability, and that decision changes" ok approved). Asked
   to be fixed next the same day: "add these as issue(s) and fix them next"
   (Felix-Ruh/agconflo-issues#51).

   It is separate from ``STKH_TOOLS_CONFINED`` because either can hold
   without the other: a tool changing nothing it was not granted can still
   hand a model the key it was granted, and a key kept from every model says
   nothing of what a tool may change.

.. stkh_req:: One workflow's documents run on projects that differ
   :id: STKH_WORKFLOW_FITS_ITS_PROJECT
   :stakeholder: user
   :statement: Agconflo shall let one workflow's documents run unchanged on projects that differ in the commands their tools run and in the tools their steps are offered.

   The issue workflow runs on Agconflo, which has a requirements graph, and
   on projects without one, and a script has rewritten a copy of its
   documents for each (Felix-Ruh/agconflo-issues#53). The maintainer, on 2026-12-18:
   "Everything that would need "workarounds" outside it should get new
   engine features instead"; and of this one, later that day: "I'll compact
   after deciding that before building 53".

   It is separate from ``STKH_RUN_FROM_DOCUMENTS`` because either can hold
   without the other: a workflow can be run from its documents with no host
   written for it and still need them rewritten for each project, and a
   host written for one workflow can fit it to many projects.

.. stkh_req:: A run asks its caller and goes on with the answer
   :id: STKH_RUN_ASKS_ITS_CALLER
   :stakeholder: user
   :statement: Agconflo shall let a run ask whoever called it, a person or a program, over the process's standard streams and go on with the answer in the same run, keeping what its steps were working on.

   The maintainer, on 2026-12-18: "I'd want to have the option for a tool
   (which nodes can use), which takes user input from stdio, so when eg an
   existing decision gets touched it doesn't just fail the whole flow, but
   can get input from its caller [could be me, could be you, could be dsh
   or anything else, thats why stdio]"; and, told that a person's step
   already exists, "I'd still like for it to be stdio"
   (Felix-Ruh/agconflo-issues#54).

   It is separate from ``STKH_HUMAN_IN_RUN`` because either can hold
   without the other: a person supplies a context to a run that ends its
   process to wait and is answered from its record later, and a run asking
   the program that called it has no person taking part.

.. stkh_req:: A run nobody answers goes on where its workflow says
   :id: STKH_DEFAULT_WHERE_NOBODY_ANSWERS
   :stakeholder: user
   :statement: Agconflo shall let a workflow say which way a run goes at a step that would ask its caller, for a run whose caller does not answer.

   Asking the caller is the exception, the maintainer ruled on 2026-12-18:
   it "should really just be the exception, and also be turned off and then
   just fail like it did before". A run nobody watches should go on as it
   would without the ask, not hold itself for an answer that will not come
   (``EVD_PERSON_ROUTER_HOLDS_A_RUN_NOBODY_ANSWERS``).

.. stkh_req:: A step runs again for the items its results name
   :id: STKH_ITEMS_NAMED_BY_RESULTS
   :stakeholder: user
   :statement: Agconflo shall let a workflow run a step again for the items its earlier results name until they name none, within a limit the workflow sets.

   Going through a list can turn up more to go through: a file read names a
   caller nobody listed, a test written shows a case nobody thought of, an
   answer asks one more query. The maintainer approved six such loops for
   the one development workflow on 2026-12-18, each to stop "when a round
   brings nothing new", with a cap set for quality first
   (Felix-Ruh/agconflo-issues#4, entries 17 to 19). Built as drawn, such a
   loop ran for ever (``EVD_ROUNDS_NEVER_END``).

   It is separate from ``STKH_EACH_ITEM`` because either can hold without
   the other: a list gone through once leaves what its results name, and
   rounds could go through the items one at a time by hand.

.. stkh_req:: A workflow ends in one of several named ways
   :id: STKH_WORKFLOW_ENDS_IN_NAMED_WAYS
   :stakeholder: user
   :statement: Agconflo shall let a workflow end in one of several ways it names, saying which it reached, and let a workflow invoking it go on according to that way.

   A workflow can stop by design before its last step: the reproduction
   does not show the defect, nothing needs changing, a test shows the code
   wrong. The one development workflow the maintainer approved on
   2026-12-18 draws seven such endings, "ends 0: committed" to "ends 8",
   most inside a phase that another workflow invokes
   (Felix-Ruh/agconflo-issues#4). Ended so today, the step invoking it
   failed, and the run with it (``EVD_INVOKED_ENDING_EARLY_FAILS``).

   It is separate from ``STKH_WORKFLOW_AS_NODE`` because either can hold
   without the other: a workflow ending one way can be invoked, and a
   workflow ending in named ways would be worth having run alone.

.. stkh_req:: A workflow goes on one way where a tool's command succeeds and another where it fails
   :id: STKH_TOOL_COMMAND_DECIDES
   :stakeholder: user
   :statement: Agconflo shall let a workflow go on from a tool's step one way where its command succeeded and another where it failed.

   A gate is a command, and what it decides is its exit status. The one
   development workflow draws a gate that goes on where it passes and ends
   the run where it fails (Felix-Ruh/agconflo-issues#72); without this a
   script beside every tool reads the status and says the way
   (``EVD_TOOL_RESULTS_NOT_GONE_ON_FROM``). Shown to be needed, it is a goal
   without asking (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``).

   It is separate from ``STKH_COMMAND_STATUS_APART`` because either can hold
   without the other: a status given apart still leaves a step to decide by
   it, and a run could take its way by a status no step is shown.

.. stkh_req:: A tool's command can be one that has to succeed
   :id: STKH_TOOL_HAS_TO_SUCCEED
   :stakeholder: user
   :statement: Agconflo shall let a workflow say that a tool's command has to succeed, and fail the step whose command did not, saying what the command said.

   A push, or a read of an issue, that failed leaves nothing to go on from,
   and the steps after it work on the text of an error. A development
   workflow was shown to need it (Felix-Ruh/agconflo-issues#72), which makes
   it a goal without asking (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``).

   It is separate from ``STKH_TOOL_COMMAND_DECIDES`` because either can hold
   without the other: a workflow may have nowhere to go from a failed push,
   and a gate's failure is one of the two answers it is asked for.

.. stkh_req:: What a tool prints can be a list, taken item by item
   :id: STKH_TOOL_PRINTS_A_LIST
   :stakeholder: user
   :statement: Agconflo shall let a workflow say that what a tool prints is a list and run a step once for each item of it.

   A search prints what it found, one thing a line, and the step after it
   looks at each. Taken part by part, what a tool printed was one item
   beside its status line (``EVD_TOOL_RESULTS_NOT_GONE_ON_FROM``). A
   development workflow was shown to need it (Felix-Ruh/agconflo-issues#72),
   which makes it a goal without asking
   (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``).

   It is separate from ``STKH_EACH_ITEM`` because either can hold without the
   other: a list a script makes is gone through item by item with no tool in
   the run, and a tool's list could be split by a step written for it.

.. stkh_req:: A step's script calls a node type with inputs it worked out
   :id: STKH_SCRIPT_CALLS_A_NODE_TYPE
   :stakeholder: user
   :statement: Agconflo shall let a step's script call the node types its workflow names for it with inputs the script worked out, each call a step of the run, and go on with what it gives back.

   A step of code that searches for each of several names, or commits with a
   message it put together, knows what to run only once it has worked it
   out. Eleven steps of the one development workflow are drawn so, each as
   one block (Felix-Ruh/agconflo-issues#72), where a script can call nothing
   (``EVD_TOOL_RESULTS_NOT_GONE_ON_FROM``). Shown to be needed, it is a goal
   without asking (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``).

   It is separate from ``STKH_MODEL_YIELDS`` because either can hold without
   the other: a model calls what it chooses to in a step that has one, and a
   script calls what its author wrote in a step that may ask no model.

.. stkh_req:: Every item of a list is gone through, and those that ended each way handed on apart
   :id: STKH_ITEMS_APART_BY_ENDING
   :stakeholder: user
   :statement: Agconflo shall let a workflow go through every item of a list whose step ends in several ways, and hand on the items that ended each way apart from the others.

   Judging each item of a list sorts it: a rule is broken or not, a finding
   kept or dropped, a requirement allowed to change while the others are
   still to be judged. What comes after reads one kind alone, and needs
   every item judged. A list stopping at the first item of the second kind
   gives neither (``EVD_LIST_STOPS_AT_A_JUDGED_ITEM``). A development
   workflow was shown to need it on 2026-12-21
   (Felix-Ruh/agconflo-issues#71).

   It is separate from ``STKH_EACH_ITEM``, which gives every result back as
   one list, and from ``STKH_WORKFLOW_ENDS_IN_NAMED_WAYS``, whose ways say
   where a workflow goes on, because each can hold without the others: a
   list can be given back whole by a step that ends one way, and a workflow
   can end in named ways and never go through a list.

.. stkh_req:: A list is taken no further than a number of its items, and what was left is said
   :id: STKH_LIST_TAKEN_SHORT
   :stakeholder: user
   :statement: Agconflo shall let a workflow take no more items of a list than a number it sets, and say how many of how many it took.

   What makes a list does not know how much of it is worth the work: a model
   asked for the three findings that matter gives four, and each is an issue
   filed or a run of its own. Which are left has to be seen by whoever reads
   the run, or a finding is lost where nobody looks. A development workflow
   was shown to need it on 2026-12-21, "3 at most" of the findings kept
   (Felix-Ruh/agconflo-issues#71).

   It is separate from ``STKH_EACH_ITEM`` because either can hold without
   the other: a list can be gone through whole each time, and a limit on
   what is taken of one would be worth having were its items worked by a
   single step.

.. stkh_req:: A context many steps read reaches each without a wire
   :id: STKH_CONTEXT_READ_BY_MANY
   :stakeholder: user
   :statement: Agconflo shall let many steps of a workflow read one context without a wire to each, made by a step of the workflow or given by whoever starts its run.

   Some texts are read all over a workflow: what the work is to do, and the
   rules it is held to. Wired, each is an edge into nearly every step, and a
   parameter of every workflow between a step reading it and where it is
   made. The one development workflow the maintainer approved on 2026-12-18
   draws neither of its two, and says beside the drawing which steps read
   them (Felix-Ruh/agconflo-issues#4). A node type could declare that it
   reads one, and ran without it (``EVD_GLOBAL_READ_AS_NOTHING``).

   ``STKH_EXPLICIT_CONTEXT`` names it as the one exception to a step seeing
   only what was wired to it. It is separate because either can hold without
   the other: every step can be given exactly what is wired to it with no
   context read otherwise, and one read by many could reach a step unrecorded.

.. stkh_req:: A step reads what an earlier step was given
   :id: STKH_STEP_READS_WHAT_ANOTHER_WAS_GIVEN
   :stakeholder: user
   :statement: Agconflo shall let a step of a workflow read what an earlier step was given as well as what it made.

   What is judged is judged for what it was made for: the edit beside the item
   it was to do, the verdict on a test beside the test. The one development
   workflow the maintainer approved on 2026-12-18 draws many steps judging a
   thing two or three steps after it was made
   (Felix-Ruh/agconflo-issues#73), where a step's output alone could be read
   (``EVD_INPUTS_NOT_READ_WHERE_NEEDED``). Shown to be needed, it is a goal
   without asking (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``).

   It is separate from ``STKH_EXPLICIT_CONTEXT`` because either can hold
   without the other: a step can be given exactly what is wired to it where
   only outputs can be wired, and could be given what another step was given
   with no wire saying so.

.. stkh_req:: A workflow goes through a list whoever runs it hands over
   :id: STKH_LIST_HANDED_TO_A_WORKFLOW
   :stakeholder: user
   :statement: Agconflo shall let a workflow run a step once for each item of a list given to it by whoever runs it, a person or another workflow.

   Each item of a list can itself be a list: the alternatives of each
   decision. The one development workflow draws one loop inside another so,
   the inner one's list the item the outer one is at
   (Felix-Ruh/agconflo-issues#73), and a workflow could go through no list but
   one of its own making (``EVD_INPUTS_NOT_READ_WHERE_NEEDED``). Shown to be
   needed, it is a goal without asking (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``).

   It is separate from ``STKH_EACH_ITEM`` because either can hold without the
   other: the lists a workflow's own steps make can all be gone through where
   none can be handed to it, and one handed to it could be the only one it
   goes through.

.. stkh_req:: A workflow says what each thing it hands to another is for
   :id: STKH_HANDED_OVER_BY_NAME
   :stakeholder: user
   :statement: Agconflo shall let a workflow invoking another say which input of which of that workflow's steps each thing it hands over is.

   An invoked workflow's first step may work on two things from outside, as an
   edit on its item and the approach to take, drawn so in the one development
   workflow (Felix-Ruh/agconflo-issues#73). A thing handed over was named for
   the one step it went to, which could take no second
   (``EVD_INPUTS_NOT_READ_WHERE_NEEDED``). Shown to be needed, it is a goal
   without asking (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``).

   It is separate from ``STKH_WORKFLOW_AS_NODE`` because either can hold
   without the other: a workflow each of whose steps takes one thing from
   outside can be invoked, and a mapping could be written for one that is only
   run by a person.

.. stkh_req:: A run stopped by a step that found no usable answer goes on with that step asked anew
   :id: STKH_FAILED_STEP_ASKED_ANEW
   :stakeholder: user
   :statement: Agconflo shall let whoever runs a workflow go on with a run that a step's failure over its model's answers stopped, that step asking its model anew.

   A model answers otherwise when it is asked again, and a step whose script
   could use none of its answers is a step of minutes in a run of hours. A
   development workflow was shown to need it on 2026-12-22, when a run ended
   over one step and could only be started over
   (Felix-Ruh/agconflo-issues#76, ``EVD_RUN_ENDED_OVER_A_LENGTH``). Shown to be
   needed, it is a goal without asking (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``).

   It is separate from ``STKH_RESUMABLE_RUN`` because either can hold without
   the other: a run interrupted anywhere can be resumed with every answer it
   was given, which is what kept such a step failing, and a failed step could
   be asked anew in a process that never ended.

.. stkh_req:: Whoever grants a tool containers says where their data is kept
   :id: STKH_ENGINE_DATA_PLACED
   :stakeholder: user
   :statement: Agconflo shall let the person running a workflow say where the data of the containers they let its tools run is kept.

   A need that running the Agconflo workflow showed (``EVD_ENGINE_DATA_WRITES``), under
   ``STKH_ENGINE_FROM_WORKFLOW_NEEDS``: images and containers of a tool are worth nothing
   after its run and write a lot, and a disk wears by what it is written. The maintainer
   on 2026-12-29, of what such engines write: "that can then later all be moved to the old
   ssd".

   It is separate from ``STKH_TOOL_RUNS_CONTAINERS`` because either can hold without the
   other: containers a tool runs change nothing it was not granted wherever their data
   lies, and their data placed as asked says nothing of what they may change.

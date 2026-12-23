==================================
Decisions about running a workflow
==================================

What a run is, how it is driven, and what makes one end. ``decisions/workflow``
settles what a workflow is made of and ``decisions/topology`` how it is written
down; these are the choices the first execution slice is written against, and
they are about what happens once a definition is sound.

Four of them rest on the prototype recorded in ``evidence/run``, which is a
different footing from the decisions above. Those were judgements about a model,
taken before anything was built. These were taken after building the thing once
and reading what it did, and each of the four names the finding that decided
it. The other four are judgements, and none of them is a measurement wearing a
judgement's clothes - where a decision below says a shape was rejected, it was
rejected on an argument, and the argument is written out.

Those are the first eight. The ninth was taken a day later on measurements of
the run itself rather than of the prototype: what a run does with an output that
contradicts a declaration, once it has been shown to accept two kinds of them
without a word. The tenth, last in the file, was taken the same day on two more
such measurements: where a run's identifiers are kept unambiguous.

Two more were taken by the maintainer on 2026-09-26, when a node became able
to run more than once: how a run pairs the contexts on a node's edges pass by
pass, and which contexts stay the same for every pass. They supersede the first
decision below, which said no instance ran twice, and the one that waited for
every bound parameter whether required or optional. The two after them follow
from the first of those, and were taken while specifying it: a node runs again
only on something new, and an instance that cannot run again leaves its output
standing.

The three after them, taken on 2026-10-04 on measurements of those four,
supersede all four: a pass is what the wiring says it is, a node whose inputs
cannot share one is refused before the run starts, and no output is declared
standing.

The last two, taken the same day on measurements of those three, supersede the
decision that a run gives a wired parameter its first context, and where the
pairing is checked: a binding's first context is declared in the workflow, so
a node whose inputs share no pass is a defect of the wiring. The one after it,
taken on 2026-12-17, restates that one once a binding may name alternatives.
The last two, taken on 2026-12-20, are about an instance ordered after another
that hands it nothing: what it waits for, and what a run's record keeps of it.

What this slice does not settle is as load-bearing as what it does, so it is
named here rather than left to be inferred. Nothing below decides whether node
behaviour is eventually asynchronous, whether the engine acquires a runtime, how
a node's behaviour is written, how a context reaches a provider, or how a run
survives a restart. Nothing in this project records a decision on any of them,
so none is being superseded, and the first decision below is deliberately shaped
to leave every one of them open.

.. dec:: A run is driven by its caller
   :id: DEC_RUN_IS_DRIVEN
   :dec_status: accepted
   :decided_on: 2026-09-22
   :decided_in: PR_17
   :statement: Agconflo shall run a workflow by handing its caller one activation at a time rather than by running node behaviour itself.

   The engine decides what may run and what a node is given; performing the
   activation is the caller's, and the result comes back as a value. Nothing in
   the core opens a file, calls a provider, spawns a thread or awaits anything.

   Two alternatives were rejected, and neither on taste.

   A trait the core calls - ``NodeBehaviour``, implemented by the host - puts the
   behaviour boundary inside the core before ``STKH_LIVE_BEHAVIOUR`` has a
   feature to shape it, and the shape is exactly what that goal is about. Made
   asynchronous, which is what a provider call needs, it also forces the choice
   of a runtime now, for a slice that performs no input or output at all.

   An asynchronous engine throughout was the other, and it costs the same
   runtime for the same absent benefit. Every test of this slice would become a
   test of a runtime, and what is being tested here - which instance may
   activate, what it is given, how a run ends - has nothing asynchronous in it.

   Three things this buys, and the first is why it is worth a decision rather
   than an implementation note. A failure becomes a value the caller hands back,
   which is what makes ``STKH_TYPED_FAILURE`` expressible at all before there is
   any node behaviour to fail. A run that is waiting is a run nobody has fed, so
   a person taking part in one and a run surviving a restart stay reachable
   without redesigning this. And a test needs no runtime, no clock and no
   provider to drive a run to any of its endings.

   What it does not settle is named above, and the reason it does not is that
   the caller is free to be asynchronous without the core knowing. That freedom
   is the point, and it is the claim most worth disproving early: it rests on an
   argument rather than on a measurement, because the prototype's caller was
   synchronous.

.. dec:: A bound parameter is waited for
   :id: DEC_BINDING_IS_AWAITED
   :dec_status: superseded
   :decided_on: 2026-09-22
   :decided_in: PR_17
   :supported_by: EVD_RUN_OPTIONAL_BY_ORDER
   :statement: Agconflo shall wait for every parameter an instance binds before activating that instance, whether the parameter is declared required or optional.

   Optional says what a definition may leave unwired, not what may arrive late.
   ``DEC_DECLARED_PARAMETERS`` puts it in those words - optional parameters are
   "what lets a node be useful with less than everything wired" - so the
   declaration is about wiring, and once a binding exists the wire is there and
   the value is coming.

   The alternative is to ask readiness of the required parameters alone, which
   is the obvious reading and was what the prototype did. It was measured giving
   one definition two different answers depending on where a line sat in the
   document (``EVD_RUN_OPTIONAL_BY_ORDER``): a consumer written below its
   optional producer received that input, and written above it did not. Nothing
   reported the difference and both runs completed.

   That is the failure this project exists to rule out rather than an
   inconvenience. What a node saw would be decided by the order instances happen
   to be written in, which no author controls deliberately and no reader would
   suspect, and the run log would record an input that another arrangement of
   the same file would not have produced.

   The cost is accepted and worth stating: an optional parameter that is bound
   can no longer make a node run sooner. Nothing is lost that a definition
   cannot express, since leaving the parameter unbound says exactly that.

.. dec:: A run's arguments are held per entry parameter
   :id: DEC_ARGUMENTS_PER_ENTRY
   :dec_status: superseded
   :decided_on: 2026-09-22
   :decided_in: PR_17
   :supported_by: EVD_RUN_ENTRY_NAME_SHARED
   :statement: Agconflo shall hold a run's arguments under the entry instance and parameter each one fills rather than under a parameter name alone.

   ``DEC_WORKFLOW_SIGNATURE`` makes a workflow's entry nodes its typed parameter
   list, and the obvious reading of that is one argument per parameter name.
   Measured, that reading hands one context to two parameters that merely share
   a name (``EVD_RUN_ENTRY_NAME_SHARED``): two entry instances each declaring
   ``seed``, for context types ``Seed`` and ``Other``, both received the same
   argument and the run completed.

   Two instances of one node type are ordinary rather than exceptional, and they
   necessarily declare the same parameter names, so the collision is the common
   case and not a contrived one.

   Refusing a definition whose entry instances share a parameter name was the
   alternative. It was rejected for placing the refusal where it cannot be
   explained: the wiring is sound, an entry instance's parameters are not wired
   at all, and what a definition declares is what ``ARCH_WIRING`` keeps out of
   that feature. Addressing an argument by the instance it fills makes the
   question disappear rather than answered.

   It follows that a workflow's signature is a list of instance-and-parameter
   pairs rather than of names, which is what a caller binding to a workflow as a
   node will eventually have to name. That is not settled here.

   One shape this leaves is not a collision and has to be said outright, because
   it is the one an implementation gets wrong without noticing. An entry
   instance may also carry a binding: ``components/wiring`` records it among the
   shapes still open, the validator checks it like any other binding for its
   source and its type, and a loop closing back onto an entry node draws exactly
   that. The parameter then has two sources, the argument and the wire, and no
   ground to prefer either. Taking the argument and ignoring the wire is what
   the prototype did, silently, which is the answer this decision exists to
   refuse, so a run is refused instead, under the decision below.

.. dec:: A run that cannot start is refused rather than stuck
   :id: DEC_RUN_REFUSED_BEFORE_IT_STARTS
   :dec_status: superseded
   :decided_on: 2026-09-22
   :decided_in: PR_17
   :supported_by: EVD_RUN_MISSING_ARGUMENT_QUIESCES
   :statement: Agconflo shall refuse to start a run whose workflow is invalid or whose entry parameters do not each have exactly one source of their declared type rather than reporting either as a run unable to proceed.

   A refusal and an ending are different kinds of answer. A refusal is about what
   the caller supplied, is known before any instance has been looked at, and
   names the one thing to fix. An ending is about what happened.

   Three faults are refusals here: the workflow carries wiring defects, an
   argument for a required entry parameter is missing or is of a context type
   the declaration does not name, and an entry instance's parameter is bound as
   well as supplied, which gives it two sources and is argued under
   ``DEC_ARGUMENTS_PER_ENTRY``.

   Measured, the prototype conflated them (``EVD_RUN_MISSING_ARGUMENT_QUIESCES``):
   started with no arguments, a two-node workflow reported the same quiescence,
   naming both instances as waiting, as two instances bound to each other in a
   cycle. The cycle is a property of the definition and quiescence is the honest
   way to find it; the missing argument is a fault in the call, and reporting it
   by listing every waiting instance buries it.

   This is also where ``STKH_WIRING_CHECKED`` stops being about the
   representation and starts being about enforcement. The validator says what
   makes a workflow invalid and answers when it is asked; that goal says the
   engine refuses, and refuses before anything has happened. A run is the first
   thing in this project that can be said to have started, so it is the first
   place that half can be met.

.. dec:: A run's arguments are held per parameter
   :id: DEC_ARGUMENTS_PER_PARAMETER
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_67
   :supersedes: DEC_ARGUMENTS_PER_ENTRY
   :supported_by: EVD_RUN_ENTRY_NAME_SHARED
   :statement: Agconflo shall hold a run's arguments under the instance and parameter each one fills rather than under a parameter name alone.

   What ``DEC_ARGUMENTS_PER_ENTRY`` decided stands for every instance rather
   than for entry instances, which there are none of any more
   (``STKH_RUN_FROM_ANY_PARAMETER``). An argument is a context given to one
   parameter of one instance, and two instances of one node type declare the
   same parameter names, so addressing by name alone hands one context to two
   parameters (``EVD_RUN_ENTRY_NAME_SHARED``).

   It follows that a workflow's signature is a list of instance-and-parameter
   pairs rather than of names (``DEC_SIGNATURE_IS_WHAT_NOTHING_BINDS``).

.. dec:: A run is refused unless every input is given
   :id: DEC_RUN_REFUSED_UNLESS_EVERY_INPUT_GIVEN
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_67
   :supersedes: DEC_RUN_REFUSED_BEFORE_IT_STARTS
   :supported_by: EVD_RUN_MISSING_ARGUMENT_QUIESCES
   :statement: Agconflo shall refuse to start a run whose workflow is invalid or whose parameters nothing binds are not each given exactly one context of their declared type, rather than report either as a run unable to proceed.

   What ``DEC_RUN_REFUSED_BEFORE_IT_STARTS`` decided stands, asked of the
   parameters nothing binds rather than of entry instances'. A refusal is about
   what the caller supplied and names the one thing to fix; an ending is about
   what happened. Measured, a missing argument read as quiescence names every
   waiting instance and buries the one context to give
   (``EVD_RUN_MISSING_ARGUMENT_QUIESCES``).

   It matters more now than it did. A parameter nothing binds is an input
   rather than a wiring defect (``STKH_RUN_FROM_ANY_PARAMETER``), so a
   forgotten binding reaches no validator, and this refusal is the first thing
   to name it - before any node runs, as ``STKH_WIRING_CHECKED`` asks.

   A context given to a parameter a binding fills is refused: that parameter
   is not one of the workflow's, and a first context for its binding is
   declared in the workflow (``DEC_FIRST_CONTEXT_DECLARED``). Two given for
   one parameter are refused too.

.. dec:: A context given for a bound parameter is the first its edge holds
   :id: DEC_ARGUMENT_FIRST_ON_ITS_EDGE
   :dec_status: superseded
   :decided_on: 2026-09-26
   :decided_in: PR_68
   :statement: Agconflo shall hold a context a run is given for a parameter a binding fills as the first context that edge holds, before any context walked along the binding.

   A run may be given a context for any node's parameter
   (``STKH_RUN_FROM_ANY_PARAMETER``), and one a binding fills is how a
   repetition starts: a drafter reading the draft its router sends back has
   nothing on that edge before the router has run, which needs the drafter
   to have run first. Given an empty draft, the first pass has what it needs,
   and each pass after takes what the router walked.

   Its place is fixed, not the order things happened in: it is the binding's
   pass 0, and the passes of what the binding carries are its passes 1
   onward (``DEC_PASS_CLOCKS``), even when the binding's source produced before
   the instance ran, so what a pass is given does not depend on the order of
   the definition's instances. It was first written against per-edge
   generations (``DEC_EDGE_GENERATIONS``), where it was generation 0 of its
   edge.

   A key on the binding naming an instance to take the first context from was
   the alternative the planning started with, and needs a node whose only
   work is to produce an empty context, and a second name on a binding that
   ``DEC_BINDING_BY_PORT`` gives one. The maintainer chose the run's context,
   which every parameter can already be given.

.. dec:: A started run ends in exactly one way
   :id: DEC_RUN_ENDS_ONE_WAY
   :dec_status: accepted
   :decided_on: 2026-09-22
   :decided_in: PR_17
   :statement: Agconflo shall end a run it has started in exactly one of completion, a node's failure, an exhausted budget and quiescence.

   Four endings, and the set is closed on purpose. A run that ended has one
   answer to what became of it, and a caller handling four cases has handled all
   of them.

   Each is a different thing that happened, which is what stops the set being
   arbitrary: the workflow produced its result; a node the caller ran reported a
   failure; the run was stopped for doing too much; the run could do nothing
   more. The last two are the pair ``STKH_STEP_BUDGET`` and ``STKH_STUCK_RUN``
   already name as counterparts.

   One error type covering endings and refusals together was the alternative.
   It was rejected because a refusal happened before the run started and is the
   caller's to fix, while an ending is the run's own history, and a caller that
   cannot tell them apart without reading a message has been given one type
   holding two meanings.

   A run parked awaiting a person is deliberately none of the four. It has not
   ended, and under ``DEC_RUN_IS_DRIVEN`` it is a run whose caller has not yet
   reported an activation's outcome, which is not a state the engine is in at
   all. That is what keeps this consistent with ``STKH_HUMAN_IN_RUN`` before
   anything has been built for it.

.. dec:: A budget counts activations
   :id: DEC_BUDGET_COUNTS_ACTIVATIONS
   :dec_status: accepted
   :decided_on: 2026-09-22
   :decided_in: PR_17
   :statement: Agconflo shall count a run's budget in activations rather than in elapsed time.

   ``STKH_STEP_BUDGET`` exists because a runaway loop through an LLM spends real
   money while it happens, and what it spends is proportional to how many times
   a node ran rather than to how long the run took.

   Elapsed time was the alternative and loses twice. It is not reproducible, so
   no test can assert on it, and it is wrong about the thing being guarded:
   a run sitting for an hour awaiting a person has cost nothing and a hundred
   activations in a second have cost a hundred calls.

   Counting activations also puts the count somewhere the engine already is.
   Under ``DEC_RUN_IS_DRIVEN`` every activation passes through the engine's own
   hands, so nothing has to be instrumented or reported back for the budget to
   be exact.

.. dec:: A run completes on its designated output
   :id: DEC_COMPLETION_IS_DESIGNATED_OUTPUT
   :dec_status: accepted
   :decided_on: 2026-09-22
   :decided_in: PR_17
   :supported_by: EVD_RUN_COMPLETES_WITH_IDLE
   :statement: Agconflo shall complete a run once the instance its definition designates has produced an output, whatever other instances have not run.

   ``DEC_WORKFLOW_SIGNATURE`` designates exactly one output as the workflow's
   own result, so that is what a run is for and what finishing means.

   Measured, a run completed while holding an instance bound to its own output,
   which can never become ready and never ran (``EVD_RUN_COMPLETES_WITH_IDLE``).
   That reads like a defect and is not one.
   ``DEC_ROUTING_SEPARATE_FROM_CONTROL`` keeps a context's path apart from which
   nodes run, so an instance that no route to the designated output passes
   through has no claim on the run, and waiting for it would report a stuck run
   on a workflow that had produced its result.

   Requiring every instance to run was therefore the alternative, and it
   contradicts a decision already taken rather than merely costing something.

   The consequence is the one worth carrying forward: quiescence is a statement
   about the designated output and not about the graph. A run is stuck when that
   output can no longer be produced, however many instances are idle, and an
   idle instance on its own is not a defect to report.

   The instance measured is one now: bound to its own output with no first
   context declared, it is a cycle nothing starts, which no run could ever
   activate, and its workflow is refused before any node runs
   (``DEC_CYCLE_STARTED_BY_A_FIRST``). What this decision says stands for an
   instance a run did not activate, on a branch no router took.

.. dec:: An instance activates at most once in a run
   :id: DEC_ACTIVATION_ONCE_PER_RUN
   :dec_status: superseded
   :decided_on: 2026-09-22
   :decided_in: PR_17
   :statement: Agconflo shall activate each node instance at most once in a run.

   A boundary rather than an ambition, in the shape of ``DEC_NO_CONTENT_ADDRESSING``:
   it says what is not there yet so that nothing assumes otherwise.

   Loops are legal (``DEC_BACK_EDGES_ALLOWED``) and cannot presently be run. A
   loop needs a back edge, a back edge is an explicit control edge, and a
   definition carries no explicit control edges - ``DEC_IMPLIED_CONTROL_EDGES``
   reserves them for exactly the four cases none of which is representable yet.
   A cycle written in bindings alone is legal to write, and every instance in it
   waits for the one before it, so the run is quiescent. That is the right
   report rather than a gap: the decision allowing cycles says in as many words
   that a run which cannot proceed is reported rather than waited on.

   What this defers is activation and epoch tagging, and deferring it is the
   whole reason to write this down. With each instance activating once, no join
   can pair one pass's context with another's, which is the well-formed wrong
   answer tagging exists to prevent. The moment an instance can activate twice,
   tagging is required before anything else is built on top, and its mechanism
   stays open rather than guessed at - the same treatment
   ``DEC_METADATA_TRANSFORMED`` gives its default join, and for the same reason.

   Two further absences follow from having no second pass and are recorded here
   so they are not mistaken for oversights. A node type declares the global
   context types it reads (``DEC_DECLARED_PARAMETERS``) and nothing supplies
   them, so a run reads none. And a router decides which of its outgoing edges
   fire, which is a choice about control edges that do not exist, so no instance
   is skipped by a decision.

.. dec:: A refused output leaves its activation outstanding
   :id: DEC_REFUSED_OUTPUT_OUTSTANDING
   :dec_status: accepted
   :decided_on: 2026-09-23
   :decided_in: PR_19
   :supported_by: EVD_RUN_ACCEPTS_UNDECLARED_OUTPUT, EVD_RUN_ACCEPTS_HELD_IDENTIFIER
   :statement: Agconflo shall refuse an output that contradicts a declaration by keeping its activation outstanding rather than by ending the run.

   Both measured defects are an output the run should not have accepted: one of
   a type its node type does not declare (``EVD_RUN_ACCEPTS_UNDECLARED_OUTPUT``),
   and one carrying an identifier the run already held
   (``EVD_RUN_ACCEPTS_HELD_IDENTIFIER``). That the run refuses them is what the
   requirements derived from them say. This settles what the run does instead.

   Two alternatives were rejected, and neither on taste.

   Ending the run was the first, and it has no ending to end with. A node's
   failure carries the caller's own failure type (``CREQ_RUN_ENDS_ON_FAILURE``),
   which the run cannot construct, and a fifth ending would supersede
   ``DEC_RUN_ENDS_ONE_WAY`` for a case the caller can already express: it
   reports the activation failed, with a failure of its own saying why.

   Checking in the caller alone was the other. Every caller would carry the same
   two checks, and the measurements were taken with a caller that carried
   neither - which is the ordinary state of a caller written by somebody who
   did not know the checks were theirs to make.

   Keeping the activation outstanding is what stops a refusal being ignored. A
   caller that asks for the next step is handed the same activation again, so a
   run cannot move past an output it refused. The caller then does one of the
   two things it already can: it reports an output the run accepts, or it
   reports the activation failed and the run ends carrying that failure.

   The activation is counted against the budget once, when it was offered, and
   not again on the answer that follows a refusal. The node was not offered a
   second time, so nothing a budget exists to count has happened twice.

.. dec:: An identifier names one context in a run
   :id: DEC_IDENTIFIER_NAMES_ONE_CONTEXT
   :dec_status: accepted
   :decided_on: 2026-09-23
   :decided_in: PR_22
   :supported_by: EVD_RUN_ARGUMENTS_SHARE_IDENTIFIER, EVD_RUN_PART_SHARES_IDENTIFIER
   :statement: Agconflo shall refuse whatever would bring a second context under an identifier a run already holds rather than keep a run to one identifier source.

   Two contexts under one identifier were measured twice, once among a run's
   arguments (``EVD_RUN_ARGUMENTS_SHARE_IDENTIFIER``) and once as a part of an
   output (``EVD_RUN_PART_SHARES_IDENTIFIER``), and both times the run completed
   and its result's lineage lost a context. Every question about where a context
   came from is asked by identifier, so a run holding two contexts under one
   identifier answers them wrongly without saying so.

   The cause is two identifier sources, and ``IdSource`` already says that
   preventing them belongs to whatever owns a run. Three ways of doing that were
   weighed, and two lost on an argument.

   The run owning the source was the first. It would keep the contexts a caller
   makes during a run to one source, and not the ones it brings: arguments are
   made before a run exists, and may come from another run, a document or a
   cache. Anything a run is started with can carry any identifier.

   Identifiers unique across sources was the second - a counter shared by every
   source in a process, or identifiers too large to repeat. Within one process
   that would make the collision impossible, and across processes it would not,
   which is where a resumed run's identifiers will come from. How identifiers
   survive a process is ``STKH_RESUMABLE_RUN``'s to decide, and this is
   deliberately a check that holds whatever they become.

   So the run refuses the collision where it enters: at the start, among the
   arguments and everything they were composed from, and at each output, among
   everything the output was composed from that the run does not already hold.
   "Holds" means the very value, not an equal one: a context passed on by
   reference is the one the run holds, and passing an input on by composing it
   is the sanctioned shape (``DEC_COMPOSITION_BY_REFERENCE``). A different
   context under a held identifier is what is refused, and telling the two
   apart needs the value's identity, because by identifier they are the same.

.. dec:: Every edge numbers the contexts walked along it, and a node takes the lowest of each
   :id: DEC_EDGE_GENERATIONS
   :dec_status: superseded
   :decided_on: 2026-09-26
   :decided_in: PR_58
   :supersedes: DEC_ACTIVATION_ONCE_PER_RUN, DEC_BINDING_IS_AWAITED
   :statement: Agconflo shall number the contexts walked along each edge into an instance from 0 and activate the instance once every edge into it holds its next unprocessed generation, taking the lowest unprocessed generation from each.

   An edge may be walked more than once: a router can send contexts back along
   an edge to a node that has run (``DEC_REPETITION_BY_EDGES``). Each walk adds
   the next generation on that edge - 0, then 1 - and each edge into a node is a
   queue of its own. A node that has not run waits for generation 0 on every
   edge into it, however many later generations one edge already holds, and
   every later activation takes the next generation of each. So pass ``n`` of a
   node is given the ``n``-th context of each of its edges, and nothing else.

   This is the tagging ``DEC_ACTIVATION_ONCE_PER_RUN`` deferred until an
   instance could activate twice: without it a join pairs one pass's context
   with another's, "a well-formed wrong answer". Generations are what make the
   pairing exact, and ``DEC_IDENTITY_PER_ACTIVATION`` still gives each context
   its own identifier; the generation is where on its edge it was walked, not
   what it is.

   Every edge is waited for, as ``DEC_BINDING_IS_AWAITED`` had it for every
   bound parameter, and for the reason that decision measured
   (``EVD_RUN_OPTIONAL_BY_ORDER``): what a node is given must not depend on the
   order anything is written in. There are no optional parameters any more to
   distinguish (``DEC_EVERY_INPUT_REQUIRED``).

   A pass is given no history. What earlier passes produced reaches a later one
   only by being wired to it, like any other context.

.. dec:: A node type declares an output standing, which serves every later generation
   :id: DEC_STANDING_OUTPUTS
   :dec_status: superseded
   :decided_on: 2026-09-26
   :decided_in: PR_58
   :statement: Agconflo shall let a node type declare its output standing in its definition, so that each edge carrying it holds that context for every later generation until the node produces another.

   Some contexts do not change from one pass to the next: the brief of a task,
   a set of rules, an example. Walking them along an edge again for every pass
   would mean running their node again to produce the same thing. A standing
   output is walked once and then serves every generation from there on, until
   its node runs again and produces a new one, which serves from its own
   generation onward.

   It is fixed where the node type is defined, before any run, and never
   decided while one runs: whether a context stands is part of what the node
   is, as its parameters are, so a workflow's definition says everything about
   how its contexts are paired (``DEC_EDGE_GENERATIONS``).

   A standing context also keeps its identity pass after pass, which is what
   the prefix store needs to find it again at the head of the next call
   (``DEC_PREFIX_STORE``).

.. dec:: A node runs again only when one of its edges holds something new
   :id: DEC_RUN_AGAIN_ON_SOMETHING_NEW
   :dec_status: superseded
   :decided_on: 2026-09-26
   :decided_in: PR_64
   :statement: Agconflo shall activate an instance that has run again only when at least one edge into it holds a context the instance has not taken, and an instance with no edge into it once.

   ``DEC_EDGE_GENERATIONS`` activates an instance once every edge into it
   holds its next unprocessed context, and a standing output is one no edge
   ever runs out of (``DEC_STANDING_OUTPUTS``). An instance whose every input
   stands, or that has no input at all, would then run for ever on the same
   contexts, each run spending the budget to say again what it said. Requiring
   one input to be new ends that, and needs no declaration: an instance whose
   inputs have not moved on has nothing new to answer.

.. dec:: An instance that cannot run again leaves its output standing
   :id: DEC_ONCE_RUN_OUTPUTS_STAND
   :dec_status: superseded
   :decided_on: 2026-09-26
   :decided_in: PR_64
   :statement: Agconflo shall hold the output of an instance with no edge into it that does not stand for every later activation reading it, as if its node type declared it standing.

   Such an instance runs once (``DEC_RUN_AGAIN_ON_SOMETHING_NEW``): one given
   every input by the run's arguments, or a node reading nothing. Whatever reads its
   output inside a repetition needs it on every pass, and it will never
   produce another, so an edge from it that ran out after one pass would stop
   the repetition it feeds on its second round. Declaring every such node type
   standing was the alternative, and is a declaration every workflow would
   need and none would mean otherwise.

.. dec:: An instance runs on the passes its wiring gives it, and is given each input from the pass it is on
   :id: DEC_PASS_CLOCKS
   :dec_status: accepted
   :decided_on: 2026-10-04
   :decided_in: PR_72
   :supersedes: DEC_EDGE_GENERATIONS, DEC_RUN_AGAIN_ON_SOMETHING_NEW, DEC_ONCE_RUN_OUTPUTS_STAND
   :supported_by: EVD_PASSES_MISPAIRED_ACROSS_A_BRANCH, EVD_STANDING_BY_INSTANCE_ORDER, EVD_RECORD_GOALS_NEEDS_BRANCHES
   :statement: Agconflo shall put each node instance on the passes its wiring gives it and give each of its activations, for every input, the context made on the pass that activation belongs to.

   ``DEC_EDGE_GENERATIONS`` numbered each edge on its own and paired the
   ``n``-th context of each, which pairs one pass's contexts only while every
   edge into a node moves once a pass. An edge a router walks on some passes
   does not, and a node joining it with one walked on every pass was given two
   passes' contexts (``EVD_PASSES_MISPAIRED_ACROSS_A_BRANCH``). A counter per
   edge cannot know which pass a context belongs to; the wiring can, before
   anything runs. This is the clock calculus of synchronous dataflow languages
   such as Lustre, whose problem this is: streams that tick at different rates,
   joined pass by pass.

   Each instance's passes - its clock - follow from what feeds it:

   - **The run's one pass**, for an instance fed by nothing but the run's
     contexts and instances on that pass. It runs once.
   - **A branch's passes**: an instance a router's edges enter runs on the
     passes on which the router takes a branch naming it, a part of the
     router's own (``DEC_ROUTER_BRANCHES_DECLARED``).
   - **Pass 0 declared, then the passes inside**: a binding declaring its
     first context has that context on pass 0 and what it carries on every
     pass after (``DEC_FIRST_CONTEXT_DECLARED``). This is how a loop starts.
   - **A cycle's own passes**, for instances on a cycle no router is on that a
     declared first context starts; they run until the budget stops them.
   - **None**, for a cycle no first context starts, and whatever reads from
     it. Nothing on it could run, and such a workflow is refused
     (``DEC_CYCLE_STARTED_BY_A_FIRST``).

   An instance runs on the passes all its inputs share: those of the input
   that comes most often, when every other input comes on passes enclosing
   them - the run's one pass encloses every other, and a router's passes
   enclose its branches' - and, for inputs from different branches of one
   router, the passes on which it takes a branch naming them all. An input on
   the instance's own passes is taken pass by pass; one on passes enclosing
   them is read from the enclosing pass the activation belongs to. So a node
   on a branch reading what was made on every pass of the loop is given what
   was made on the pass the branch was taken, and a brief made once reaches
   every pass. An instance whose inputs share no pass has none to be given
   them on, and its workflow is refused before anything runs
   (``DEC_NEVER_TOGETHER_IS_WIRING``). It runs once per pass, so it runs again
   exactly when its next pass's inputs are there, which is what
   ``DEC_RUN_AGAIN_ON_SOMETHING_NEW`` and ``DEC_ONCE_RUN_OUTPUTS_STAND`` each
   had to say apart.

   Every context an activation is given is a function of the outputs and the
   routes the run accepted, never of the order instances are written in or
   offered in (``EVD_STANDING_BY_INSTANCE_ORDER``), so a record replays to the
   same passes and holds nothing more than it did.

   Rejected:

   - **A counter per edge with a check beside it.** A position in a queue is
     a pass only where the clocks agree, so the check would be this decision
     and the queues a second copy of the state.
   - **Tagging contexts while the run goes.** Without a loop construct, which
     ``DEC_CYCLE_STARTED_BY_A_FIRST`` rules out, a context's lineage does not say
     which edge took it back round: the drafter's next draft and the router's
     verdict are both made from one draft, and only one starts a new pass. A
     context left unmatched would also be dropped without a word.
   - **Walking a context marking a branch not taken.** On a cycle the mark
     goes round for ever unless the edges back are known, which is the loop
     construct again.
   - **Detecting a mispairing as it happens.** It needs the same notion of a
     pass, and fails the run half way through instead of before it starts.

.. dec:: A run is refused unless every node's inputs share a pass
   :id: DEC_PAIRING_CHECKED_AT_START
   :dec_status: superseded
   :decided_on: 2026-10-04
   :decided_in: PR_72
   :supported_by: EVD_PASSES_MISPAIRED_ACROSS_A_BRANCH
   :statement: Agconflo shall refuse to start a run in which a node instance's inputs share no pass, naming the instance and the passes each of its inputs comes on.

   ``STKH_WIRING_CHECKED`` rejects an invalid workflow before any node runs,
   and a node that cannot be given one pass's contexts is that: its answer is
   wrong however it is computed. The check is made where the run starts rather
   than by the wiring validator, because a loop's passes depend on which
   parameters the run gives a first context to, and those are the run's
   arguments (``DEC_ARGUMENT_FIRST_ON_ITS_EDGE``). Were a first context to
   become part of the workflow document, the same check would move to the
   validator unchanged.

   A node joining two branches of one router runs on the passes on which the
   router takes a branch naming both, and is refused where no branch does:
   the two then never share a pass, and there is no construct merging them.
   That is a goal of its own if one is wanted. Two loops whose passes neither
   encloses the other's - a loop inside another, re-started on each outer
   pass - share none either, and are refused alike until a loop's first
   context can come from the wiring rather than from the run.

.. dec:: A node type declaring its output standing is refused
   :id: DEC_STANDING_REFUSED
   :dec_status: accepted
   :decided_on: 2026-10-04
   :decided_in: PR_72
   :supersedes: DEC_STANDING_OUTPUTS
   :supported_by: EVD_STANDING_BY_INSTANCE_ORDER
   :statement: Agconflo shall refuse a node type document that declares an output standing, at the key declaring it.

   ``DEC_STANDING_OUTPUTS`` let a node type's output serve every later pass.
   Under ``DEC_PASS_CLOCKS`` the two uses it had are met without it: a context
   made once, a brief or a set of rules, is read from the run's one pass by
   every pass enclosed in it, and a context made again on each pass is taken
   pass by pass. The one use left, a standing output made again, served
   whichever context was latest when its reader ran, which turned on the order
   instances are written in (``EVD_STANDING_BY_INSTANCE_ORDER``).

   Refusing the key at its place says which line to delete, as
   ``DEC_OPTIONAL_PARAMETERS_REFUSED`` does for ``optional``; reading past it
   would leave a document saying something its run does not do.

   An input from passes a node's own enclose - a brief a person edits on some
   passes, read on every one - is refused by ``DEC_NEVER_TOGETHER_IS_WIRING``.
   Holding the latest context made on an earlier pass, Lustre's ``current``,
   declared on the binding that reads it, is how that would be met. No
   workflow needs it yet, so it is not built.

.. dec:: A binding's first context is a text its workflow declares
   :id: DEC_FIRST_CONTEXT_DECLARED
   :dec_status: accepted
   :decided_on: 2026-10-04
   :decided_in: PR_76
   :supersedes: DEC_ARGUMENT_FIRST_ON_ITS_EDGE
   :supported_by: EVD_LOOP_FIRST_CONTEXT_UNCHECKED, EVD_FIRST_CONTEXTS_ARE_CONSTANT
   :statement: Agconflo shall give a binding its first context from a text the workflow document declares on that binding rather than from a run's arguments.

   What ``DEC_ARGUMENT_FIRST_ON_ITS_EDGE`` decided about a first context
   stands: it comes before anything walked along its binding, as the
   binding's pass 0, and it is how a loop starts (``DEC_PASS_CLOCKS``). What
   changes is where it comes from. The maintainer chose the run's context,
   which every parameter could already be given, and three things were found
   against it once it was built.

   - **It is outside the workflow's signature.** The signature is the
     parameters nothing binds (``DEC_SIGNATURE_IS_WHAT_NOTHING_BINDS``), as
     ``STKH_WORKFLOW_AS_NODE`` has it, and a first context is given to a
     parameter a binding fills. A workflow with a loop in it could not be
     invoked as a node, for its invoker would have no way to give it.
   - **No check can see it.** Which loops start, and whether a node's inputs
     share a pass, turned on the run's arguments, so ``agconflo check``
     passed a workflow that every run of it refused or left stuck
     (``EVD_LOOP_FIRST_CONTEXT_UNCHECKED``).
   - **It is the workflow's, not the caller's.** Every first context measured
     is a fixed text, the same on every run, and the first development
     workflow keeps them beside its documents for a script to hand over
     (``EVD_FIRST_CONTEXTS_ARE_CONSTANT``).

   It is written on the binding, beside where the binding's contexts come
   from, for a router's input and for an instance's output alike::

     previous = { from = "router", input = "draft", first = { text = "" } }
     state = { from = "judge", first = { text = "goal 1" } }

   The context is of the type
   the parameter is declared for and holds the text. A binding off any cycle
   may declare one too, and its instance then runs once on it before the
   passes of what the binding carries.

   The run makes each such context when it starts, from the identifier source
   its caller lends it, and holds it as it holds the arguments, so its
   identifier is checked against theirs. A run's record holds the first
   contexts apart from its arguments, and a resumed run takes them from the
   record, never making them again, and refuses one that is no longer the
   text its workflow declares. A run given an argument for a parameter a
   binding fills refuses it: that parameter is not one of the workflow's.

   Rejected:

   - **The run's argument**, as it was, for the three findings above.
   - **An argument the document marks as one of the workflow's inputs.** The
     signature would no longer be the parameters nothing binds, which is
     what ``STKH_WORKFLOW_AS_NODE`` says it is, and the invoker of a workflow
     would have to give the empty drafts its loops start from.
   - **A first context naming an instance.** Each fixed text would need a
     node and a script of its own, the cost ``DEC_ARGUMENT_FIRST_ON_ITS_EDGE``
     named, and no first context measured varies. It is how a first context
     made from other contexts would be written, ``first = "instance"`` the way
     a binding names one, which is why a text is written as a table and not
     as a bare string.
   - **A file the binding names.** Paths are the manifest's to give, and the
     longest first context measured is four lines, which a TOML string holds.

.. dec:: A node whose inputs share no pass is a defect of the wiring
   :id: DEC_PAIRING_IS_WIRING
   :dec_status: superseded
   :decided_on: 2026-10-04
   :decided_in: PR_76
   :supersedes: DEC_PAIRING_CHECKED_AT_START
   :supported_by: EVD_PASSES_MISPAIRED_ACROSS_A_BRANCH, EVD_LOOP_FIRST_CONTEXT_UNCHECKED, EVD_LOOPS_COMPOSED_BY_INVOCATION
   :statement: Agconflo shall report a node instance whose inputs share no pass as a defect of its workflow's wiring, naming the instance and the passes each of its inputs comes on.

   What ``DEC_PAIRING_CHECKED_AT_START`` decided stands, and moves where it
   said it would. It checked pairing when the run started because a loop's
   passes turned on which parameters the run gave a first context to. A
   loop's first context is now declared in the workflow document
   (``DEC_FIRST_CONTEXT_DECLARED``), so every instance's passes follow from
   the definition alone, and the check is the wiring validator's. A run of
   such a workflow is still refused before any node runs, as for any wiring
   defect, and ``agconflo check`` now names it, which it could not while the
   passes waited for the run (``EVD_LOOP_FIRST_CONTEXT_UNCHECKED``).

   A node joining two branches of one router runs on the passes on which the
   router takes a branch naming both, and is a defect where no branch does:
   there is no construct merging them. A loop inside another, started again
   on each outer pass, shares no pass with the outer loop either, and is a
   defect alike: a constant declared as its first context has no outer pass
   to start again on. Starting a loop again on every pass of another is
   Scade's ``restart``, a construct of its own that no workflow needs inside
   one graph. Invoking the inner loop as a workflow of its own, once per outer
   pass, starts it from its declared first context each time
   (``STKH_WORKFLOW_AS_NODE``).

   A loop working on what an earlier loop made, and two loops whose results
   are joined, read passes no one of which encloses the other alike, and are
   met the same way, each loop a workflow of its own. Each shape runs so, and
   the issue workflow written so, its lists' loops holding a loop for each
   item, passes a check (``EVD_LOOPS_COMPOSED_BY_INVOCATION``).

.. dec:: A node whose inputs share no pass is a defect of the wiring, alternatives apart
   :id: DEC_UNPAIRED_IS_WIRING
   :dec_status: superseded
   :decided_on: 2026-12-17
   :decided_in: PR_124
   :supersedes: DEC_PAIRING_IS_WIRING
   :supported_by: EVD_PASSES_MISPAIRED_ACROSS_A_BRANCH, EVD_LOOP_FIRST_CONTEXT_UNCHECKED, EVD_STEPS_SKIP_THEMSELVES, EVD_LOOPS_COMPOSED_BY_INVOCATION
   :statement: Agconflo shall report a node instance whose inputs share no pass as a defect of its workflow's wiring, naming the instance and the passes each of its inputs comes on.

   What ``DEC_PAIRING_IS_WIRING`` decided stands but for one sentence. Every
   instance's passes follow from the definition alone, so a node whose inputs
   share none is a defect the wiring validator finds, ``agconflo check``
   names, and a run refuses before any node runs.

   A node joining two branches of one router through two bindings runs on
   the passes on which the router takes a branch naming both, and is a defect
   where no branch does. "There is no construct merging them" no longer
   holds: a development workflow was shown to need one
   (``EVD_STEPS_SKIP_THEMSELVES``), so a node to be given whichever of them
   ran names both as the sources of one binding, which carries contexts on
   the passes of either (``DEC_ALTERNATIVES_IN_ONE_BINDING``).

   A loop inside another, started again on each outer pass, shares no pass
   with the outer loop either, and is a defect alike: a constant declared as
   its first context has no outer pass to start again on. Starting a loop
   again on every pass of another is Scade's ``restart``, a construct of its
   own that no workflow needs inside one graph. Invoking the inner loop as a
   workflow of its own, once per outer pass, starts it from its declared
   first context each time (``STKH_WORKFLOW_AS_NODE``).

   A loop working on what an earlier loop made, and two loops whose results
   are joined, read passes no one of which encloses the other alike, and are
   met the same way, each loop a workflow of its own. Each shape runs so, and
   the issue workflow written so, its lists' loops holding a loop for each
   item, passes a check (``EVD_LOOPS_COMPOSED_BY_INVOCATION``).

.. dec:: An order between two instances waits as a binding of the earlier one's output would and hands on nothing
   :id: DEC_ORDER_WAITS_AS_A_BINDING
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_158
   :supported_by: EVD_AFTER_PASSED_OVER
   :statement: Agconflo shall run an instance on a pass only once each instance it comes after has made the pass paired with it, as a binding of that instance's output would wait, and give it nothing of theirs.

   An order is an edge of a workflow that carries nothing, so its passes
   are worked out as a binding's are (``DEC_PASS_CLOCKS``): an instance
   ordered after a step runs on that step's passes; after a router, on
   those on which it takes a branch naming the instance; after an instance
   taking a list part by part, once its parts are gathered. The board's
   arrows that only order (``DEC_BOARD_ORDERING_ARROWS_STAY``) keep their
   order on every pass of a loop, and the checks for cycles and pairing
   reach an order as they reach a binding: a cycle an order closes that no
   first context starts is refused, and so is an instance whose orders and
   inputs share no pass (``DEC_NEVER_TOGETHER_IS_WIRING``). What the requirements
   say of a router's edges holds of an order; what they say of bindings and
   inputs does not reach it, and an order has requirements of its own.

   The alternatives lose:

   - **A binding whose context the later step ignores.** It is refused
     unless the step's type declares a parameter for it
     (``EVD_AFTER_PASSED_OVER``), and then it is an order hidden in data
     the step's script must leave unread.
   - **After any pass of the earlier step.** On a loop's second pass the
     later step would run on the earlier one's first, the mispairing
     ``EVD_PASSES_MISPAIRED_ACROSS_A_BRANCH`` measured for contexts.
   - **After the earlier step's latest pass.** Which pass is the latest when
     the later step is offered would turn on the order the scheduler finds
     instances in, which ``DEC_PASS_CLOCKS`` keeps out of what a step gets.
   - **A node type that passes the order on.** An element the board does
     not draw between every two steps it orders
     (``DEC_BOARD_RECORDED_AS_IT_STANDS``).

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A run's record keeps an order by the order of its events alone
   :id: DEC_ORDER_KEPT_BY_THE_EVENTS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_158
   :statement: Agconflo shall keep no more of an order in a run's record than the order its events were accepted in, a resume refusing a record whose events break an order.

   A record writes its events in the order the run accepted them, so the
   earlier step's output stands before the later step's. A resume hands
   each recorded event to the run in turn (``CREQ_RECORD_REFUSES_DIVERGENCE``),
   and the run offers the later step only once its order is kept, so a
   record whose events break the order is refused as one the workflow would
   not have produced. The record stays at version 13.

   The alternatives lose:

   - **Each event naming the passes it came after.** It restates what the
     events' order shows, and moves the record to version 14, which every
     reader of a record and its tests would follow.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A route out of a loop is taken at most once, and what an ended loop made last serves every later pass
   :id: DEC_LOOP_EXIT_COMES_ONCE
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_167
   :supported_by: EVD_LOOPS_IN_A_ROW_REFUSED, EVD_LOOPS_IN_A_ROW_RUN
   :statement: Agconflo shall take a route that goes back round no loop as taken at most once in a run, and give what an ended loop made on its last pass to every pass of whatever reads it from off that loop.

   A router of a loop runs again only where the route taken leads back
   round. A route that does not is the loop's last, and a loop started by a
   first context is entered once in a run, so what follows such a route
   comes once or never: like a brief made once, but for the chance that it
   never comes. So it is read as a brief is, on every pass of a loop entered
   after it, whose first pass waits for it. This holds along a chain, loop,
   exit, loop, exit, whether an exit is read by the next loop or three
   loops further on; for a loop in rounds entered on a branch, whose result
   then stands on that branch; and for what the ended loop made besides,
   read as made on its last pass, the pass an exit belongs to
   (``DEC_PASS_CLOCKS``).

   Two contexts each made at most once may wait for each other, whatever
   forks they are under: on a run taking both ways the step runs once, on
   any other never, as a step on one branch does.

   Refused, as before: an exit read beside passes the ended loop itself
   drives, such as a history its router's input is read back into. The
   history has one pass more than the loop, so no pass of it is the exit's,
   and running once for each of them would be a surprise and no pairing.

   The alternatives lose:

   - **Each loop a workflow of its own, as until now.** Arrows run between
     the steps of loops that follow one another
     (``EVD_LOOPS_IN_A_ROW_REFUSED``), and an invoked workflow hands back
     one context.
   - **A key saying that a loop comes after another.** The routes already
     say it, and a key could disagree with them.
   - **The latest context of the earlier loop, ended or not.** What a pass
     is given would turn on the order instances are offered in, which
     ``DEC_PASS_CLOCKS`` rules out.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A node whose inputs go round in two loops or are never made together is a defect of the wiring
   :id: DEC_NEVER_TOGETHER_IS_WIRING
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_167
   :supersedes: DEC_UNPAIRED_IS_WIRING
   :supported_by: EVD_LOOPS_IN_A_ROW_REFUSED, EVD_PASSES_MISPAIRED_ACROSS_A_BRANCH, EVD_LOOP_FIRST_CONTEXT_UNCHECKED
   :statement: Agconflo shall report a node instance whose inputs go round in two loops, or are made on routes no pass takes together, as a defect of its workflow's wiring, naming the instance and the passes each of its inputs comes on.

   What ``DEC_UNPAIRED_IS_WIRING`` decided stands but for its last
   paragraph. Every instance's passes follow from the definition alone, so a
   node whose inputs share none is a defect the wiring validator finds,
   ``agconflo check`` names, and a run refuses before any node runs. A node
   to be given whichever of two branches ran names both as the sources of
   one binding (``DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON``).

   A loop inside another, started again on each outer pass, still shares no
   pass with it: the constant declared as its first context has no outer
   pass to start again on, and starting a loop again is a construct of its
   own no workflow needs in one graph. Invoked as a workflow of its own, it
   starts anew each time (``STKH_WORKFLOW_AS_NODE``,
   ``EVD_LOOPS_COMPOSED_BY_INVOCATION``).

   A loop working on what an earlier loop made, and two loops whose results
   are joined, no longer need that: each loop is entered once, and what
   leaves it is made once (``DEC_LOOP_EXIT_COMES_ONCE``). Two forks of one
   loop's pass whose routes one pass can take together share that pass as
   well, and a node reading both runs on it; until now only branches of one
   router did. A node reading two that no pass takes together is refused
   wherever they part, a loop or more further up among them.

   The alternatives lose:

   - **Two forks of one pass refused still.** The same node is taken where
     the forks stand outside a loop, and nothing about the loop makes it
     wrong.
   - **Any two loops taken, the node run once both have ended.** A loop
     inside a loop would then read its outer loop's last pass alone, a
     context of another pass given without a word.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: An instance's passes are those of one loop on which its routers took certain routes
   :id: DEC_PASSES_ARE_A_LOOPS_ROUTES
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_167
   :supported_by: EVD_LOOPS_IN_A_ROW_REFUSED, EVD_PASSES_COMPARED_ON_RANDOM_WORKFLOWS
   :statement: Agconflo shall tell an instance's passes as those of one loop, or the run's one, on which the routers above it took certain routes, and pair two contexts by the number of the pass of that loop each was made on.

   ``DEC_PASS_CLOCKS`` stands; this is how its passes are held. A pass was
   told by the branches of one router, that router's pass by those of the
   router above, and a pass of one turned into a pass of the other by
   counting routes on the way. That names no pass on which one of several
   forks' exits was taken, or on which a loop goes round by several ways. Now
   each pass an instance runs is kept with its number in its loop: two
   contexts of one loop are of one pass where the numbers agree, and one of
   an ended loop is that of its last number.

   Which loop a first context starts follows from what goes back round: two
   bindings declaring their first contexts start the same passes where what
   they carry afterwards is made on the same routes. They are taken as one
   loop at first and told apart while they are not, so the least number of
   loops is found.

   The alternatives lose:

   - **A case more for each new shape in the old form.** A set of exits, a
     set of ways back and a join of exits would each be turned into passes
     by a rule of its own, and a wrong turn is a context of another pass
     given without a word.
   - **Following contexts' lineage while the run goes.** Rejected by
     ``DEC_PASS_CLOCKS``, for reasons that stand.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: Sets of routes are held as decision diagrams
   :id: DEC_ROUTES_AS_DECISION_DIAGRAMS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_167
   :supported_by: EVD_ROUTES_DOUBLE_BESIDE_A_PICK
   :statement: Agconflo shall hold the routes something is made on as a decision diagram over the workflow's routers, each set of routes held once.

   Three questions are asked of the routes: whether two sets have one in
   common, which tells alternatives apart and what can never come together;
   whether they are the same; and, while a run goes, whether the routes taken
   so far settle one. A decision diagram asks one router after another; with
   the routers asked in one order and equal sets held once, each question is a
   walk of it. A test holds sixty choices, one after another and beside each
   other, to fewer than 1,000 nodes.

   It is no bound for every workflow, and costs time, never a wrong pairing.
   With the later routers asked first, whatever a binding picks from, a
   binding picking one of n steps, each reading a fork of its own before the
   pick and one after it, needed sets doubling with n
   (``EVD_ROUTES_DOUBLE_BESIDE_A_PICK``); ``DEC_PARTING_ROUTERS_ASKED_FIRST``
   ended that.

   The alternatives lose:

   - **A list of ways, each the branches it needs.** A step after ten
     choices that meet again has 1,024 of them.
   - **The routers and branches every way has in common.** It forgets which
     way needs which branch, and would refuse a report on the bad exits of
     two loops beside the good one of the third.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A set of routes asks a router that parts a binding's sources before those fewer of them need
   :id: DEC_PARTING_ROUTERS_ASKED_FIRST
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_187
   :supported_by: EVD_ORDERS_OF_ROUTERS_COMPARED, EVD_ROUTES_DOUBLE_BESIDE_A_PICK
   :statement: Agconflo shall have a set of routes ask its routers from the last to the first, but each router that parts sources of one binding before every router that fewer of those sources need.

   Sets of routes are decision diagrams (``DEC_ROUTES_AS_DECISION_DIAGRAMS``).
   The order they ask the routers in decides how many nodes one takes, and
   never what it holds. Asked from the last to the first, what is made on a
   branch takes the set of its router and one node more. Only joining a
   binding's sources can take more than they took: with the router that parts
   them asked first, each source's set stands below a branch of its own and
   the join takes one node more; asked after forks only one source reads, it
   leaves a node for every combination of those.

   A source needs a router where every way to it goes along a branch of it, as
   the wiring says before any set is made; a router parts two sources that
   need it on different branches. Where two bindings want two routers the
   other way round, the later router goes first. The numbers by which a
   refusal names the first router at fault are kept apart from the order, so
   that it changes no word.

   It is no bound for every workflow. Several such picks read together by one
   step still multiply, as they did. And a step can read one binding for each
   clause of any formula over its routers, so that a workflow is sound only
   where the formula can be met: no order is short for all of those.

   The alternatives lose:

   - **From the first router to the last.** The shape doubles there too, and
     takes more than three times as long at 16.
   - **Those parting the most sources first, whatever they stand beside.** A
     row of six picks, 3 s until now, took over 40.
   - **Binding by binding from the last, the routers of each in this order.**
     As fast on every shape drawn, but it asks early what the last bindings
     need, and random workflows take 1.7 times the sets.
   - **An order moved while the sets are made**, each router put where the
     fewest are, as decision diagram libraries do. It needs no rule about
     bindings and cured each shape, 24 times slower at 40 sources; it has to
     know which sets are still held, and begins at a size somebody has to
     choose.
   - **A refusal naming the binding.** The workflow is sound, and how many
     sources are too many is a count nobody chose.

   Accepted on 2026-12-23 with ``PR_187``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

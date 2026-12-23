=========================================
Test cases of a workflow repeating itself
=========================================

How each requirement in ``components/repetition`` is to be checked, with
feature-level cases where the claim is about a whole run. Results are never
written here: they are imported from the test runner.

A case's id is the path of the Rust test that implements it, uppercased: the
scheduler's in the module ``scheduler`` and the run's in ``run``, both in
``agconflo-core``, and the whole run's in ``scripted`` in ``agconflo-lua``.
Every failure mode listed in ``components/repetition`` is named by the case
that catches it.

Most cases drive one workflow: a review loop whose router sends the draft
back, back and to a node beside it, or on to a finishing node and that same
node, with a node reading every draft, a node joining that one with the one
beside, a node joining the draft with a node summarising it, and a node
joining the finishing node with the one beside on the pass the loop ends. A driver labels each context with the pass of the
draft it was made from, so that a case can say which pass every input came
from.

.. test_case:: An instance is offered once a pass, on its inputs of that pass
   :id: TEST_SCHEDULER_OFFERED_ONCE_PER_PASS
   :verifies: CREQ_SCHEDULER_OFFERS_AGAIN
   :test_kind: positive
   :coverage: full

   An instance reading nothing, offered once and never again; an instance
   reading its own output, declaring its first context, offered on that and
   then on each output it made; and an instance reading both, offered on each
   of the second's passes with the first's one context, and not offered
   between them however often it is asked.

   Catches: an instance offered once and never again; one offered again on
   inputs of a pass it has run; one offered before every input holds its
   next pass.

.. test_case:: A branch's node reads the pass the branch was taken on, and resumes so
   :id: TEST_RUN_BRANCH_READS_ITS_OWN_PASS
   :verifies: CREQ_SCHEDULER_READS_ENCLOSING_PASS, CREQ_SCHEDULER_GIVES_ONE_PASS, FEAT_ENCLOSING_PASS_SERVES
   :test_kind: positive
   :coverage: full

   The review loop, its router sending the draft back, then back and to the
   branch, then nowhere: the branch's node runs once, on the second pass, and
   the join beside it is given the second pass's draft from both its inputs,
   where the per-edge queues gave it the first pass's beside the second's
   (``EVD_PASSES_MISPAIRED_ACROSS_A_BRANCH``). The run's record taken between
   the branch's node and the join, resumed and driven on, does exactly what
   the run did.

   Catches: the earliest context not yet taken given; a branch's node given
   the enclosing pass's first or latest context; a context made once taken
   once.

.. test_case:: What each pass is given ignores the order instances are written in
   :id: TEST_RUN_PASSES_IGNORE_INSTANCE_ORDER
   :verifies: CREQ_SCHEDULER_GIVES_ONE_PASS, FEAT_REPEAT_ON_NEW_CONTEXTS
   :test_kind: property
   :coverage: full

   For any sequence of up to five router choices, each joining node of the
   review loop runs exactly as often as the passes its inputs share - one
   join once for each pass sending the draft beside, the last join once if
   the loop ended going on - and is given both its inputs from one pass on
   every activation; and the same workflow with its instances reversed and
   rotated gives every instance the same inputs pass for pass. The last join
   reads, on a branch's passes, a node on the passes of a larger set of the
   router's branches.

   Catches: the latest context given; a context given twice; and, as a whole,
   ``CREQ_RUN_WALKS_EVERY_EDGE`` and ``CREQ_RUN_WALKS_ROUTED``, which every
   choice exercises.

.. test_case:: Instances whose inputs share no pass are found, and no other
   :id: TEST_SCHEDULER_UNPAIRED_INPUTS_REPORTED
   :verifies: CREQ_SCHEDULER_REPORTS_UNPAIRED
   :test_kind: error_path
   :coverage: full

   A loop with three branches and nodes reading across them: none reported,
   a branch's node reading the loop's draft and a brief made once, a join of
   two branches on the branch naming both, and a cycle no router is on
   declaring its first context each put on the passes expected; the same loop
   declaring none, none reported and its loop on no pass; and a cycle of two
   instances no router is on, declaring its first context, read by a third on
   its passes. A join of two branches no route takes together, a loop's own
   node reading a branch of it back beside every pass, and a join of two
   separate cycles no router is on: each reported, naming the instance and
   the passes each of its inputs comes on, the first with the router parting
   them.

   Catches: two branches no route takes together passed; a loop's node
   reading a branch of the loop passed; a join of two branches a route takes
   together reported; a cycle nothing starts reported as unpaired.

.. test_case:: A run whose node cannot be given one pass's contexts is refused
   :id: TEST_RUN_UNPAIRED_RUN_REFUSED
   :verifies: CREQ_RUN_REFUSES_UNPAIRED, FEAT_PASSES_PAIRED_BEFORE_RUN
   :test_kind: error_path
   :coverage: full

   The review loop with its join reading two branches no route takes
   together: the run is refused before it starts, as for a wiring defect,
   naming the join and the passes of both its inputs, in its message as
   well. The loop with its join reading two branches a route takes together
   starts - the control.

   Catches: the run started; the first such instance named and the rest left;
   the instances counted in the message and not named.

.. test_case:: A cycle no first context starts is a defect, reported once
   :id: TEST_WIRING_CYCLE_UNSTARTED_REPORTED
   :verifies: CREQ_VALIDATOR_CYCLE_STARTED
   :test_kind: error_path
   :coverage: full

   A review loop whose drafter reads the router's input back on two edges:
   with both edges back declaring a first context it is sound, and with
   neither, or with only one of the two, the drafter and the router are
   reported once as a cycle. A cycle of two instances no router is on and an
   instance reading its own output are each reported once, in the
   definition's order, and an instance reading from one of them not at all;
   each names its first instance and no parameter, and says what it is in
   its message. The same definition with a broken binding reports that
   binding and nothing about its cycles.

   Catches: the cycle passed; a cycle passed because one binding on it
   declares a first context; each instance on it reported; a cycle a first
   context starts reported.

.. test_case:: An instance whose inputs share no pass is a defect
   :id: TEST_WIRING_UNPAIRED_REPORTED
   :verifies: CREQ_VALIDATOR_REPORTS_UNPAIRED
   :test_kind: error_path
   :coverage: full

   A loop whose node joins two branches no route takes together: the
   validator reports one defect, naming the join, saying it in its message.
   The control: the same join of two branches one route takes together
   reports nothing.

   Catches: the instance found only when a run starts.

.. test_case:: A loop nested in another in one graph is a defect, one following or beside it is not
   :id: TEST_WIRING_LOOPS_COMPOSED_IN_ONE_GRAPH_REPORTED
   :verifies: CREQ_VALIDATOR_REPORTS_UNPAIRED, FEAT_PASSES_PAIRED_BEFORE_RUN
   :test_kind: error_path
   :coverage: partial

   Three graphs of two loops each, every loop declaring its first contexts. A
   loop making two attempts at each line a loop over a list picks: one defect,
   the attempt, its line on the outer loop's passes and its attempts so far on
   the inner loop's, in the words an author reads. A loop over what a first
   loop gathered, read when that loop is done, and two loops over one list,
   their results joined, carry none; nor do the controls, the loop over the
   list alone and the attempts at a line given once.

   Catches: a loop inside another run with the contexts of two passes
   paired, or waiting for ever, rather than refused before anything runs; a
   loop refused for coming after another.

.. test_case:: A run of a workflow with a cycle nothing starts is refused
   :id: TEST_RUN_CYCLE_UNSTARTED_REFUSED
   :verifies: CREQ_RUN_REFUSES_DEFECTS, FEAT_PASSES_PAIRED_BEFORE_RUN
   :test_kind: error_path
   :coverage: full

   Two instances bound to each other's output, with the designated output
   among them, beside an instance that could run: the run is refused before
   anything runs, naming the cycle, rather than ending quiescent once the
   other instance has run (``EVD_LOOP_FIRST_CONTEXT_UNCHECKED``). The control:
   one of the two bindings declaring its first context, the run completes.

   Catches, for ``CREQ_VALIDATOR_CYCLE_STARTED``: the cycle passed, part of a
   run done before it stops.

.. test_case:: An output goes to every instance reading it, pass by pass
   :id: TEST_RUN_OUTPUT_WALKS_EVERY_EDGE
   :verifies: CREQ_RUN_WALKS_EVERY_EDGE
   :test_kind: positive
   :coverage: full

   An instance read by two others, given its declared first context and
   then reading one made once, so that it runs twice before either reader
   does, and a join of the two readers coming last: each reader is then given
   its first output, and on its next
   activation the second.

   Catches: the output replacing an earlier pass's; the output held for one
   reader of several.

.. test_case:: A first context a binding declares comes before what the binding carries
   :id: TEST_RUN_FIRST_CONTEXT_DECLARED_COMES_FIRST
   :verifies: CREQ_SCHEDULER_GIVES_FIRST, CREQ_RUN_HOLDS_DECLARED_FIRST
   :test_kind: positive
   :coverage: full

   An instance whose binding declares the first context ``start``, the
   binding's source coming before it in the definition and producing before
   it runs: its first activation is given a context holding ``start`` of the
   parameter's type, which the run holds, and its second the source's output,
   and the instance reading it is given each in turn. The binding is on no
   cycle, so this is also a first context off one.

   Catches: the context placed after what was walked first; the context given
   for every pass; its type taken from elsewhere.

.. test_case:: A loop's state passed back by a router starts from the first context declared
   :id: TEST_RUN_LOOP_STATE_PASSED_BACK_BY_A_ROUTER
   :verifies: CREQ_SCHEDULER_GIVES_FIRST, FEAT_FIRST_CONTEXT_DECLARED
   :test_kind: positive
   :coverage: partial

   The first development workflow's shape, its state made by a node and not
   by the router: ``verdict`` reads a goal and the state the router ``judge``
   passes back as its input, declaring ``start`` as its first context;
   ``judge`` reads the goal and ``verdict``'s state, going round by naming
   ``verdict`` and on by naming the output's instance, which takes the goal
   from it. ``verdict``'s first pass is given ``start``, each pass after the
   very state of the pass before, and the output's instance the goal once the
   router names it; the run completes. The controls: declaring no first
   context, ``verdict`` and ``judge`` are reported as a cycle nothing starts;
   and the shape the case had before, a router reading its own output, is
   reported as taking an output a router does not make.

   Catches: the context placed after what was walked first, where what is
   walked is a router's input; the state passed back as another context than
   the one made.

.. test_case:: An argument for a parameter a binding fills is refused
   :id: TEST_RUN_ARGUMENT_FOR_BOUND_PARAMETER_REFUSED
   :verifies: CREQ_RUN_REFUSES_UNFILLED_SIGNATURE
   :test_kind: error_path
   :coverage: full

   Arguments for a parameter whose binding declares a first context, and two
   for one whose binding declares none: each is refused as matching no
   parameter of the workflow, once for each argument, and nothing runs. The
   control: given nothing, the run starts.

   Catches: an argument for a parameter a binding fills taken as a second
   source.

.. test_case:: A first context's identifier is checked against the arguments'
   :id: TEST_RUN_FIRST_SHARES_NO_IDENTIFIER
   :verifies: CREQ_RUN_HOLDS_DECLARED_FIRST, CREQ_RUN_REFUSES_SHARED_ARGUMENT_IDENTIFIER
   :test_kind: error_path
   :coverage: full

   An argument made from one source and the run lent another that has issued
   nothing, so the first context is made under the argument's identifier: the
   run is refused naming that identifier. The control: lent the source the
   argument came from, it starts.

   Catches: the context made from a source of its own.

.. test_case:: A first context needing an exhausted source is refused
   :id: TEST_RUN_FIRST_FROM_EXHAUSTED_SOURCE_REFUSED
   :verifies: CREQ_RUN_HOLDS_DECLARED_FIRST
   :test_kind: error_path
   :coverage: full

   A workflow declaring a first context, started with a source that has
   issued every identifier: refused as such, with its message. The control:
   a workflow declaring none starts with the same source.

   Catches: an exhausted source passed over.

.. test_case:: A review loop runs until its router says it is done
   :id: TEST_SCRIPTED_REVIEW_LOOP
   :verifies: FEAT_REPEAT_ON_NEW_CONTEXTS
   :test_kind: positive
   :coverage: partial

   A workflow of an instance giving the brief the run gave it, a drafter reading
   the brief and a router's input back, a reviewer, and a router sending the
   draft back to the drafter twice and then on to a finisher, through its two
   declared branches. The drafter's binding declares an empty draft for its
   first pass (``CREQ_SCHEDULER_GIVES_FIRST``). The run completes with the
   third draft, the drafter having run three times, each time with the brief
   and the draft before it, and its record holds each route. Performed by
   scripts, with no model.

   Catches, as a whole: every requirement of the feature, and
   ``FEAT_ENCLOSING_PASS_SERVES`` and ``FEAT_ROUTE_WALKS_CHOSEN_EDGES`` with
   it, where each unit case above could pass while their composition
   deadlocks.

.. test_case:: A binding's first context is read as its text
   :id: TEST_READER_FIRST_READ
   :verifies: CREQ_READER_READS_FIRST
   :test_kind: positive
   :coverage: full

   A router's input declaring an empty first context and an output declaring
   one with a line break in it, written inline; one written as tables of
   their own, its text a multi-line string; and a binding declaring none.
   Each is read as written, and the one declaring none has none. A
   ``first`` that is a string, one holding no ``text``, one whose ``text`` is
   a number, and one holding a key beside ``text`` are each refused at the
   value or key at fault. ``reader::routed_input_read`` still refuses a
   binding table with neither ``input`` nor ``first``.

   Catches: the key read past; the text changed on the way; a malformed first
   context read as none; the input left optional for every binding table.

.. test_case:: A binding's first context is written back as declared
   :id: TEST_WRITER_FIRST_WRITTEN
   :verifies: CREQ_WRITER_WRITES
   :test_kind: positive
   :coverage: full

   A document whose router's input declares an empty first context, in
   single quotes, with a comment after it: written back unchanged, it is the
   same text. With that first context dropped and one with a line break
   declared on an output, each binding is written as the definition holds
   it, and the document reads back to the definition.

   Catches: a first context lost or added on the way out; a binding
   reformatted though nothing in it changed.

.. test_case:: An instance's failure type and a failure source are read, and wrong ones refused
   :id: TEST_READER_PASS_FAILURE_READ
   :verifies: CREQ_READER_READS_PASS_FAILURE
   :test_kind: error_path
   :coverage: full

   An instance with ``failed = "lost"``, a binding ``{ failure = "w" }`` and
   one ``{ either = ["w", { failure = "w" }] }`` read as such. Refused at
   their key: ``failed = 3``, ``failure = 3``, ``failure`` beside ``from``,
   and ``failure`` beside ``input`` in ``either``.

   Catches: a failure source read as the instance's output; a key beside
   failure read past.

.. test_case:: An instance's failure type and a failure source are written back
   :id: TEST_WRITER_PASS_FAILURE_WRITTEN
   :verifies: CREQ_WRITER_WRITES
   :test_kind: positive
   :coverage: full

   A document declaring ``failed`` with a comment and an ``either`` taking
   the failure, written back unchanged, is the same text; the type changed
   and a binding taking the failure alone added, each is written and reads
   back, and so is the failure first in an ``either`` with a first context
   beside it; the type taken out, its key goes.

   Catches: the key or the source lost on the way out, or kept once gone.

.. test_case:: A failure declared where it cannot be a pass's result, or taken wrongly, is reported
   :id: TEST_WIRING_PASS_FAILURE_CHECKED
   :verifies: CREQ_VALIDATOR_PASS_FAILURE_FITS, CREQ_VALIDATOR_PASS_FAILURE_TAKEN
   :test_kind: error_path
   :coverage: full

   A sound workflow, the failure taken alone and beside the output, reports
   nothing. Reported, each once: a failure of the output's type, on a router,
   on a step taking a list part by part, on the output, taken by nothing,
   taken alone as another type, and taken from an instance declaring none;
   three messages read as sentences.

   Catches: each acceptance the requirements name.

.. test_case:: A failure in either covers both of its step's branches
   :id: TEST_WIRING_PASS_FAILURE_ALTERNATIVES_COVERED
   :verifies: CREQ_SCHEDULER_GIVES_PASS_FAILURE, CREQ_VALIDATOR_REPORTS_SHARED_SOURCES
   :test_kind: error_path
   :coverage: full

   A step on one branch of a router declaring its failure, its failure taken
   beside the other branch's output: refused, the step's branch of its
   output making no source, the failure described as made on the passes it
   failed. With its output named too, nothing is reported.

   Catches: a reader of the alternatives left without a source on the passes
   the step made its output, waiting for ever.

.. test_case:: A loop whose step declares its failure and never fails runs as before
   :id: TEST_RUN_PASS_FAILURE_DECLARED_UNFAILED_RUNS_AS_BEFORE
   :verifies: CREQ_SCHEDULER_GIVES_PASS_FAILURE
   :test_kind: positive
   :coverage: partial

   The loop of ``TEST_RUN_LOOP_STATE_PASSED_BACK_BY_A_ROUTER``, its step
   declaring a failure another step takes: each of three passes is given the
   state of the one before and its router the step's output, the run
   completes, and the step taking the failure is never offered.

   Catches: a pass counted twice; the readers of the output given no pass.

.. test_case:: A step declaring its failure on a cycle no router is on is still a branch to what reads it
   :id: TEST_CLOCK_FAILING_STEP_IN_A_PLAIN_CYCLE_IS_A_BRANCH
   :verifies: CREQ_SCHEDULER_GIVES_PASS_FAILURE
   :test_kind: error_path
   :coverage: partial

   ``x`` declares its failure, ``y`` reads its output and ``x`` reads ``y``
   back, a first context starting the cycle, and ``m`` takes ``x``'s
   failure: ``y`` runs on the passes ``x`` made its output, ``m`` on those it
   failed, and nothing is unpaired.

   Catches: the cycle's own passes given to ``y``, and with them ``x``'s
   failure on a pass it failed.

.. test_case:: A loop goes on past a pass its step fails, each reader given what it takes of that pass
   :id: TEST_RUN_PASS_FAILURE_TAKEN_AS_THE_PASS_RESULT
   :verifies: CREQ_RUN_TAKES_PASS_FAILURE, CREQ_SCHEDULER_GIVES_PASS_FAILURE
   :test_kind: positive
   :coverage: full

   A loop whose step fails on its second of three passes completes with what
   the third made, eleven activations counted. The failure is a text of the
   declared type, logged once as the step's. The router taking either is
   given the output, the failure itself and the output; a step reading the
   output alone runs on the first and third passes only; one taking the
   failure alone runs once, given it; and the step's third pass is given the
   failure the router passes on.

   Catches: the run ended by a declared failure; a reader of either given an
   earlier pass's output in place of the failure; a reader of the output
   given a pass it failed on.

.. test_case:: A pass failing beneath its call is settled, and the next pass gets none of its calls
   :id: TEST_RUN_PASS_FAILURE_SETTLES_ITS_CALL
   :verifies: CREQ_RUN_TAKES_PASS_FAILURE
   :test_kind: error_path
   :coverage: full

   The step's first pass has a call answered, then a second call whose
   activation fails: the failure is the pass's, logged with that call, and
   nothing is outstanding or waiting. The readers of the failure come next,
   the router given it, and the step's next pass, numbered on, is given no
   output for a call named as the failed pass's first.

   Catches: the call settled and the pass left outstanding; the next pass
   given the failed pass's call output under the same name.

.. test_case:: A step failing on a cycle no router is on goes on round the cycle
   :id: TEST_RUN_PASS_FAILURE_IN_A_PLAIN_CYCLE_GOES_ON
   :verifies: CREQ_RUN_TAKES_PASS_FAILURE, CREQ_SCHEDULER_GIVES_PASS_FAILURE
   :test_kind: positive
   :coverage: partial

   ``a`` reads ``b`` back from a first context, ``b`` takes either of
   ``a``'s output and failure, and ``a`` fails on its second pass: ``b`` is
   given the failure on that pass and ``a`` goes on from ``b``'s next output,
   until the budget of six ends the run.

   Catches: the failure taken on a cycle's clock as another pass's.

.. test_case:: A pass's failure is recorded and taken back on resume
   :id: TEST_RECORD_PASS_FAILURE_RECORDED_AND_RESUMED
   :verifies: CREQ_RECORD_HOLDS_PASS_FAILURES
   :test_kind: positive
   :coverage: full

   The loop of ``TEST_RUN_PASS_FAILURE_TAKEN_AS_THE_PASS_RESULT``: the
   record holds one ``failed`` event, the step's, with the failed pass's
   inputs. Resumed from each record handed over, the run completes the same,
   the failure logged once; the failed pass is performed again only from a
   record taken before its failure, and the failure resumed is the recorded
   one. A record of version 12 is refused as another version.

   Catches: the failure left out and the pass performed again; a record of
   the version before read as a divergence.

.. test_case:: A pass's failure recorded where the run would not take it is refused
   :id: TEST_RECORD_PASS_FAILURE_OTHERWISE_REFUSED
   :verifies: CREQ_RECORD_HOLDS_PASS_FAILURES
   :test_kind: error_path
   :coverage: full

   The failure retyped as the step's output, and the record resumed by the
   same loop declaring no failure, its router reading the output alone:
   each refused as diverged at the failure, the fifth report.

   Catches: a resume going on past what the workflow would now end the run
   on.

.. test_case:: A script step's error on a pass is that pass's result where its instance declares it
   :id: TEST_SCRIPTED_PASS_FAILURE_SCRIPTED
   :verifies: CREQ_HOST_TAKES_PASS_FAILURE
   :test_kind: positive
   :coverage: full

   A scripted loop whose step raises an error on its second pass completes
   with the third pass's result; one ``failed`` event is recorded, in a
   record handed over before the next output. Without ``failed`` declared,
   the same error ends the run at that step.

   Catches: a declared failure ending the run; no record after the failure.

.. test_case:: A step performed elsewhere and answered as failed is its pass's result, unless the failure is the run's
   :id: TEST_SCRIPTED_PASS_FAILURE_SETTLED_ELSEWHERE
   :verifies: CREQ_HOST_TAKES_PASS_FAILURE, CREQ_HOST_FAILS_ANSWERED_STEP
   :test_kind: error_path
   :coverage: full

   The loop's step performed by a person: answered as failed for a reason of
   its own, the run goes on to the third pass, which is given the failure the
   router passes on, the failure and what was spent for it recorded; then
   completes. Answered as failed for the run, the run ends with it and no
   record is handed over.

   Catches: a failure performed elsewhere passed over; the run's failure
   taken as the pass's.

.. test_case:: A loop whose step fails on a pass runs end to end, by script and by an invoked workflow
   :id: TEST_COMMAND_FAILED_PASS_RUN_END_TO_END
   :verifies: CREQ_HOST_TAKES_PASS_FAILURE, CREQ_RUN_TAKES_PASS_FAILURE
   :test_kind: positive
   :coverage: full

   ``agconflo run`` on a loop whose step fails on its second pass, the
   failure declared and taken by the router: exit 0 and ``pass 3``, eight
   activations, one failure recorded; resumed once finished, the same, the
   record unchanged. The step performed by a workflow it invokes: the same
   result, seventeen activations, each invocation's three counted. Without
   ``failed``, exit status 5 naming the step and its error.

   Catches: the engine's parts each right and the binary still ending the
   run; an invoked run's spending lost with its failure.

.. test_case:: An order on a cycle nothing starts is reported, and one a first context starts is not
   :id: TEST_WIRING_ORDER_CYCLE_REPORTED
   :verifies: CREQ_VALIDATOR_ORDER_CYCLE_STARTED
   :test_kind: error_path
   :coverage: full

   Reported: an instance after itself, as one coming after itself; two
   instances each after the other; an order closing a cycle through a
   binding declaring no first context; an order on a router whose input
   its instance takes with a first context. Not reported: the binding back
   declaring a first context, the instance ordered on the cycle running on
   its passes.

   Catches: cycles followed through bindings alone; an instance after
   itself said to read its own output.

.. test_case:: An instance whose orders and inputs share no pass is reported with each one's passes
   :id: TEST_WIRING_UNPAIRED_ORDERS_REPORTED
   :verifies: CREQ_VALIDATOR_ORDERS_PAIRED
   :test_kind: error_path
   :coverage: full

   ``y`` and ``z`` on two branches of one router: ``j``, after both, and
   ``k``, reading ``y`` and after ``z``, are each reported, the orders
   named apart from the inputs, with "the inputs and orders of 'k'" and
   "after 'z' on" the passes of ``z``.

   Catches: orders left out of the pairing; an order named as a parameter.

.. test_case:: Two sets of routes are one exactly where they hold the same, and settled as soon as they can be
   :id: TEST_ROUTES_SETS_OF_ROUTES_TOLD_APART
   :verifies: CREQ_SCHEDULER_REPORTS_UNPAIRED, CREQ_SCHEDULER_READS_ENDED_LOOP
   :test_kind: property
   :coverage: partial

   Any two sets over four routers of two branches, asked in any order, each
   written as routers taking branches, met and joined in any way: they are
   held at one place exactly where they hold the same of all 81 routes. For
   each of those routes and any part of it told, a set answers yes or no
   where every way of going on agrees, and that it cannot tell yet where
   they do not.

   Catches: a loop taken as ended, or a pass as one of a step's, before the
   routes settle it.

.. test_case:: Sixty choices one after another and beside each other are held in under a thousand nodes
   :id: TEST_ROUTES_SETS_OF_ROUTES_STAY_SMALL
   :verifies: CREQ_SCHEDULER_REPORTS_UNPAIRED
   :test_kind: positive
   :coverage: partial

   Sixty choices whose branches meet again, each made after the one before,
   and sixty made beside each other, all read together: the same set, told
   apart by sixty routers, and fewer than 1,000 nodes held for both.

   Catches: a workflow's check growing with every combination of its
   branches.

The cases that follow are whole runs of workflows whose loops follow one
another, in the module ``passes`` of ``agconflo-core``. Each says what every
activation is given, runs the workflow written in both orders to the same
activations, and resumes it from the record before every step to the rest of
them.

.. test_case:: A loop entered from the exit of another runs after it, its passes given that exit
   :id: TEST_PASSES_LOOPS_IN_A_ROW_RUN
   :verifies: CREQ_SCHEDULER_READS_ENDED_LOOP, FEAT_ENDED_LOOP_SERVES
   :test_kind: positive
   :coverage: full

   A loop of three passes, one of two entered on its router's exit, and a
   step after that one's: both passes of the second loop are given the third
   draft of the first, and the last step the second's.

   Catches: the context taken once, the second loop stalling on its second
   pass; the first or an earlier pass read.

.. test_case:: Exits loops apart are read together, and what each ended loop made on its last pass
   :id: TEST_PASSES_EXITS_OF_LOOPS_READ_BESIDE_EACH_OTHER
   :verifies: CREQ_SCHEDULER_READS_ENDED_LOOP, FEAT_ENDED_LOOP_SERVES
   :test_kind: positive
   :coverage: full

   Three loops in a row: a step reads the exit of the first beside that of
   the last, another the first loop's draft with no exit of its own beside
   it, and the third loop's drafter reads that draft on each of its passes.
   Each is given the draft of the pass the first loop was left on.

   Catches: an exit's step forgetting which loops ended before it; the
   latest or first pass of an ended loop read.

.. test_case:: A list taken part by part in the body of a later loop is gone through on each of its passes
   :id: TEST_PASSES_LIST_TAKEN_IN_THE_BODY_OF_A_LATER_LOOP
   :verifies: CREQ_SCHEDULER_READS_ENDED_LOOP, CREQ_SCHEDULER_GIVES_EACH_PART
   :test_kind: positive
   :coverage: partial

   The second of two loops lists items on each of its passes, takes them part
   by part and goes round on what they gave: two items, then one, each pass
   gathered before its router runs.

.. test_case:: Rounds entered on a branch run on it alone, their result met with the other branch's
   :id: TEST_PASSES_ROUNDS_ENTERED_ON_A_BRANCH_RUN
   :verifies: CREQ_SCHEDULER_READS_ROUNDS_ONCE_ENDED, CREQ_SCHEDULER_GIVES_WHICHEVER
   :test_kind: positive
   :coverage: full

   A fork to a list gone through in rounds or to one step, met in one
   binding: on the first branch the reader is given every part of two rounds
   once they have ended, on the other that step's output, the rounds never
   begun.

   Catches: the rounds' result read as the run's one pass, both sources then
   seeming made on it.

.. test_case:: Four rounds side by side after a loop's exit are all read by a step on a later loop
   :id: TEST_PASSES_ROUNDS_BESIDE_EACH_OTHER_AFTER_AN_EXIT_RUN
   :verifies: CREQ_SCHEDULER_READS_ROUNDS_ONCE_ENDED, CREQ_SCHEDULER_READS_ENDED_LOOP
   :test_kind: positive
   :coverage: full

   Four lists each gone through in rounds, all entered on one loop's exit,
   their results read by a drafter gone back to by a fork behind it: both of
   its passes are given all four.

.. test_case:: An order across a loop's exit is kept by that loop's last pass
   :id: TEST_PASSES_ORDERS_ACROSS_AN_EXIT_KEPT
   :verifies: CREQ_SCHEDULER_READS_ENDED_LOOP, CREQ_SCHEDULER_WAITS_FOR_ORDERS
   :test_kind: positive
   :coverage: full

   A later loop's drafter comes after a step the first loop runs on every
   pass of its own, written to run late: the drafter runs only once that
   step has made the last of them, and on its second pass without waiting
   again.

   Catches: an order across an exit kept by the first pass.

.. test_case:: A step reading a fork's exit and each pass of a later loop waits for the one and runs on each of the other
   :id: TEST_PASSES_EXITS_READ_ON_EACH_PASS_OF_A_LATER_LOOP
   :verifies: CREQ_SCHEDULER_READS_ENCLOSING_PASS
   :test_kind: positive
   :coverage: partial

   A step off a loop reads its drafter and the exit of a fork beside the
   loop: it runs on each of three passes, each given that pass's draft and
   the one exit.

.. test_case:: A first context is read on the loop's first pass, not on the reader's
   :id: TEST_PASSES_FIRST_CONTEXT_READ_ON_THE_LOOPS_FIRST_PASS_ALONE
   :verifies: CREQ_SCHEDULER_GIVES_FIRST
   :test_kind: error_path
   :coverage: partial

   A step on a branch the loop takes on its second pass and one after its
   exit each read what went round before the pass they are on, their
   bindings declaring a first context: neither is given it.

   Catches: the context given on the instance's first pass, not the
   binding's.

.. test_case:: A loop's exit beside passes that loop drives is a defect
   :id: TEST_PASSES_EXIT_BESIDE_PASSES_ITS_LOOP_DRIVES_REFUSED
   :verifies: CREQ_VALIDATOR_REPORTS_UNPAIRED, CREQ_SCHEDULER_REPORTS_UNPAIRED
   :test_kind: error_path
   :coverage: partial

   A history reading every draft back from a first context, on one pass more
   than the loop, read beside the loop's exit: refused, in the words an
   author reads. The control: the exit read without it.

   Catches: the step after the exit run once for each entry of the history.

.. test_case:: Two inputs parted at a router loops further up are a defect
   :id: TEST_PASSES_INPUTS_PARTED_LOOPS_FURTHER_UP_REFUSED
   :verifies: CREQ_VALIDATOR_REPORTS_UNPAIRED, CREQ_SCHEDULER_REPORTS_UNPAIRED
   :test_kind: error_path
   :coverage: partial

   The exit of a loop beside the exit of a second loop entered only where
   the first is left another way: refused, naming the first loop's router.
   The controls: the two read as alternatives, and the exits one run takes.

   Catches: two exits each read as made once, and no run making both.

.. test_case:: A loop inside a loop is a defect, and one loop gone back to by both routers is not
   :id: TEST_PASSES_LOOP_INSIDE_A_LOOP_REFUSED
   :verifies: CREQ_VALIDATOR_REPORTS_UNPAIRED, CREQ_SCHEDULER_REPORTS_UNPAIRED
   :test_kind: error_path
   :coverage: partial

   A loop entered on each pass of another whose router reads what it leaves:
   its drafter refused, and nothing beside it. The control: both routers
   going back to the one drafter.

   Catches: a loop inside another passed as one after it.

.. test_case:: Any chain of loops pairs its contexts, ends, and runs the same in any order and from any record
   :id: TEST_PASSES_CHAINS_OF_LOOPS_PAIRED
   :verifies: CREQ_SCHEDULER_READS_ENDED_LOOP, CREQ_SCHEDULER_GIVES_ONE_PASS, CREQ_SCHEDULER_GIVES_WHICHEVER, FEAT_ENDED_LOOP_SERVES
   :test_kind: property
   :coverage: full

   Chains of up to five parts: steps, forks meeting again, loops with one to
   three ways back and as many ways out, some with a hint on one of the ways
   back read otherwise on the others, and rounds, with up to six steps
   more reading any two outputs of it, kept where the workflow stays sound.
   Every chain is sound, and a run of it whose routers go back three times
   at most reaches one of its ends. Judged from its activations alone, no
   clock asked: none is made from two passes of one step but across a first
   context, what comes back round a loop is made from the pass before, and
   a first context is given once. Written in reverse and resumed from three
   of its records, the chain runs the same.

   Catches: a context of another pass given; a loop taken as ended while
   another way back leads round it; a pass that made none of a binding's
   sources waited on; a hint read otherwise on the pass it was made for.

.. test_case:: Steps picked among beside forks of their own take no sets that double
   :id: TEST_PASSES_PICKS_BESIDE_FORKS_STAY_SMALL
   :verifies: CREQ_VALIDATOR_REPORTS_SHARED_SOURCES, CREQ_VALIDATOR_ACCEPTS_WELL_FORMED
   :test_kind: positive
   :coverage: partial

   A binding picking one of n steps on the branches of one router, each beside
   a fork numbered before that router and one after it; n such picks of four
   in a row; one of n steps picked that each read such a pick; and one of the
   exits of n routers in a row. Each at 2, 4 and 8: sound, and twice the
   steps take under eight times the sets. Until this order one pick of 8
   took ten times those of 4.

   Catches: a router parting a binding's sources asked after forks that only
   some of them read, of one binding, of one inside another, and of one parted
   by several routers.

.. test_case:: The passes of any small workflow are told in the same words whatever order the routers are asked in
   :id: TEST_PASSES_PASSES_TOLD_ALIKE_IN_ANY_ORDER
   :verifies: CREQ_VALIDATOR_REPORTS_SHARED_SOURCES, CREQ_VALIDATOR_REPORTS_UNPAIRED, CREQ_VALIDATOR_OTHERWISE_FITS
   :test_kind: property
   :coverage: partial

   Workflows of up to eight parts, a quarter of them sound: forks with a step
   on each branch, steps reading any sources by up to three bindings, some
   read otherwise, and loops gone back to from one or two routers. Each
   instance's passes in words, the first instance sharing them, and every
   fault of inputs, sources and texts read otherwise are the same with the
   routers asked in the order chosen, from the last to the first as before it,
   and in any other.

   Catches: a refusal naming another router or branch, or one more or fewer,
   for the order sets are held in.

.. test_case:: A step picked from twelve beside forks, two of them on one branch, is refused naming each one's passes
   :id: TEST_PASSES_PICKS_SHARING_A_PASS_REFUSED
   :verifies: CREQ_VALIDATOR_REPORTS_SHARED_SOURCES
   :test_kind: error_path
   :coverage: partial

   One pick of twelve, the last step put on the first one's branch: the forks
   of their own tell the two apart on no pass, so the binding is the one
   defect, two of its sources could be made on one pass, and the passes of
   all twelve are named by their three routers.

   Catches: a fork asked after the picking router taken as what parts two
   sources; a refusal of a large pick lost or cut short.

.. test_case:: Loops after one another with rounds between them and exits joined run end to end through agconflo
   :id: TEST_COMMAND_LOOPS_FOLLOW_ONE_ANOTHER_END_TO_END
   :verifies: FEAT_ENDED_LOOP_SERVES, FEAT_BINDING_TAKES_WHICHEVER, FEAT_PASSES_PAIRED_BEFORE_RUN
   :test_kind: positive
   :coverage: full

   One workflow of the shapes of ``EVD_LOOPS_IN_A_ROW_REFUSED``: a draft gone
   round until it is approved; between the loops a list gone through in
   rounds on one branch or one step on the other, met in one binding; and an
   edit gone back to from two routers, left well or, from either, badly.
   ``agconflo check`` passes it, three runs end at ``done`` and ``wrong`` with
   what each way made, and each record resumes to the same. The second loop
   entered on each pass of the first instead, the check refuses it with exit
   status 4, naming the edit.

   Catches: the engine's parts each right and the binary still refusing the
   shapes, or running them otherwise.

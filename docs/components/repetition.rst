=========================================
Components of a workflow repeating itself
=========================================

The requirements ``ARCH_REPETITION`` allocates to the components it uses,
each defined where its first feature put it: the topology reader in
``components/topology``, the wiring validator in ``components/wiring``, and
the run scheduler and the workflow run in ``components/run``. Each title is
the grammatical subject of
the requirements allocated to it, and the gate in ``scripts/gates`` refuses a
component requirement whose subject is anything else.

An instance's passes follow from its wiring and the first contexts its
bindings declare (``DEC_PASS_CLOCKS``): the run's one pass, or the passes of
one loop, started by a first context, on which the routers above the
instance took the routes leading to it (``DEC_PASSES_ARE_A_LOOPS_ROUTES``).
One set of
passes encloses another when each pass of the other is part of one of its
own. An input on the instance's own passes is taken pass by pass; one on
passes enclosing them is read from the pass the activation belongs to.

.. comp_req:: An activation is given each input of its own pass
   :id: CREQ_SCHEDULER_GIVES_ONE_PASS
   :derived_from: FEAT_REPEAT_ON_NEW_CONTEXTS
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When an instance reads an output made on its own passes, Run scheduler shall give each of its activations the context made on the same pass.

   An input a router passes on is made on the pass of the router on which it
   takes a branch naming the instance; an output on the pass of the instance
   that made it.

   Failure modes:

   - **The earliest context not yet taken given**, and a node joining a
     branch taken on some passes with one taken on all given two passes'
     contexts (``EVD_PASSES_MISPAIRED_ACROSS_A_BRANCH``), which is what the
     scheduler did.
   - **The latest context given**, and what a pass is given turning on the
     order instances are offered in (``EVD_STANDING_BY_INSTANCE_ORDER``).
   - **A context given twice**, and a node answering the same pass again.

.. comp_req:: An instance is offered on its next pass once its inputs hold it
   :id: CREQ_SCHEDULER_OFFERS_AGAIN
   :derived_from: FEAT_REPEAT_ON_NEW_CONTEXTS
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When every input of an instance holds a context of the next of its passes, Run scheduler shall offer that instance for activation.

   An instance on the run's one pass is offered once, and one on no pass
   never. Restated by ``DEC_CHANGE_SCHEDULER_OFFERS_AGAIN``.

   Failure modes:

   - **An instance offered once and never again**, and a repetition that
     stops after its first pass.
   - **An instance offered again on inputs of a pass it has run**, and a
     node running for ever on the same contexts until the budget stops it.
   - **An instance offered before every input holds its next pass**, and
     given another pass's context or none.

.. comp_req:: An activation reads what was made on enclosing passes from the pass it belongs to
   :id: CREQ_SCHEDULER_READS_ENCLOSING_PASS
   :derived_from: FEAT_ENCLOSING_PASS_SERVES
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When an instance reads an output made on passes enclosing its own, Run scheduler shall give each of its activations the context made on the enclosing pass that activation belongs to.

   A pass of a router's branch belongs to the router's pass on which it took
   the branch; every pass belongs to the run's one pass. A pass on a set of a
   router's branches belongs, among the router's passes on a larger set, to
   the one it was taken on.

   Failure modes:

   - **A context made once taken once**, and a repetition reading the brief
     stalling on its second pass.
   - **A branch's node given the enclosing pass's first or latest context**,
     not the one of the pass the branch was taken on.

.. comp_req:: Instances whose inputs share no pass are found
   :id: CREQ_SCHEDULER_REPORTS_UNPAIRED
   :derived_from: FEAT_PASSES_PAIRED_BEFORE_RUN
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: unwanted
   :statement: If the inputs of an instance share no pass, then Run scheduler shall report that instance with the passes each of its inputs comes on.

   Passes are worked out from the wiring and the first contexts its bindings
   declare, before anything runs (``DEC_PASS_CLOCKS``), and the wiring
   validator reports what this finds (``CREQ_VALIDATOR_REPORTS_UNPAIRED``).
   Inputs share a pass when at most one loop still goes round for them, every
   other they are read from having ended, and the routes a run may take make
   them all: of one pass of that loop, and of what is made at most once
   (``DEC_LOOP_EXIT_COMES_ONCE``). The exit of an ended loop shares none
   with passes that loop drives, which are one more than its own. An instance on a cycle no first context starts runs on no pass and is not
   reported here: the validator reports the cycle
   (``CREQ_VALIDATOR_CYCLE_STARTED``).

   Failure modes:

   - **Two branches no route takes together passed**, and their join waiting
     for ever.
   - **A loop's node reading a branch of the loop passed**, and given another
     pass's context or waiting for ever.
   - **A join of two branches a route takes together reported**, refusing a
     workflow whose node has a pass.
   - **Two inputs parted at a router loops further up passed**, their exits
     each read as made once, and no run making both.
   - **A loop inside another passed as one after it**, and its node given
     the outer loop's last pass on every pass of its own.
   - **A cycle nothing starts reported as unpaired**, beside its own
     defect, and the one fault named twice in two ways.

.. comp_req:: A cycle no first context starts is a defect
   :id: CREQ_VALIDATOR_CYCLE_STARTED
   :derived_from: FEAT_PASSES_PAIRED_BEFORE_RUN
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If instances of a workflow reach one another through bindings none of which declares its first context, then Wiring validator shall report a defect naming those instances.

   ``DEC_CYCLE_STARTED_BY_A_FIRST``: every instance on such a cycle waits for
   another on it, so none can be given contexts of any pass. The cycle is
   reported once, its instances in the definition's order, and an instance
   reading from it is not reported beside it. Asked of a definition carrying
   no other defect, whose bindings all resolve.

   Failure modes:

   - **The cycle passed**, and part of a run done before it stops with no
     node able to go on (``EVD_LOOP_FIRST_CONTEXT_UNCHECKED``).
   - **A cycle passed because one binding on it declares a first context**,
     where another edge back declares none and closes a cycle of its own.
   - **Each instance on it reported**, or every instance reading from it,
     and the one forgotten first context named many times.
   - **A cycle a first context starts reported**, refusing a loop that runs.

.. comp_req:: An instance whose inputs share no pass is a defect
   :id: CREQ_VALIDATOR_REPORTS_UNPAIRED
   :derived_from: FEAT_PASSES_PAIRED_BEFORE_RUN
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If the inputs of an instance of a workflow share no pass, then Wiring validator shall report a defect naming that instance and the passes each of its inputs comes on.

   ``DEC_NEVER_TOGETHER_IS_WIRING``: the passes follow from the definition
   alone, so the check is the validator's, and ``agconflo check`` reports it,
   naming too the router two of the inputs need different branches of, which
   may stand loops above either. Asked of a definition carrying no other
   defect and no cycle nothing starts.

   Failure modes:

   - **The instance found only when a run starts**, and a check passing a
     workflow every run of it refuses (``EVD_LOOP_FIRST_CONTEXT_UNCHECKED``).
   - **Passes worked out from bindings that do not resolve**, and defects
     beside a broken binding that are its echo.

.. comp_req:: A run whose nodes cannot be given one pass's contexts is refused
   :id: CREQ_RUN_REFUSES_UNPAIRED
   :derived_from: FEAT_PASSES_PAIRED_BEFORE_RUN
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: unwanted
   :statement: If an instance of a workflow cannot be given contexts of one pass, then Workflow run shall refuse to start naming every such instance.

   An instance whose inputs share no pass is a defect of the wiring
   (``DEC_NEVER_TOGETHER_IS_WIRING``), reported by the wiring validator
   (``CREQ_VALIDATOR_REPORTS_UNPAIRED``), so the run refuses it as it refuses
   every wiring defect, before its signature is asked
   (``CREQ_RUN_REFUSES_DEFECTS``), naming each such instance with the passes
   of its inputs.

   Failure modes:

   - **The run started**, and a node's activation given two passes' contexts
     or none after half of an expensive run.
   - **The first such instance named and the rest left**, and a fix found one
     instance at a time.

.. comp_req:: An output is given to every instance reading it on the pass it was made
   :id: CREQ_RUN_WALKS_EVERY_EDGE
   :derived_from: FEAT_REPEAT_ON_NEW_CONTEXTS
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When the caller reports the output of an instance whose node type does not route, Workflow run shall hold it as the output of the instance's next pass for every instance reading it.

   Restated by ``DEC_CHANGE_RUN_WALKS_EVERY_EDGE``.

   Failure modes:

   - **The output replacing an earlier pass's**, and a reader that has not
     yet run that pass given the later one.
   - **The output held for one reader of several**, and another waiting for
     a pass that went elsewhere.

.. comp_req:: A binding's declared first context is given on its first pass
   :id: CREQ_SCHEDULER_GIVES_FIRST
   :derived_from: FEAT_FIRST_CONTEXT_DECLARED
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When a binding declares its first context, Run scheduler shall give that context to the binding's instance on the binding's first pass and what the binding carries on each pass after.

   ``DEC_FIRST_CONTEXT_DECLARED``: it is the binding's pass 0, and the passes
   of what the binding carries are its passes 1 onward, whenever they are made
   (``DEC_PASS_CLOCKS``).

   Failure modes:

   - **The context placed after what was walked first**, and what a pass is
     given turned on whether the binding's source happened to run before the
     instance.
   - **The context given on the instance's first pass, not the binding's**,
     where the instance is on a branch the loop takes later or on its exit.
   - **The context given for every pass**, as a parameter nothing binds is,
     and the wire's contexts never taken.
   - **The context given to another binding of the instance**, or to the
     same parameter of another instance.

.. comp_req:: A run holds each first context its workflow declares
   :id: CREQ_RUN_HOLDS_DECLARED_FIRST
   :derived_from: FEAT_FIRST_CONTEXT_DECLARED
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When a run starts, Workflow run shall hold for each binding declaring its first context a context holding the declared text, of the type the binding's parameter is declared for.

   ``DEC_FIRST_CONTEXT_DECLARED``: made when the run starts, after its wiring
   and its signature are checked, from the identifier source its caller lends
   it, and held as an argument is, so that its identifier is checked against
   the arguments' (``CREQ_RUN_REFUSES_SHARED_ARGUMENT_IDENTIFIER``). A source
   that has issued every identifier refuses the run.

   Failure modes:

   - **The context made from a source of its own**, and two contexts of the
     run under one identifier.
   - **Its type taken from elsewhere**, the source's output type or a
     made-up one, and a node given a context its parameter is not declared
     for.
   - **A context made for every pass**, and the run's contexts growing with
     nothing to say it.
   - **An exhausted source passed over**, and a context with no identifier
     of its own.

.. comp_req:: A binding's first context is read as its text
   :id: CREQ_READER_READS_FIRST
   :derived_from: FEAT_FIRST_CONTEXT_DECLARED
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a binding is written as a table holding first, Topology reader shall read the text first holds as the first context the binding declares.

   ``DEC_FIRST_CONTEXT_DECLARED``: ``first`` is a table holding ``text``, a
   string, and nothing else, in a binding table beside ``from`` and, for a
   router's input, ``input``. A binding table declaring neither ``first`` nor
   ``each`` still needs its ``input`` (``CREQ_READER_READS_ROUTED_INPUT``,
   ``CREQ_READER_READS_EACH``). A value of
   another kind is refused where it is written
   (``CREQ_READER_FAULT_LOCATED``).

   Failure modes:

   - **The key read past**, and a loop whose first context is declared
     never started.
   - **The text changed on the way**, trimmed or its line breaks dropped,
     and a node given another first context than the one written.
   - **A malformed first context read as none**, and a mistake in it found
     only as a loop that never starts.
   - **The input left optional for every binding table**, and a binding
     meant to take a router's input read as taking its output.

.. comp_req:: An instance's failure type and a source taking a failure are read
   :id: CREQ_READER_READS_PASS_FAILURE
   :derived_from: FEAT_PASS_FAILURE_WIRING_CHECKED
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When an instance holds failed or a binding or a source of its either is written as a table holding failure, Topology reader shall read the context type failed names and the instance failure names, refusing a table holding more.

   ``DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE``. A value of another kind
   is refused where it is written (``CREQ_READER_FAULT_LOCATED``).

   Failure modes:

   - **A failure source read as the instance's output**, and a step given
     what the failing one made on a pass it failed on.
   - **A key beside failure read past**, and a source meant to take a
     router's input read as taking a failure.

.. comp_req:: A failure is declared only where it can be its pass's result
   :id: CREQ_VALIDATOR_PASS_FAILURE_FITS
   :derived_from: FEAT_PASS_FAILURE_WIRING_CHECKED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If an instance declaring its failure gives back that type or is a router or takes a list part by part or is the workflow's output, then Wiring validator shall report a defect naming the instance and which it is.

   ``DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE``,
   ``DEC_FAILURE_TOLD_APART_BY_TYPE``.

   Failure modes:

   - **A failure of the output's type accepted**, and a reader unable to
     tell what failed from what was made.
   - **A router's failure accepted**, its two branches and its declared
     ones counted as one set.
   - **A list step's failure accepted twice**, on the instance and on its
     binding, the two free to disagree.
   - **The output's failure accepted**, and a run's result a failure.

.. comp_req:: A declared failure is taken, and a failure taken is declared
   :id: CREQ_VALIDATOR_PASS_FAILURE_TAKEN
   :derived_from: FEAT_PASS_FAILURE_WIRING_CHECKED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If no binding takes an instance's declared failure or a binding takes a failure its instance does not declare or one alone of another type than its parameter, then Wiring validator shall report a defect naming them.

   Beside the instance's output in ``either``, a failure is given as the
   type it is declared (``DEC_FAILURE_TOLD_APART_BY_TYPE``).

   Failure modes:

   - **A failure no binding takes accepted**, and a failed pass ending the
     run as quiescent, nothing saying which step failed.
   - **An undeclared failure taken**, and a binding that waits for ever.
   - **A failure taken alone as another type**, and a parameter given a
     type it is not declared for.

.. comp_req:: The passes of what reads a step declaring its failure are its output's or its failure's
   :id: CREQ_SCHEDULER_GIVES_PASS_FAILURE
   :derived_from: FEAT_PASS_FAILURE_WIRING_CHECKED
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When an instance declaring its failure made its output or failed on a pass, Run scheduler shall give that pass's output to the bindings taking its output and its failure to those taking its failure, each on that pass alone.

   ``DEC_PASS_FAILURE_A_BRANCH``: such an instance is a router of two
   branches for the passes of what reads it, so a reader of its output has
   no pass where it failed and its other passes stay paired.

   Failure modes:

   - **A reader of the output given a pass it failed on**, and that reader
     waiting for ever, its later passes held up behind it.
   - **The failure given on another pass's clock**, paired with another
     pass's contexts.
   - **A pass counted twice**, once as made and once as taken, and every
     later pass of the step one off.

.. comp_req:: A step's failure is held as its pass's result
   :id: CREQ_RUN_TAKES_PASS_FAILURE
   :derived_from: FEAT_PASS_FAILURE_KEPT
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When its caller reports the failure of an activation whose instance declares its failure, Workflow run shall hold a text of that type saying it as that pass's result, the activation and any call beneath it settled.

   ``DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE``. The activation is the
   one outstanding, or the one beneath a call whose activation is
   outstanding: a call failing fails the pass that made it. Its exchanges
   and what they brought in are held, its activation stays counted, and the
   pass is the failure's (``CREQ_SCHEDULER_GIVES_PASS_FAILURE``). Reported
   the way an item's is (``CREQ_RUN_TAKES_ITEM_FAILURE``), and refused the
   same way, the run as it was, where neither declares a failure.

   Failure modes:

   - **The run ended**, and the passes after it never worked.
   - **The failure held as an output of the step's own type**, and its
     readers given what they cannot tell from a made pass.
   - **The call settled and the pass left outstanding**, the step's script
     run again with a call it can no longer get answered.
   - **The failure not ending the pass for its calls**, and the next pass
     given the output of a call of the same name the failed pass made
     (``CREQ_RUN_CALL_OUTPUT_TO_CALLER``).

.. comp_req:: A step's failure is recorded and taken back on resume
   :id: CREQ_RECORD_HOLDS_PASS_FAILURES
   :derived_from: FEAT_PASS_FAILURE_KEPT
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: event
   :statement: When a run's record is written, Run record shall write each pass's failure with its instance, its inputs and the call it was performing, and on resume take it where the run takes that very failure and refuse it elsewhere.

   ``DEC_PASS_FAILURE_RECORDED``: the event an item's failure is written as
   (``CREQ_RECORD_HOLDS_ITEM_FAILURES``), at version 13. On resume the
   failed pass is not performed again; a failure of another type, a
   composition, or one where the workflow's instance declares none is
   refused as diverged.

   Failure modes:

   - **The failure left out**, and a resumed run performing the failed pass
     again and spending again.
   - **Taken where the workflow no longer declares it**, and a resume going
     on past what would now end the run.
   - **The version left at 12**, and the engine before reading a record
     holding a pass's failure as a divergence naming an item
     (``EVD_OLDER_ENGINE_ON_A_PASS_FAILURE``).

.. comp_req:: A step's own failure is reported to the run as its pass's
   :id: CREQ_HOST_TAKES_PASS_FAILURE
   :derived_from: FEAT_PASS_FAILURE_KEPT
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When an activation of an instance declaring its failure fails with a failure that is not the whole run's, Script host shall report it to the run as that pass's failure, saying it as the failure is said, and go on where the run takes it.

   ``DEC_PASS_FAILURE_IS_ITS_OWN``. Told apart as an item's failure is
   (``CREQ_HOST_TAKES_ITEM_FAILURE``), whether the step was performed by a
   script, by a person, or by a workflow it invokes; a record is handed over
   once the failure is taken.

   Failure modes:

   - **Every failure taken as the pass's**, and the spending limit failing
     each pass after the first instead of stopping the run.
   - **A failure performed elsewhere passed over**, and an invoked workflow
     failing a pass still ending the run.
   - **No record after the failure**, and a resume performing the pass
     again.

.. comp_req:: An order on a cycle nothing starts is a defect
   :id: CREQ_VALIDATOR_ORDER_CYCLE_STARTED
   :derived_from: FEAT_ORDER_KEPT
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If an order is on a cycle of instances no binding declaring a first context starts, then Wiring validator shall report a defect naming those instances.

   An order declares no first context, so a cycle it is on starts only
   where a binding on it declares one, as ``CREQ_VALIDATOR_CYCLE_STARTED``
   asks of bindings alone. An instance after itself is such a cycle, of
   one, and is said as an instance coming after itself.

   Failure modes:

   - **Cycles followed through bindings alone**, and two instances each
     after the other passing a check and never running.
   - **An instance after itself said to read its own output**, which it
     does not.

.. comp_req:: An instance whose orders and inputs share no pass is a defect
   :id: CREQ_VALIDATOR_ORDERS_PAIRED
   :derived_from: FEAT_ORDER_KEPT
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If the passes an instance's orders are kept on and its inputs come on share no pass, then Wiring validator shall report a defect naming that instance and the passes of each.

   The passes of an order are worked out as a binding's
   (``DEC_ORDER_WAITS_AS_A_BINDING``) and chosen among with the instance's
   inputs, as ``CREQ_VALIDATOR_REPORTS_UNPAIRED`` chooses among inputs
   alone.

   Failure modes:

   - **Orders left out of the pairing**, and an instance after two
     branches of one router running on neither's passes, or on the
     wrong one's.
   - **An order named as if it were a parameter.**

.. comp_req:: What an ended loop made is read from its last pass
   :id: CREQ_SCHEDULER_READS_ENDED_LOOP
   :derived_from: FEAT_ENDED_LOOP_SERVES
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When an instance coming after a loop's exit reads an output made on that loop, Run scheduler shall give each of its activations the context made on the loop's last pass and offer none before the loop has ended.

   ``DEC_LOOP_EXIT_COMES_ONCE``. A loop has ended once the routes taken on
   its latest pass are none that go back round it, told as soon as they
   settle it, whichever steps of that pass are still to run. An order is
   kept by the same pass. It holds for an instance the wiring puts after the
   loop, by an exit it reads or one read upstream; an instance reading the
   loop with no such exit is on the loop's own passes
   (``CREQ_SCHEDULER_GIVES_ONE_PASS``).

   Failure modes:

   - **The first or the latest pass so far read**, and a later loop working
     on a draft the earlier one went on from.
   - **The context taken once**, and a later loop stalling on its second
     pass.
   - **A loop taken as ended while another way back still leads round it.**
   - **The end waited for past the exit**, on a step of the last pass that
     never runs.

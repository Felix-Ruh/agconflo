===============================================
Components of running a step once for each item
===============================================

What each component does so that an instance runs once for each part of what
one of its bindings carries (``ARCH_EACH_ITEM``).

.. comp_req:: A binding's each is read as whether it is taken part by part
   :id: CREQ_READER_READS_EACH
   :allocated_to: COMP_TOPOLOGY_READER
   :derived_from: FEAT_EACH_PART_ON_A_PASS
   :ears_pattern: event
   :statement: When a binding is written as a table holding each, Topology reader shall read its boolean as whether the binding takes what it carries part by part, and need no input of that table.

   ``DEC_EACH_DECLARED_ON_THE_BINDING``: ``each`` stands in a binding table
   beside ``from`` and, where they are written, ``input`` and ``first``. A
   binding written as a name, or a table without ``each``, is not taken part by
   part. A value of another kind is refused where it is written
   (``CREQ_READER_FAULT_LOCATED``). Whether ``each`` may stand where it is
   written is the wiring validator's to say, not the reader's
   (``CREQ_READER_NAMES_UNRESOLVED``).

   Failure modes:

   - **The key read past**, and a binding meant to be taken part by part read
     as taking the whole list once.
   - **A table holding each still made to name an input**, and the one way of
     writing it refused.
   - **A value other than a boolean read as false**, and a mistake in it found
     only as a step run once.

.. comp_req:: An instance taking more than one input part by part is a defect
   :id: CREQ_VALIDATOR_EACH_ONCE
   :allocated_to: COMP_WIRING_VALIDATOR
   :derived_from: FEAT_EACH_WIRING_CHECKED
   :ears_pattern: unwanted
   :statement: If an instance takes more than one of its inputs part by part, then Wiring validator shall report one defect naming that instance and those inputs.

   ``DEC_EACH_OF_AN_OUTPUT_OR_AN_ARGUMENT``: one list drives the runs of an
   instance; pairing the parts of two, or running every part of one with every
   part of the other, is nothing a workflow has needed. Reported with the
   instance's other defects, once however many inputs it takes so.

   Failure modes:

   - **Passed**, and the second input given whole to every run
     (``EVD_TWO_EACH_SILENTLY_WRONG``).
   - **Reported once for each input**, and one fault named several times.

.. comp_req:: A binding taken part by part that is neither a node's output nor the workflow's argument is a defect
   :id: CREQ_VALIDATOR_EACH_OF_AN_OUTPUT
   :allocated_to: COMP_WIRING_VALIDATOR
   :derived_from: FEAT_EACH_WIRING_CHECKED
   :ears_pattern: unwanted
   :statement: If a binding taken part by part takes a router's input or declares its first context or its instance's node type routes, then Wiring validator shall report a defect naming that binding.

   ``DEC_EACH_OF_AN_OUTPUT_OR_AN_ARGUMENT``: a list is checked as one when the
   node making it reports it (``DEC_EACH_TAKES_PARTS_OF_ITS_TYPE``), and the
   workflow's argument as the run starts
   (``CREQ_RUN_REFUSES_ARGUMENT_NOT_A_LIST``), which a router's input passed on
   and a declared first context never are; and a router run once per part
   would take a branch per part, where a run goes one way. A node type that
   does not resolve is not asked whether it routes.

   Failure modes:

   - **A first context taken part by part passed**: a text has no part, so the
     first pass runs nothing and gives an empty list.
   - **A router's input taken part by part passed**: a list that was never
     checked, an argument among them, given to the runs part by part.
   - **A router's instance passed**, and its routes counted as passes of a
     list.

.. comp_req:: A binding naming alternatives taken part by part is a defect
   :id: CREQ_VALIDATOR_EACH_NOT_OF_ALTERNATIVES
   :allocated_to: COMP_WIRING_VALIDATOR
   :derived_from: FEAT_EACH_WIRING_CHECKED
   :ears_pattern: unwanted
   :statement: If a binding naming alternatives is taken part by part, then Wiring validator shall report a defect naming that binding.

   ``DEC_EACH_OF_AN_OUTPUT_OR_AN_ARGUMENT``: whichever of its sources was made is
   not one node's output, and one of them may be a router's input, which is
   never checked as a list (``DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON``). A document
   cannot write both, the reader refusing ``each`` beside ``either``; a
   definition built in code can.

   Failure modes:

   - **Passed**, and a router's input passed on taken part by part without
     ever having been checked as a list.

.. comp_req:: Each part of a list taken part by part is given on a pass of its own
   :id: CREQ_SCHEDULER_GIVES_EACH_PART
   :allocated_to: COMP_RUN_SCHEDULER
   :derived_from: FEAT_EACH_PART_ON_A_PASS
   :ears_pattern: event
   :statement: When an instance takes an input part by part and every input it reads holds a context on a pass, Run scheduler shall give that instance part k of that input on nested pass k and nothing on a pass whose input has no part.

   ``DEC_EACH_PART_ON_A_PASS``: the nested passes are the instance's alone,
   inside the pass the list was made on, from which its other inputs are read
   as any enclosing pass's are. An instance whose every input but the list is
   not yet there waits for them, the list made or not.

   Failure modes:

   - **The whole list given**, and the instance run once.
   - **A part given twice, or two parts on one pass**, and an item worked twice
     or one item's run shown another's.
   - **An activation for a list with no part**, given nothing for its
     parameter.

.. comp_req:: The run hands its caller the gathering of the parts' outputs and takes what it composes
   :id: CREQ_RUN_GATHERS
   :allocated_to: COMP_WORKFLOW_RUN
   :derived_from: FEAT_EACH_RESULTS_COMPOSED
   :ears_pattern: event
   :statement: When every part an instance takes part by part on a pass has its output, Workflow run shall hand its caller that gathering before any activation, unless a call is pending, and take what it composes as that output.

   ``DEC_GATHERING_COMPOSED_BY_THE_CALLER``: the run asks for the gathering,
   and the caller composes from its own source of identifiers, under the type
   the instance's node type declares, the outputs joined by the list's
   separator (``DEC_GATHERED_WITH_THE_LIST_SEPARATOR``). Asked to gather with
   nothing due, the run refuses; asked with a source that has nothing left to
   issue, it refuses and the gathering stays due.

   Failure modes:

   - **The outputs composed out of the parts' order**, and the results matched
     to the wrong items.
   - **A gathering left after an activation**, and a reader of the instance
     offered before it, or never.
   - **A gathering taken with nothing due**, and an output made up.

.. comp_req:: A gathering spends no step of the budget and takes no number
   :id: CREQ_RUN_GATHERING_UNCOUNTED
   :allocated_to: COMP_WORKFLOW_RUN
   :derived_from: FEAT_EACH_RESULTS_COMPOSED
   :ears_pattern: event
   :statement: When a gathering is made, Workflow run shall count it against no budget and give it no activation's number, and hand it over before a run whose budget is spent ends.

   ``DEC_GATHERING_UNCOUNTED``: it is no activation; nothing is performed.

   Failure modes:

   - **A gathering counted**, and a list with no part spending a step, and
     every activation number after it, an invoked run's record names among
     them, moved.
   - **The budget checked before the gathering**, and a run whose budget
     covered exactly its last part ending over budget with nothing left to do.

.. comp_req:: An instance is not gathered again until something has been made since
   :id: CREQ_RUN_NO_GATHERING_WITHOUT_PROGRESS
   :allocated_to: COMP_WORKFLOW_RUN
   :derived_from: FEAT_EACH_RESULTS_COMPOSED, FEAT_RUN_QUIESCENCE_ENDS
   :ears_pattern: event
   :statement: When an instance has been gathered, Workflow run shall not hand its caller a gathering of that instance again until an activation's output or route has been taken since.

   ``DEC_NO_GATHERING_WITHOUT_PROGRESS``: a cycle on which every instance takes
   an empty list part by part would otherwise be gathered for ever, never
   counted and never quiescent (``EVD_GATHERING_CYCLE_SPINS``).

   Failure modes:

   - **Gathered on every step**, and a run that never ends and never reaches
     its designated output.
   - **Never gathered twice in a run**, and a loop over a list on each of its
     passes given only the first pass's results.

.. comp_req:: An output taken part by part that is no list of the parameter's type is refused
   :id: CREQ_RUN_REFUSES_NOT_A_LIST
   :allocated_to: COMP_WORKFLOW_RUN
   :derived_from: FEAT_EACH_NOT_A_LIST_REFUSED
   :ears_pattern: unwanted
   :statement: If an output an instance takes part by part is not a composition or holds a part of another type than its parameter, then Workflow run shall refuse the output, naming its maker, reader and part, and leave the activation outstanding.

   ``DEC_EACH_TAKES_PARTS_OF_ITS_TYPE``. The output of an instance that itself
   takes an input part by part is a part of its gathering, and is not checked
   as a list; its gathering is a composition of parts of the type its readers
   take. An output made at an ending is asked to be a list by the readers of
   that ending alone; one that ends its list elsewhere is no part of a
   gathering, and is asked as any.

   Failure modes:

   - **A text refused for the reader of an ending it was not made at**
     (``EVD_TEXT_REFUSED_FOR_ANOTHER_ENDINGS_READER``).
   - **A text taken**, and no activation and an empty result
     (``EVD_TEXT_TAKEN_PART_BY_PART_GIVES_NOTHING``).
   - **A part of another type taken**, and a parameter given a context of a
     type it does not declare.
   - **A part's output checked as a list**, and two lists in sequence refused
     at the first part.

.. comp_req:: A record holds each gathering and gives it back on resume
   :id: CREQ_RECORD_HOLDS_GATHERINGS
   :allocated_to: COMP_RUN_RECORD
   :derived_from: FEAT_EACH_RESULTS_COMPOSED
   :ears_pattern: event
   :statement: When a run's record is written, Run record shall write each gathering, its instance and its composition, in order, and on resume take it where the run would compose those very parts and refuse it elsewhere, naming it.

   ``DEC_RECORD_HOLDS_GATHERINGS``: an event ``gathered`` naming the
   composition, which the record holds as it holds any context, at version 11.
   A resumed source cannot issue a recorded identifier again, so the recorded
   composition is taken, not composed anew.

   Failure modes:

   - **The gathering composed again on resume**, and the result given another
     identifier than the record's.
   - **A gathering taken whose parts are another order or another type**, and
     a resumed run on results it never made.
   - **A record cut after its last part and before its gathering refused**,
     where the gathering is what is left to do.

.. comp_req:: The script host makes a gathering due with its run's source
   :id: CREQ_HOST_GATHERS
   :allocated_to: COMP_SCRIPT_HOST
   :derived_from: FEAT_EACH_RESULTS_COMPOSED
   :ears_pattern: event
   :statement: When the run it drives hands it a gathering, Script host shall compose it from its run's source before taking any answer, and fail that instance when the source has nothing left to issue.

   ``DEC_GATHERING_COMPOSED_BY_THE_CALLER``. A record kept after the last part
   and before its gathering awaits nothing but the gathering, so an answer
   given to it waits for the gathering to be made.

   Failure modes:

   - **An answer refused** because the step it answers is offered only after a
     gathering not yet made.
   - **An exhausted source passed over**, and a run that stops with nothing
     outstanding and nothing said.

.. comp_req:: The runner makes the gatherings due before it names the step a record awaits
   :id: CREQ_RUNNER_GATHERS_BEFORE_THE_AWAITED
   :allocated_to: COMP_RUNNER
   :derived_from: FEAT_EACH_RESULTS_COMPOSED
   :ears_pattern: event
   :statement: When the runner looks for the step a record awaits, Runner shall make the gatherings due with the resumed source first, and fail the instance when the source has nothing left to issue.

   As ``CREQ_HOST_GATHERS`` does for a run's own steps, for a step awaited
   inside a workflow the run invokes, found by its path.

   Failure modes:

   - **A step inside named as not awaited**, and an answer by path refused
     although the person was asked for it.

.. comp_req:: A binding's failed is read as the type of a failed part
   :id: CREQ_READER_READS_FAILED
   :allocated_to: COMP_TOPOLOGY_READER
   :derived_from: FEAT_EACH_FAILED_ITEM_KEPT
   :ears_pattern: event
   :statement: When a binding is written as a table holding failed, Topology reader shall read it as the context type of a failed part if the table also holds each = true, and refuse it at its key otherwise.

   ``DEC_ITEM_FAILURE_DECLARED_ON_THE_BINDING``: ``failed`` stands beside
   ``each = true`` and nowhere else, so a binding saying it without parts is
   refused where it is written (``CREQ_READER_FAULT_LOCATED``), before the
   input such a table would otherwise need is asked for. Its value is a
   context type, held to what any context type's name is held to.

   Failure modes:

   - **The key read past**, and a list whose binding says it keeps failures
     ended by the first one.
   - **failed without each read**, and a binding saying something of parts it
     has not got, found only when nothing fails as said.
   - **An empty or non-string name taken**, and a failed part of no type.

.. comp_req:: A failed part said where it cannot be told apart is a defect
   :id: CREQ_VALIDATOR_FAILED_TOLD_APART
   :allocated_to: COMP_WIRING_VALIDATOR
   :derived_from: FEAT_EACH_FAILED_ITEM_WIRING_CHECKED
   :ears_pattern: unwanted
   :statement: If a binding names a type for a failed part without taking its source part by part or names the type its instance's node type gives back, then Wiring validator shall report a defect naming that binding.

   ``DEC_FAILED_ITEM_A_PART_OF_ITS_TYPE``. A document cannot write the first,
   the reader refusing it; a definition built in code can. A node type that
   does not resolve is not asked for its output.

   Failure modes:

   - **The output's own type passed**, and a failure given back where a later
     step reads it for an output.
   - **failed without parts passed**, and a definition saying something that
     never happens.

.. comp_req:: A list whose failed parts are kept, taken part by part again, is a defect
   :id: CREQ_VALIDATOR_EACH_NOT_OF_FAILED
   :allocated_to: COMP_WIRING_VALIDATOR
   :derived_from: FEAT_EACH_FAILED_ITEM_WIRING_CHECKED
   :ears_pattern: unwanted
   :statement: If a binding takes part by part what an instance gives back whose own binding names a type for a failed part, then Wiring validator shall report a defect naming that binding and that instance.

   ``DEC_FAILED_ITEM_A_PART_OF_ITS_TYPE``: such a list holds parts of two
   types, and a parameter is of one. What it gives back is not checked as a
   list when it is gathered (``CREQ_RUN_REFUSES_NOT_A_LIST``), so left to
   run, a failure would be given to a parameter of another type. A step
   reading the list whole, and sorting its parts by type, is the way on.

   Failure modes:

   - **Passed**, and a failed part given as an item to a step declaring
     another type.

.. comp_req:: The run takes an item's failure as that part's output
   :id: CREQ_RUN_TAKES_ITEM_FAILURE
   :allocated_to: COMP_WORKFLOW_RUN
   :derived_from: FEAT_EACH_FAILED_ITEM_KEPT
   :ears_pattern: event
   :statement: When its caller reports an item's failure and the binding taking that item names a type for a failed part, Workflow run shall hold a text of that type saying it as that part's output, the part's activation and any call beneath it settled.

   ``DEC_FAILED_ITEM_A_PART_OF_ITS_TYPE``. The item is the activation
   outstanding, or the one beneath a call whose activation is outstanding:
   a call failing fails the part that made it. Its exchanges and what they
   brought in are held, its activation stays counted, and the next part is
   offered next, as after an output. Refused, the run as it was, when nothing
   is outstanding, when the activation's binding takes no failed part, and
   when the source lent has nothing left to issue; a refused report leaves the
   run's own way of failing, which ends it (``CREQ_RUN_ENDS_ON_FAILURE``).

   Failure modes:

   - **The run ended**, and the parts after it never worked.
   - **The failure held under the output's type**, and nothing to tell it
     from an output by.
   - **The call settled and the part left outstanding**, the part's script run
     again with a call it can no longer get answered.
   - **What the failed activation brought in dropped**, and its exchanges in
     the record naming contexts nothing holds.
   - **Taken for an activation no binding lets fail**, and a step's failure
     swallowed where the workflow said nothing.
   - **The failure not ending the part's activation for its calls**, and the
     next part given the output of a call of the same name the failed part
     made (``CREQ_RUN_CALL_OUTPUT_TO_CALLER``).

.. comp_req:: A record holds each item's failure and gives it back on resume
   :id: CREQ_RECORD_HOLDS_ITEM_FAILURES
   :allocated_to: COMP_RUN_RECORD
   :derived_from: FEAT_EACH_FAILED_ITEM_KEPT
   :ears_pattern: event
   :statement: When a run's record is written, Run record shall write each item's failure with its instance, its inputs and the call it was performing, and on resume take it where the run takes that very failure and refuse it elsewhere.

   ``DEC_FAILED_ITEM_RECORDED``: an event ``failed`` naming the failure,
   which the record holds as it holds any context, since version 12. It is
   counted with outputs and routes against what the record says was spent.
   On resume the failed item is not offered again; the item's inputs are
   checked as an output's are, and a failure of another type, a composition,
   or one the workflow's binding does not take, is refused as diverged.

   Failure modes:

   - **The failure left out**, and a resumed run working the failed item
     again and spending again.
   - **Taken where the workflow no longer lets the item fail**, and a resume
     going on past what would now end the run.
   - **Not counted**, and a record refused as spending disagreeing with what
     it holds.

.. comp_req:: The script host reports an item's own failure to the run as the item's
   :id: CREQ_HOST_TAKES_ITEM_FAILURE
   :allocated_to: COMP_SCRIPT_HOST
   :derived_from: FEAT_EACH_FAILED_ITEM_KEPT
   :ears_pattern: event
   :statement: When an activation for a part fails with a failure that is not the whole run's, Script host shall report it to the run as the item's failure, saying it as the failure is said, and go on where the run takes it.

   ``DEC_ITEM_FAILURE_IS_ITS_OWN``. The failures that are the whole run's -
   its spending limit, a priced call whose cost is not known, identifiers run
   out, an exchange the run refuses, a resume that diverged, and a step
   performed elsewhere reported failed for the run - end the run as any
   failure does, and so does a failure the run does not take as an item's
   (``CREQ_RUN_ENDS_ON_FAILURE``). A record is handed over after a failure
   taken, holding it and what was spent elsewhere for it.

   Failure modes:

   - **Every failure taken as the item's**, and the spending limit failing
     each item after the first instead of stopping the run.
   - **A failure performed elsewhere passed over**, and an invoked workflow
     failing as an item still ending the run.
   - **No record after the failure**, and a resume working the item again.

.. comp_req:: An invoked run's failure that is the whole run's settles its step as the run's
   :id: CREQ_RUNNER_RUNS_FAILURE_CROSSES
   :allocated_to: COMP_RUNNER
   :derived_from: FEAT_EACH_FAILED_ITEM_KEPT
   :ears_pattern: event
   :statement: When an invoked run ends with a node's failure that is the whole run's, Runner shall settle the step that invoked it as failed for the run, saying how the invoked run ended.

   ``DEC_ITEM_FAILURE_IS_ITS_OWN``: the spending limit is shared by every run
   of a tree, so one met inside an item's invoked workflow is not that item's
   alone. Any other way an invoked run ends without its result, its own
   budget included, settles the step as failed
   (``DEC_INVOKED_ENDING_SETTLES_THE_STEP``), which a binding keeping failed
   items may take as the item's.

   Failure modes:

   - **Settled as an ordinary failure**, and a binding keeping failed items
     swallowing the spending limit item after item.

.. comp_req:: A binding's rounds is read as the most rounds it takes its list in
   :id: CREQ_READER_READS_ROUNDS
   :derived_from: FEAT_ROUNDS_UNTIL_NOTHING_NEW
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a binding's table holds rounds, Topology reader shall read its whole number as the most rounds that binding takes its list in.

   Refused where it is written: beside no ``each = true``, as ``failed`` is,
   and a number below 1, or not a whole number.

   Failure modes:

   - **Rounds read without each**, and a binding that takes no list said to
     take one in rounds.
   - **A cap of 0 read**, rounds that could never run one.

.. comp_req:: A binding's rounds is written beside each
   :id: CREQ_WRITER_WRITES_ROUNDS
   :derived_from: FEAT_ROUNDS_UNTIL_NOTHING_NEW
   :allocated_to: COMP_TOPOLOGY_WRITER
   :ears_pattern: event
   :statement: When Topology writer writes a definition, Topology writer shall write each binding's most rounds as rounds beside each and refuse to write one the reader would refuse.

   Failure modes:

   - **Rounds dropped as a binding is written**, and a loop that ran for
     ever after an editor's change.
   - **Rounds written that cannot be read back**, without ``each``, of 0,
     or past the largest whole number a document holds, which the review of
     ``PR_159`` found written as that number.

.. comp_req:: Rounds end on an empty list after the first or at their cap
   :id: CREQ_SCHEDULER_ENDS_THE_ROUNDS
   :derived_from: FEAT_ROUNDS_UNTIL_NOTHING_NEW
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When a list taken in rounds has no part on a pass after the first or every instance of their cycle has run as many passes as their cap, Run scheduler shall offer no instance of that cycle a further pass.

   ``DEC_ROUNDS_END_ON_AN_EMPTY_LIST``. The first pass is a round whatever
   its list, its empty list gathered as any. No item is judged new or old.

   Failure modes:

   - **Ended at the cap before the cycle's last round is through**, the
     step after the loop on the cycle not yet run on it.
   - **A step of the cycle run past the cap**, its activation spent on a
     round that never comes.
   - **Not ended on an empty list**, and the cycle gone round for ever.

.. comp_req:: Each round of a list taken in rounds gives every part so far
   :id: CREQ_SCHEDULER_GIVES_EVERY_ROUND
   :derived_from: FEAT_EACH_RESULTS_COMPOSED, FEAT_ROUNDS_UNTIL_NOTHING_NEW
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When every part of a round of a list taken in rounds has its output, Run scheduler shall name for gathering the outputs of every part of every round so far in order.

   ``DEC_ROUNDS_GIVE_EVERY_PART_SO_FAR``. A failed part kept as its output
   is among them.

   Failure modes:

   - **A round's parts alone gathered**, and the step answering after the
     loop given one round's facts.

.. comp_req:: What reads rounds from off their cycle is given them once they have ended
   :id: CREQ_SCHEDULER_READS_ROUNDS_ONCE_ENDED
   :derived_from: FEAT_ROUNDS_UNTIL_NOTHING_NEW
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: ubiquitous
   :statement: Run scheduler shall give a binding from an instance on a cycle in rounds to one off it that instance's last output on one pass once the rounds have ended, and keep an order after one only then.

   ``DEC_ROUNDS_READ_ONCE_ENDED``. On the passes enclosing the cycle's: once,
   at the top of a workflow. A binding declaring its first context gives it
   on the pass before (``CREQ_SCHEDULER_GIVES_FIRST``).

   Failure modes:

   - **Given on the first round**, or never while the cycle goes round, as
     measured (``EVD_ROUNDS_NEVER_END``).
   - **Given on every pass after the end**, its instance run until the
     budget is spent, as the review of ``PR_159`` found where the binding
     declared its first context.
   - **An order from off the cycle kept by the first round.**

.. comp_req:: Rounds off a cycle through their list's source are a defect
   :id: CREQ_VALIDATOR_ROUNDS_ON_A_CYCLE
   :derived_from: FEAT_ROUNDS_UNTIL_NOTHING_NEW
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If a binding takes its list in rounds and its instance and that list's source are on no one cycle with no router on it that a first context starts, then Wiring validator shall report a defect naming that binding.

   A cycle no first context starts is the cycle defect, asked first.

   Failure modes:

   - **Rounds with no way back let through**, a list gone through once.
   - **Rounds through a router taken**, a loop the router already ends.

.. comp_req:: Two lists taken in rounds on one cycle are a defect
   :id: CREQ_VALIDATOR_ROUNDS_ONCE_ON_A_CYCLE
   :derived_from: FEAT_ROUNDS_UNTIL_NOTHING_NEW
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If more than one binding takes its list in rounds on one cycle, then Wiring validator shall report one defect naming those bindings.

   ``DEC_ROUNDS_DECLARED_ON_THE_EACH_BINDING``: one binding's rounds go
   round a cycle.

   Failure modes:

   - **Two let through**, as the review of ``PR_159`` found: the cycle run
     under the later binding's cap, and the earlier binding's rounds given
     back one at a time.

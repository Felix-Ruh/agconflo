=======================================
A step run once for each item of a list
=======================================

A list one step made, gone through one item at a time, each item a step of its
own, the results given back as one list (``STKH_EACH_ITEM``). A list is a
composed context and its items are its parts; which input is taken part by part
is said on the binding that carries it.

.. feat_req:: A binding taken part by part runs its instance once for each part
   :id: FEAT_EACH_PART_ON_A_PASS
   :derived_from: STKH_EACH_ITEM
   :ears_pattern: event
   :verification_method: test
   :statement: When a binding takes its source's output part by part, Agconflo shall activate its instance once for each part of that output, on a pass of its own given that part for the binding's parameter.

   Each part is given on a pass of its own, nested in the pass the list was
   made on (``DEC_EACH_PART_ON_A_PASS``), so an activation is given its item and
   nothing of the others, and an output with no part gives no activation. The
   instance's other inputs are read from the pass the list was made on, as any
   input made on passes enclosing an instance's own is.

.. feat_req:: A binding taken part by part where it cannot be is rejected
   :id: FEAT_EACH_WIRING_CHECKED
   :derived_from: STKH_EACH_ITEM, STKH_WIRING_CHECKED
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If an instance takes more than one input part by part or takes part by part another instance's input or a first context it declares or is a router's taking an input part by part, then Agconflo shall reject that workflow.

   ``DEC_EACH_OF_AN_OUTPUT_OR_AN_ARGUMENT``. Each of these, left to run, does
   something nobody wrote: a second input taken part by part is given whole
   (``EVD_TWO_EACH_SILENTLY_WRONG``), another instance's input was never
   checked as a list, a first context is a text with no part, and a router
   running once per part would take a branch per part.

.. feat_arch:: Running a step for each item is answered by the scheduler and composed by the caller
   :id: ARCH_EACH_ITEM
   :realises: FEAT_EACH_PART_ON_A_PASS
   :uses: COMP_TOPOLOGY_READER, COMP_TOPOLOGY_WRITER, COMP_WIRING_VALIDATOR, COMP_WIRING_DEFECT, COMP_RUN_SCHEDULER, COMP_WORKFLOW_RUN, COMP_RUN_RECORD, COMP_SCRIPT_HOST, COMP_RUNNER
   :statement: Agconflo shall allocate running a step for each item to the topology reader, the topology writer, the wiring validator, the wiring defect, the run scheduler, the workflow run, the run record, the script host and the runner.

   No new component; each of these is given one more thing to do:

   - The topology reader and writer read and write ``each`` on a binding.
   - The wiring validator, with the wiring defect, refuses ``each`` where it
     cannot stand: twice on one instance, beside ``input`` or ``first``, or on a
     router's instance.
   - The run scheduler gives an instance taken part by part one part a pass and
     keeps those passes' outputs apart.
   - The workflow run hands its caller the gathering of those outputs, takes
     the composition its caller makes, and refuses an output taken part by part
     that is no list of the parameter's type.
   - The run record writes each gathering and takes it back on resume.
   - The script host composes a gathering from its run's source, and the
     runner does so before it names the step a record awaits.

   The decisions this is built against are named here rather than linked:
   ``DEC_EACH_DECLARED_ON_THE_BINDING`` the reader and writer;
   ``DEC_EACH_PART_ON_A_PASS`` the scheduler; ``DEC_GATHERING_COMPOSED_BY_THE_CALLER``,
   ``DEC_GATHERING_UNCOUNTED`` and ``DEC_NO_GATHERING_WITHOUT_PROGRESS`` the run,
   the script host and the runner; ``DEC_RECORD_HOLDS_GATHERINGS`` the record.

.. feat_arch:: A binding taken part by part where it cannot be is found by the wiring validator
   :id: ARCH_EACH_WIRING_CHECKED
   :realises: FEAT_EACH_WIRING_CHECKED
   :uses: COMP_WIRING_VALIDATOR, COMP_WIRING_DEFECT
   :statement: Agconflo shall allocate rejecting a binding taken part by part where it cannot be to the wiring validator and the wiring defect.

   The validator finds it with the definition's other defects
   (``DEC_EACH_OF_AN_OUTPUT_OR_AN_ARGUMENT``), and the defect carries the
   instance, and the parameter where one binding is at fault, as values. A run of the
   workflow is refused as for any wiring defect, and ``agconflo check`` names
   it.

.. feat_req:: What the runs of an instance taken part by part gave comes back composed in the parts' order
   :id: FEAT_EACH_RESULTS_COMPOSED
   :derived_from: STKH_EACH_ITEM
   :ears_pattern: event
   :verification_method: test
   :statement: When every part an instance takes part by part on a pass has its pass's output, Agconflo shall give whatever reads that instance's output those outputs composed in the parts' order, after every earlier round's where it takes them in rounds.

   Its last clause was added for rounds
   (``DEC_CHANGE_EACH_RESULTS_COMPOSED_ROUNDS``): each round gives every
   part's output so far (``DEC_ROUNDS_GIVE_EVERY_PART_SO_FAR``).

   The parent's last clause: the results come back as one list. Composed under
   the type the instance's node type declares, joined as the list was
   (``DEC_GATHERED_WITH_THE_LIST_SEPARATOR``), by whoever drives the run, from
   its own source of identifiers (``DEC_GATHERING_COMPOSED_BY_THE_CALLER``). A
   list with no part gives an empty composition and no activation, so an
   instance reading it runs on nothing rather than waiting.

   It can be false while ``FEAT_EACH_PART_ON_A_PASS`` holds: each part run on a
   pass of its own, and a reader given the last part's output, or each output
   in turn, as passes are read today.

.. feat_req:: An output taken part by part that is no list of the parameter's type is refused
   :id: FEAT_EACH_NOT_A_LIST_REFUSED
   :derived_from: STKH_EACH_ITEM
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If an output an instance takes part by part is not a composition or holds a part of another type than that instance's parameter, then Agconflo shall refuse that output.

   ``DEC_EACH_TAKES_PARTS_OF_ITS_TYPE``. A text has no part: taken part by
   part, it gave no activation and an empty result, silently
   (``EVD_TEXT_TAKEN_PART_BY_PART_GIVES_NOTHING``). Refused when the node making
   it reports it, its activation left outstanding, as any output of the wrong
   kind is. The output of an instance that itself takes an input part by part
   is one part of what its gathering composes, and is not checked as a list.

.. feat_arch:: The results of the runs part by part are gathered by the run, made by its caller and kept by the record
   :id: ARCH_EACH_RESULTS
   :realises: FEAT_EACH_RESULTS_COMPOSED, FEAT_EACH_NOT_A_LIST_REFUSED
   :uses: COMP_RUN_SCHEDULER, COMP_WORKFLOW_RUN, COMP_RUN_RECORD, COMP_SCRIPT_HOST, COMP_RUNNER
   :statement: Agconflo shall allocate giving back the results of an instance taken part by part, and refusing an output that is no list, to the run scheduler, the workflow run, the run record, the script host and the runner.

   - The run scheduler keeps the outputs of the passes of the parts apart and
     names the instance whose parts all have one.
   - The workflow run hands its caller that gathering before any activation,
     takes the composition it makes, and refuses an output taken part by part
     that is no list of the parameter's type.
   - The run record writes each gathering and takes it back on resume.
   - The script host makes the gatherings due with its run's source, and the
     runner does so before it names the step a record awaits.

   An architecture of its own rather than more for ``ARCH_EACH_ITEM`` to
   realise, as these came in a later commit of the same work.

.. feat_req:: A part whose step failed is given back as its failure where its binding says so
   :id: FEAT_EACH_FAILED_ITEM_KEPT
   :derived_from: STKH_ITEM_FAILURE_KEPT, STKH_EACH_ITEM
   :ears_pattern: event
   :verification_method: test
   :statement: When the activation for a part fails and the binding taking those parts names a type for a failed part, Agconflo shall hold a text of that type saying the failure as that part's output and go on with the next part.

   Said on the binding taking the list (``DEC_ITEM_FAILURE_DECLARED_ON_THE_BINDING``),
   as ``failed = "unchecked"`` beside ``each = true``. The failure is held in
   the part's place, so what the instance gives back holds each item's
   outcome in the items' order (``FEAT_EACH_RESULTS_COMPOSED``), and of a
   type of its own, which is how it is told apart from the outputs beside it
   (``DEC_FAILED_ITEM_A_PART_OF_ITS_TYPE``). A failure of the run rather than
   of the item - its budget, its spending limit, a resume that diverged -
   still ends the run.

   It can be false while its parents hold: a part whose failure is answered
   with the failure's text under the output's type goes on and is given back,
   and a later step takes it for a result.

.. feat_req:: A failed part said where it cannot be told apart is rejected
   :id: FEAT_EACH_FAILED_ITEM_WIRING_CHECKED
   :derived_from: STKH_ITEM_FAILURE_KEPT, STKH_WIRING_CHECKED
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a binding names a type for a failed part without taking its source part by part or names its node's output type or takes part by part what an instance keeping failed parts gives back, then Agconflo shall reject that workflow.

   ``DEC_FAILED_ITEM_A_PART_OF_ITS_TYPE``. Without parts there is no part to
   fail; a failure of the output's own type is not told apart from an output;
   and a list holding failures has parts of two types, which no one parameter
   can be given one at a time.

.. feat_arch:: An item's failure is read with the binding, taken by the run and kept by the record
   :id: ARCH_EACH_FAILED_ITEM
   :realises: FEAT_EACH_FAILED_ITEM_KEPT, FEAT_EACH_FAILED_ITEM_WIRING_CHECKED
   :uses: COMP_TOPOLOGY_READER, COMP_TOPOLOGY_WRITER, COMP_WIRING_VALIDATOR, COMP_WIRING_DEFECT, COMP_WORKFLOW_RUN, COMP_RUN_RECORD, COMP_SCRIPT_HOST
   :statement: Agconflo shall allocate keeping a part's failure as its result to the topology reader, the topology writer, the wiring validator, the wiring defect, the workflow run, the run record and the script host.

   - The topology reader and writer read and write ``failed`` beside ``each``.
   - The wiring validator, with the wiring defect, refuses ``failed`` where a
     failed part could not be told apart.
   - The workflow run takes an item's failure, reported by its caller, as the
     part's output, with any call the part was performing.
   - The run record writes it and takes it back on resume.
   - The script host reports to the run, as the item's, the failures of an
     item's activation that are the item's own.

   ``DEC_ITEM_FAILURE_DECLARED_ON_THE_BINDING`` the reader and writer;
   ``DEC_FAILED_ITEM_A_PART_OF_ITS_TYPE`` the validator and the run;
   ``DEC_FAILED_ITEM_RECORDED`` the record.

.. feat_arch:: Which failures are an item's is the script host's to tell and the runner's to carry
   :id: ARCH_EACH_FAILED_ITEM_TOLD
   :realises: FEAT_EACH_FAILED_ITEM_KEPT
   :uses: COMP_SCRIPT_HOST, COMP_RUNNER
   :statement: Agconflo shall allocate telling an item's own failure from the whole run's to the script host and the runner.

   - The script host reports a failure of an item's activation that is not
     the whole run's to the run as the item's, and hands over a record after
     it.
   - The runner settles a step whose invoked run ended with the whole run's
     failure as failed for the run.

   ``DEC_ITEM_FAILURE_IS_ITS_OWN`` both. An architecture of its own rather
   than more for ``ARCH_EACH_FAILED_ITEM`` to realise, as these came in a
   later commit of the same work.

.. feat_req:: A list taken in rounds is gone round until a round's list has no part
   :id: FEAT_ROUNDS_UNTIL_NOTHING_NEW
   :derived_from: STKH_ITEMS_NAMED_BY_RESULTS
   :ears_pattern: event
   :verification_method: test
   :statement: When a binding takes its list part by part in rounds, Agconflo shall run the cycle through its instance and that list's source a round a pass until a round's list has no part or the rounds reach their cap.

   Written ``rounds = N`` beside ``each = true``
   (``DEC_ROUNDS_DECLARED_ON_THE_EACH_BINDING``), on a cycle through the
   list's source that a first context starts. The list step says what is
   new (``DEC_ROUNDS_END_ON_AN_EMPTY_LIST``); each round gives every part's
   output so far; what reads the rounds from off their cycle is given the
   last output of what it reads once they have ended
   (``DEC_ROUNDS_READ_ONCE_ENDED``). Rounds off such a cycle, and two on
   one, are refused before the run.

.. feat_arch:: Rounds are read with the binding, found by the clock and run by the scheduler
   :id: ARCH_ROUNDS
   :realises: FEAT_ROUNDS_UNTIL_NOTHING_NEW
   :uses: COMP_TOPOLOGY_READER, COMP_TOPOLOGY_WRITER, COMP_WIRING_VALIDATOR, COMP_RUN_SCHEDULER
   :statement: Agconflo shall allocate running a list in rounds to the topology reader, the topology writer, the wiring validator and the run scheduler.

   - The topology reader and writer read and write ``rounds`` beside
     ``each``.
   - The wiring validator refuses rounds off a cycle through the list's
     source that a first context starts, and two on one cycle.
   - The run scheduler ends the rounds, gathers every part so far, and holds
     what reads them from off their cycle until they have ended.

   The run, its record and the script host need nothing more: a round's
   activations and gatherings are any run's
   (``DEC_ROUNDS_KEPT_BY_THE_RECORD_AS_IT_IS``).

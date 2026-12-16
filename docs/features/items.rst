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
   :statement: If an instance takes more than one input part by part or takes part by part what is not a node's output or is a router's instance taking an input part by part, then Agconflo shall reject that workflow.

   ``DEC_EACH_ONCE_OF_A_NODE_OUTPUT``. Each of these, left to run, does
   something nobody wrote: a second input taken part by part is given whole
   (``EVD_TWO_EACH_SILENTLY_WRONG``), a first context is a text with no part,
   and a router running once per part would take a branch per part.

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
   (``DEC_EACH_ONCE_OF_A_NODE_OUTPUT``), and the defect carries the instance,
   and the parameter where one binding is at fault, as values. A run of the
   workflow is refused as for any wiring defect, and ``agconflo check`` names
   it.

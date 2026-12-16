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

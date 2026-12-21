========================
Contexts many steps read
========================

A context many steps of a workflow read without a wire drawn to each
(``STKH_CONTEXT_READ_BY_MANY``). A node type names the context types it reads
so, its globals; a run has one context of each, made by the instance the
workflow names for it or given to the run as an argument.

.. feat_req:: Each step reading a global is given the run's one context of it
   :id: FEAT_GLOBAL_GIVEN_TO_ITS_READERS
   :derived_from: STKH_CONTEXT_READ_BY_MANY
   :ears_pattern: event
   :verification_method: test
   :statement: When a step reading a global context runs, Agconflo shall give it the one context of that type its run has, made by the instance the workflow names for it or given to the run as an argument.

   Written ``globals = ["issue"]`` in the node type and ``[globals]`` with
   ``issue = "read_issue"`` at the top of the workflow document
   (``DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT``). Every pass of a loop,
   round and part of a list is given the same one
   (``DEC_GLOBAL_ONE_CONTEXT_A_RUN``), once it is there
   (``DEC_GLOBAL_WAITED_FOR``), as an input named by its type
   (``DEC_GLOBAL_GIVEN_AS_AN_INPUT``).

.. feat_req:: A global some step would read without one context of it is refused before anything runs
   :id: FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :derived_from: STKH_CONTEXT_READ_BY_MANY
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a workflow or the arguments of its run leave a global a step reads with no context or with more than one, then Agconflo shall refuse to run any step, naming that global and the step or argument at fault.

   Each was silent before: the step ran without it
   (``EVD_GLOBAL_READ_AS_NOTHING``).

.. feat_req:: An invoked workflow is handed the globals it needs from the run invoking it
   :id: FEAT_GLOBAL_HANDED_ON
   :derived_from: STKH_CONTEXT_READ_BY_MANY
   :ears_pattern: event
   :verification_method: test
   :statement: When a run invokes a workflow whose steps read a global that workflow does not supply, Agconflo shall give the invoked run the text of its own context of that global.

   Through any depth, and written at no level
   (``DEC_GLOBAL_HANDED_ON_BY_THE_INVOKING_RUN``): a step two workflows deep
   reads the text the first one's step made, or its caller gave. A workflow
   supplying the type itself uses its own.

.. feat_arch:: Globals are read with the workflow and checked by the validator
   :id: ARCH_GLOBALS
   :realises: FEAT_GLOBAL_GIVEN_TO_ITS_READERS, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :uses: COMP_TOPOLOGY_READER, COMP_TOPOLOGY_WRITER, COMP_WIRING_VALIDATOR
   :statement: Agconflo shall allocate supplying global contexts to the topology reader and writer and the wiring validator.

   - The topology reader and writer read and write ``[globals]``.
   - The wiring validator refuses an instance that cannot supply the global
     it is named for.

.. feat_arch:: Globals are given to a run's steps by the scheduler and the run
   :id: ARCH_GLOBALS_GIVEN
   :realises: FEAT_GLOBAL_GIVEN_TO_ITS_READERS, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :uses: COMP_RUN_SCHEDULER, COMP_WORKFLOW_RUN, COMP_RUN_RECORD
   :statement: Agconflo shall allocate giving global contexts to the run scheduler, the workflow run and the run record.

   - The run scheduler offers a reader once its globals are there, and gives
     them to it.
   - The workflow run refuses to start without each global nothing supplies,
     and gives a called step those its own node type reads.
   - The run record holds those a run was given.

   A script reads one as it reads any input (``CREQ_HOST_RUNS_THE_SCRIPT``).

.. feat_arch:: Globals are handed on to invoked workflows by the project reader and the runner
   :id: ARCH_GLOBALS_HANDED_ON
   :realises: FEAT_GLOBAL_HANDED_ON, FEAT_GLOBAL_GIVEN_TO_ITS_READERS, FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :uses: COMP_PROJECT_READER, COMP_RUNNER
   :statement: Agconflo shall allocate handing globals on to invoked workflows and taking those given to a run to the project reader and the runner.

   - The project reader adds what an invoked workflow needs to what the node
     type invoking it reads, and refuses one listing what it does not need.
   - The runner makes each global given as a text a context, gives an invoked
     run those it needs, and refuses a tool not handed one its node type
     reads.

   The scheduler and the run meet an invoking node type as any other reader
   (``ARCH_GLOBALS_GIVEN``).

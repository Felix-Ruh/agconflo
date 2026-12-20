===============================
A workflow ending in named ways
===============================

A workflow ending in one of several ways it names, the run saying which
(``STKH_WORKFLOW_ENDS_IN_NAMED_WAYS``). Each ending is a name and the instance
whose output ends a run there; a workflow names its endings in place of its one
output.

.. feat_req:: A run ends at the first of its workflow's endings made, named
   :id: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :derived_from: STKH_WORKFLOW_ENDS_IN_NAMED_WAYS
   :ears_pattern: event
   :verification_method: test
   :statement: When an instance one of a workflow's endings names makes its output, Agconflo shall end the run at that ending, its output the run's result and the ending named with it.

   Written ``endings = { committed = "push", not_shown = "report" }`` in place
   of ``output`` (``DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW``). The first ending
   made ends the run, whatever has not run (``DEC_RUN_ENDS_AT_A_NAMED_ENDING``);
   the result stands alone on standard output, the ending named on standard
   error and in the record (``DEC_ENDING_NAMED_BESIDE_THE_RESULT``). An ending
   naming nothing, a router, or an instance another names, and an output beside
   endings, are refused before the run.

.. feat_arch:: Endings are read with the workflow, checked by the validator and reached by the run
   :id: ARCH_ENDINGS
   :realises: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :uses: COMP_TOPOLOGY_READER, COMP_TOPOLOGY_WRITER, COMP_WIRING_VALIDATOR, COMP_WORKFLOW_RUN, COMP_RUN_RECORD, COMP_COMMAND_LINE
   :statement: Agconflo shall allocate ending a run at a named ending to the topology reader and writer, the wiring validator, the workflow run, the run record and the command line.

   - The topology reader and writer read and write ``endings``.
   - The wiring validator refuses an ending that cannot end a run.
   - The workflow run ends at the first ending made.
   - The run record names the ending reached, and the command line tells it.

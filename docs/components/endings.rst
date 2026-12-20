=============================================
Components of a workflow ending in named ways
=============================================

What each component does for a workflow ending in one of several named ways
(``ARCH_ENDINGS``).

.. comp_req:: A workflow's endings are read in place of its output
   :id: CREQ_READER_READS_ENDINGS
   :derived_from: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a workflow document holds endings, Topology reader shall read each ending's name and the instance it names in the order written and refuse the document where it names an output too.

   Each ending keys its name to the instance's name, or to a table of
   ``from`` and ``label``. Any other value, a table without ``from`` or with
   another key, and ``output`` beside ``endings`` are refused where written.

   Failure modes:

   - **Endings read beside an output**, a run then ending at the output and
     never at an ending.
   - **The key passed over**, the workflow read as designating no output.

.. comp_req:: A workflow's endings are written back in place of its output
   :id: CREQ_WRITER_WRITES_ENDINGS
   :derived_from: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :allocated_to: COMP_TOPOLOGY_WRITER
   :ears_pattern: event
   :statement: When Topology writer writes a definition, Topology writer shall write its endings as written where unchanged and anew where changed, remove them where none are left and refuse an output beside them.

   Failure modes:

   - **Endings dropped as a definition is written**, its workflow then
     refused for designating no output.
   - **A document written that its reader refuses**, an output beside
     endings.

.. comp_req:: An ending that cannot end a run is a defect
   :id: CREQ_VALIDATOR_ENDINGS_RESOLVE
   :derived_from: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If an ending names no instance or a router or an instance another ending names or a definition designates an output beside its endings, then Wiring validator shall report a defect naming that ending or definition.

   Every such ending is reported at once, in the order the definition names
   them. A failure declared on an ending's instance is refused as on the
   output's (``CREQ_VALIDATOR_PASS_FAILURE_FITS``).

   Failure modes:

   - **An ending naming nothing let through**, a run that can never end
     there.
   - **Two endings on one instance**, a run reaching it unable to say which.

.. comp_req:: A run ends at the first of its workflow's endings made
   :id: CREQ_RUN_ENDS_AT_AN_ENDING
   :derived_from: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When the instance one of a workflow's endings names has produced its output, Workflow run shall end that run at that ending with that output before offering another activation.

   ``DEC_RUN_ENDS_AT_A_NAMED_ENDING``. A completion, as one at the designated
   output is (``DEC_RUN_ENDS_ONE_WAY``).

   Failure modes:

   - **The run going on past an ending made**, a step after it run.
   - **The ending reached named otherwise**, by the order the workflow names
     them rather than by what was made.

.. comp_req:: The record names the ending its run reached
   :id: CREQ_RECORD_NAMES_THE_ENDING
   :derived_from: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: event
   :statement: When a run's record is written after the run ended at one of its workflow's endings, Run record shall name that ending at the record's top.

   At record version 14 (``DEC_ENDING_NAMED_BESIDE_THE_RESULT``). Where a
   launcher reads the ending. A resume ends where its events end it and
   writes the ending it reached.

   Failure modes:

   - **Named before the run ended**, a launcher taking a run under way for
     one ended.
   - **A stale ending kept on resume**, where the workflow renamed it.

.. comp_req:: The command line tells the ending beside the result
   :id: CREQ_COMMAND_TELLS_THE_ENDING
   :derived_from: FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: event
   :statement: When a run ends at one of its workflow's endings, Command line shall print its result alone on standard output, name the ending on standard error and exit as for a completed run.

   ``DEC_ENDING_NAMED_BESIDE_THE_RESULT``.

   Failure modes:

   - **The ending printed on standard output**, a script reading the result
     given the ending's name with it.

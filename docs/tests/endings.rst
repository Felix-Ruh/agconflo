===========================================
A workflow ending in named ways: test cases
===========================================

How each requirement of ``features/endings`` and ``components/endings`` is
checked.

.. test_case:: A workflow's endings are read in place of its output
   :id: TEST_READER_ENDINGS_READ
   :verifies: CREQ_READER_READS_ENDINGS
   :test_kind: error_path
   :coverage: full

   ``endings`` written inline and as a table of its own, one ending by name
   and one as a table of ``from`` and ``label``: each read in the order
   written, the label kept and no output designated; a document with
   ``output`` alone has no endings. ``output`` beside ``endings`` is refused at
   ``output``, the message read as a sentence; an ending of another kind, a
   table without ``from`` or with another key, and ``endings`` not a table are
   each refused where written.

   Catches: endings read beside an output; the key passed over; an ending's
   table taking keys nothing reads.

.. test_case:: A workflow's endings are written back, anew where changed, and never beside an output
   :id: TEST_WRITER_ENDINGS_WRITTEN
   :verifies: CREQ_WRITER_WRITES_ENDINGS
   :test_kind: positive
   :coverage: full

   A document whose endings are a table of their own, with a comment, is
   written back byte for byte. One taken out and the labelled one renamed are
   written anew, the label kept, and read back as the definition (the label
   kept since the review of ``PR_160`` found no test failing without it);
   none left and an output in their place,
   the key goes and ``output`` is written. An output beside endings is refused
   as one unwritable shape, the document left as it was.

   Catches: endings dropped or written as the definition no longer holds
   them; a document written that its reader refuses.

.. test_case:: An ending that cannot end a run is a defect
   :id: TEST_WIRING_ENDINGS_CHECKED
   :verifies: CREQ_VALIDATOR_ENDINGS_RESOLVE, CREQ_VALIDATOR_ONE_OUTPUT
   :test_kind: error_path
   :coverage: full

   Two endings on a router's two branches report nothing, nor does one output
   alone. Neither an output nor endings is the signature defect, saying both
   are missing. An output beside endings is one defect; an ending naming
   nothing, one naming a router and two naming one instance are reported at
   once in the order named, each read as a sentence. A failure declared on an
   ending's instance is refused as on the output's.

   Catches: a workflow with endings refused for designating no output; an
   ending no run could end at let through.

.. test_case:: A run ends at the ending its route reaches, and names it
   :id: TEST_RUN_RUNS_END_AT_THEIR_ENDINGS
   :verifies: CREQ_RUN_ENDS_AT_AN_ENDING, CREQ_RECORD_NAMES_THE_ENDING, FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :test_kind: positive
   :coverage: full

   A router sends its input to ``done`` or ``early``, each an ending, and
   ``after`` reads ``done``. Each route ends the run at its ending with that
   instance's output before ``after`` runs, in the document's order and
   reversed; the last record names the ending at its top, and no record
   before it does.

   Catches: the run going on past an ending made; the ending named by the
   order written rather than by what was made; a record naming an ending
   before the run ended.

.. test_case:: A run ended at an ending resumes to the same ending
   :id: TEST_RUN_RUNS_AT_THEIR_ENDINGS_RESUMED
   :verifies: CREQ_RECORD_NAMES_THE_ENDING, CREQ_RUN_ENDS_AT_AN_ENDING
   :test_kind: positive
   :coverage: partial

   Every record of a run ending at ``early`` resumes to what the run did
   next, and the finished one ends there again. A finished record naming
   another ending at its top resumes to the one its events reach, and the
   record written after it names that one.

   Catches: the ending taken from the record's top rather than from what
   was made; a stale ending written again.

.. test_case:: The command line prints the result alone and tells the ending
   :id: TEST_COMMAND_ENDINGS_TOLD
   :verifies: CREQ_COMMAND_TELLS_THE_ENDING, CREQ_RECORD_NAMES_THE_ENDING, FEAT_RUN_ENDS_AT_A_NAMED_ENDING, CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION
   :test_kind: positive
   :coverage: full

   With ``agconflo run`` and scripts alone, a router sending its argument to
   one of two endings, one labelled: each run exits 0 with that ending's
   output alone on standard output, says on standard error that the run
   ended there, and its record names the ending at its top; a resume of the
   finished record gives the same. Invoked by a workflow whose node type
   gives back the endings' type it checks, and of another type ``check``
   exits 4. A workflow with one output prints no ending, and its record names
   none.

   Catches: the ending printed on standard output with the result; a
   workflow with endings ended as quiescent; a record a launcher cannot read
   the ending from.

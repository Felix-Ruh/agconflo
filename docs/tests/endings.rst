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
   gives back the endings' type and declares them, passing both on, it
   checks; of another type, or declaring none, ``check`` exits 4 naming the
   mismatch. A workflow with one output prints no ending, and its record
   names none.

   Catches: the ending printed on standard output with the result; a
   workflow with endings ended as quiescent; a record a launcher cannot read
   the ending from.

.. test_case:: A node type's endings and the ending a binding takes are read
   :id: TEST_READER_NODE_ENDINGS_READ
   :verifies: CREQ_READER_READS_NODE_ENDINGS, CREQ_READER_READS_ENDINGS
   :test_kind: error_path
   :coverage: full

   A node type's endings in the order written, none without the key; a
   binding's table, an ``either`` source and a workflow's ending each naming
   an ending, the binding then needing no ``input``. Endings on a router's
   type and one named twice are refused at the key, an ``endings`` not an
   array as a wrong type, and an ending beside a router's ``input`` at the
   ending, each message read as a sentence.

   Catches: the ending passed over in any of the three places; endings on a
   router read; an ending beside an input kept.

.. test_case:: The ending a binding takes is written back, and never beside an input or a failure
   :id: TEST_WRITER_NODE_ENDINGS_WRITTEN
   :verifies: CREQ_WRITER_WRITES_NODE_ENDINGS
   :test_kind: positive
   :coverage: full

   A binding, an alternative and a workflow's ending each naming an ending
   are written back byte for byte, then each changed and written anew, read
   back as the definition; the binding's ending taken out, it is written as
   its source's name alone. An ending beside an input, and an alternative's
   beside a failure, are refused as two unwritable shapes, the document left
   as it was.

   Catches: an ending dropped or written as the definition no longer holds
   it; a document written that its reader refuses or reads otherwise.

.. test_case:: An ending no run could take is a defect
   :id: TEST_WIRING_NODE_ENDINGS_CHECKED
   :verifies: CREQ_VALIDATOR_NODE_ENDINGS_TAKEN, CREQ_VALIDATOR_ENDINGS_RESOLVE, CREQ_VALIDATOR_PASS_FAILURE_FITS
   :test_kind: error_path
   :coverage: full

   A step ending at ``pass`` or ``fail``, ``pass`` taken by a binding and
   ``fail`` passed on as the workflow's ending, reports nothing, nor do two
   workflow endings passing on its two endings. A binding by name, one naming
   an ending not declared, a workflow's ending passing on none or one not
   declared, and an ending taken where none is declared are each a defect,
   with the ending left untaken beside it, read as sentences. Two workflow
   endings passing on one ending are the endings on one instance; the step
   designated the output is one defect, its endings not reported untaken; a
   failure declared beside endings is refused. An ending named of a router
   is the router's one defect; alternatives beneath a router, one an ending
   of a step on its branch, name the ending they leave uncovered.

   Catches: a binding by name of an instance with endings let through; an
   ending nothing takes; the output an instance with endings; two endings
   passing on two endings of one instance refused; a router's fault
   reported twice; an uncovered ending named by nothing.

.. test_case:: Readers take the ending reached, and an ending passed on ends the run there
   :id: TEST_RUN_READERS_TAKE_THE_ENDING_REACHED
   :verifies: CREQ_SCHEDULER_GIVES_THE_ENDING_TAKEN, CREQ_RUN_ENDS_AT_AN_ENDING, CREQ_RECORD_HOLDS_THE_ENDING_REACHED, FEAT_NODE_ENDS_IN_NAMED_WAYS, FEAT_RUN_ENDS_AT_A_NAMED_ENDING
   :test_kind: positive
   :coverage: full

   ``check`` ends at ``pass`` or ``fail``; ``ok`` takes ``pass``, ``bad``
   takes ``fail``, and the workflow ends at ``fine`` with ``ok``'s output or
   at ``broken`` where ``check`` failed, passed on. At ``pass`` ``ok`` runs
   and the run ends at ``fine``, the record holding the ending; at ``fail``
   it ends at ``broken`` with ``check``'s output, ``bad`` never run; both in
   the document's order and reversed. Two workflow endings passing on each
   of ``check``'s end the run at the one ``check`` reached.

   Catches: a reader of one ending run on another's pass; an ending passed
   on made on any ending of its instance; the ending left out of the record.

.. test_case:: An output reported with no ending or one not declared is refused
   :id: TEST_RUN_AN_ENDING_REPORTED_UNFIT_IS_REFUSED
   :verifies: CREQ_RUN_TAKES_THE_ENDING_REACHED
   :test_kind: error_path
   :coverage: full

   An ending reported for a step whose node type declares none, and for a
   step with endings an output reported with none or with one not declared,
   are each refused, the message read as a sentence, and the step offered
   again.

   Catches: an output without its ending taken; an ending its node type
   lacks taken.

.. test_case:: A part ending elsewhere stops its list, and the run resumes alike
   :id: TEST_RUN_A_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST
   :verifies: CREQ_SCHEDULER_PART_ENDING_ELSEWHERE, CREQ_RECORD_HOLDS_THE_ENDING_REACHED, FEAT_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST
   :test_kind: positive
   :coverage: full

   ``judge`` takes ``a b c`` part by part, each ending at ``fixed`` or
   ``code_wrong``. Every part at ``fixed``: gathered, and ``next`` given
   them all. ``b`` at ``code_wrong``: ``c`` never run, nothing gathered,
   ``wrong`` given what ``b`` made, and the run ends there; every record of
   that run resumes to what it did next.

   Catches: a later part run; the parts before it gathered; a resume taking
   the part ending elsewhere for one gathered.

.. test_case:: A loop through a step's ending goes round until it ends otherwise
   :id: TEST_RUN_A_LOOP_THROUGH_AN_ENDING_GOES_ROUND
   :verifies: CREQ_SCHEDULER_GIVES_THE_ENDING_TAKEN
   :test_kind: positive
   :coverage: full

   ``judge`` ends at ``again``, which ``work`` takes and ``judge`` reads
   back, or at ``done``, which the output takes: ``work`` runs on the passes
   ``judge`` ended at ``again`` alone, twice, and the output once.

   Catches: a loop through such a step taken as a cycle no router is on, its
   readers given its output on every pass.

.. test_case:: A script returns its ending after its output
   :id: TEST_SCRIPTED_ENDINGS_RETURNED_BY_SCRIPTS
   :verifies: CREQ_HOST_TAKES_THE_ENDING_RETURNED, CREQ_HOST_ONE_CONTEXT, FEAT_BEHAVIOUR_ONE_CONTEXT
   :test_kind: error_path
   :coverage: full

   ``judge`` ends at ``pass`` or ``fail`` as its script returns after its
   output: at ``pass`` the run ends at ``fine`` through ``ok``, the record
   holding the ending; at ``fail`` at ``broken``, passed on. A script
   returning no ending, a number in its place, or one its node type lacks
   fails the step, each failure read as a sentence; a script of a node type
   without endings returning one fails as two values, as before.

   Catches: the name dropped; a second value taken without a word; an
   ending the node type lacks taken.

.. test_case:: A step performed elsewhere takes the ending it came out at
   :id: TEST_SCRIPTED_ENDINGS_SETTLED_ELSEWHERE
   :verifies: CREQ_RUNNER_PASSES_THE_INVOKED_ENDING
   :test_kind: error_path
   :coverage: partial

   ``judge`` settled as come out at ``pass`` ends the run at ``fine``, at
   ``fail`` at ``broken``; come out at no ending, or at one its node type
   lacks, the step fails, saying so.

   Catches: the ending dropped where the step is settled.

.. test_case:: An invoked run's ending is its step's
   :id: TEST_RUNNER_INVOKED_ENDING_PASSED_ON
   :verifies: CREQ_RUNNER_PASSES_THE_INVOKED_ENDING, FEAT_NODE_ENDS_IN_NAMED_WAYS
   :test_kind: positive
   :coverage: full

   A workflow invokes one ending at ``done`` or ``early``, its node type
   declaring both, and ``check`` finds nothing. At ``done`` ``after`` is
   given what it made and the run ends at ``fine``; at ``early`` it ends at
   ``stopped``, the ending passed on; each record names the run's ending at
   its top and holds the step's beside its output.

   Catches: the invoked run's ending dropped or taken for the invoking
   run's own.

.. test_case:: A person's step with endings is refused
   :id: TEST_PROJECT_PERSON_WITH_ENDINGS_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_PERSON_ENDINGS
   :test_kind: error_path
   :coverage: full

   A node type a person performs declaring endings is refused at the
   manifest's line naming the person, read as a sentence; the same without
   endings is read.

   Catches: the step read, every answer then refused for reaching no ending.

.. test_case:: A list invoked part by part stops at a part ending elsewhere, through the binary
   :id: TEST_COMMAND_NODE_ENDINGS_RUN_THROUGH_THE_BINARY
   :verifies: CREQ_COMMAND_PRINTS_STRUCTURE, CREQ_RUNNER_PASSES_THE_INVOKED_ENDING, CREQ_COMMAND_TELLS_THE_ENDING, FEAT_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST, FEAT_NODE_ENDS_IN_NAMED_WAYS
   :test_kind: positive
   :coverage: full

   The shape ``EVD_INVOKED_ENDING_EARLY_FAILS`` measured failing: ``run``
   invokes a workflow ending at ``done`` or, for "stop", at ``early``, once
   for each word. ``check --structure`` prints the workflow's endings with
   the one passed on, the node type's endings, the ending a binding takes
   and the invoked workflow's endings. With ``agconflo run``, "go go go" is
   gathered and ends at ``all_done``; "go stop go" stops at "stop", two runs
   invoked and the third word never, and ends at ``stopped`` with what it
   made; each record names its ending, and each resumes alike.

   Catches: a later part run past one ending elsewhere; the invoked run's
   ending dropped; an ending left out of the printout.

.. test_case:: A list is asked for only at the ending its reader takes
   :id: TEST_RUN_A_LIST_IS_ASKED_OF_THE_ENDING_ITS_READER_TAKES
   :verifies: CREQ_RUN_REFUSES_NOT_A_LIST, FEAT_EACH_NOT_A_LIST_REFUSED
   :test_kind: error_path
   :coverage: partial

   ``judge`` ends at ``none`` or ``found``, and ``fix`` takes ``found`` part
   by part. A text at ``none`` is taken and given to that ending's reader; a
   text at ``found`` is refused as no list, naming both, the activation
   outstanding until a list comes, whose first part ``fix`` is given. A text
   made at the ending that stops a list is refused where that ending's reader
   takes it part by part, and one gathered with the others is not.

   Catches: a text refused for a reader of another ending, the shape of
   ``EVD_TEXT_REFUSED_FOR_ANOTHER_ENDINGS_READER``; the part that stopped a
   list taken as a list of nothing.

.. test_case:: The ending an order is kept on is read
   :id: TEST_READER_ORDER_ENDING_READ
   :verifies: CREQ_READER_READS_ORDER_ENDING, CREQ_READER_READS_AFTER
   :test_kind: error_path
   :coverage: full

   An entry of ``after`` with an ending, one with an ending and a label, and
   a name, which has neither. An ending of another kind and one without
   ``from`` are refused where written, each message read as a sentence.

   Catches: the ending passed over; a table naming no instance read.

.. test_case:: The ending an order is kept on is written back
   :id: TEST_WRITER_ORDER_ENDING_WRITTEN
   :verifies: CREQ_WRITER_WRITES_ORDER_ENDING, CREQ_WRITER_WRITES_AFTER
   :test_kind: positive
   :coverage: full

   An order with an ending, its keys in another order and quoted otherwise
   than the writer would, is written back byte for byte; another ending, one
   beside a label and none are written anew and read back as the definition,
   the last as the instance's name.

   Catches: the ending dropped, or written as the definition no longer holds
   it.

.. test_case:: An order after an ending not declared is a defect, and one after an ending takes it
   :id: TEST_WIRING_ORDER_ENDINGS_CHECKED
   :verifies: CREQ_VALIDATOR_ORDER_ENDING_DECLARED, CREQ_VALIDATOR_NODE_ENDINGS_TAKEN, CREQ_VALIDATOR_ORDERS_PAIRED, CREQ_VALIDATOR_ORDER_ONCE
   :test_kind: error_path
   :coverage: full

   ``judge`` ends at ``none``, which an order alone takes, or at ``failed``,
   which a binding does: no defect. With the order naming ``judge`` alone,
   ``none`` is taken by nothing. An ending not declared, one of a node
   declaring none and one of a router are each a defect; an instance not
   carried is that defect alone; two orders after ``judge`` at two endings
   name it twice; an order after one ending beside an input of the other
   share no pass, both named. Each read as a sentence.

   Catches: an ending an order takes called untaken; an order no run could
   keep let through; a router's branch taken for an ending.

.. test_case:: An order after an ending is kept where that ending was reached and never where not
   :id: TEST_RUN_ORDERED_AFTER_AN_ENDING
   :verifies: FEAT_ORDER_AFTER_AN_ENDING, CREQ_SCHEDULER_KEEPS_ORDERS_AT_ENDINGS
   :test_kind: positive
   :coverage: full

   ``next`` comes after ``judge`` at ``none``, ``tidy`` after ``judge``
   alone, and ``fix`` takes ``failed``. ``judge`` ending at ``none``:
   ``next`` and ``tidy`` run; at ``failed``: ``fix`` and ``tidy``, ``next``
   never. In the document's order and reversed, and each record of each run,
   resumed and driven on, ends with the very record the run ended with.

   Catches: an order after an ending kept at another; one naming the
   instance alone kept at one ending only.

.. test_case:: An order after an ending is kept pass by pass round a loop
   :id: TEST_RUN_ORDERED_AFTER_AN_ENDING_PASS_BY_PASS
   :verifies: CREQ_SCHEDULER_KEEPS_ORDERS_AT_ENDINGS
   :test_kind: positive
   :coverage: full

   ``judge`` ends at ``again`` twice, then at ``done``; ``log``, written first
   and after ``again``, runs once after each of the first two passes and not
   after the third. So too where an order after ``again`` is all that leads
   round the loop. Each record resumes alike.

   Catches: the order kept by another pass, or by the loop's last.

.. test_case:: An order after an ending of a list waits for the list
   :id: TEST_RUN_ORDERED_AFTER_AN_ENDING_OF_A_LIST
   :verifies: CREQ_SCHEDULER_KEEPS_ORDERS_AT_ENDINGS, CREQ_SCHEDULER_WAITS_FOR_ORDERS
   :test_kind: positive
   :coverage: full

   ``judge`` takes a list part by part. Every part at ``fixed``: ``next``,
   after that ending, runs once the list is gathered; a part at
   ``code_wrong``: ``wrong``, after that one, runs and ``next`` does not.
   Each record resumes alike.

   Catches: the order kept by the first part.

.. test_case:: A step ordered after one ending of another runs only there, through the binary
   :id: TEST_COMMAND_AN_ORDER_AFTER_AN_ENDING_THROUGH_THE_BINARY
   :verifies: FEAT_ORDER_AFTER_AN_ENDING, CREQ_COMMAND_PRINTS_STRUCTURE, CREQ_VALIDATOR_ORDER_ENDING_DECLARED
   :test_kind: positive
   :coverage: full

   ``tests`` ends as it is told, ``review`` comes after ``none_failed`` and
   ``fix`` takes ``failed``. ``check --structure`` prints the order's ending.
   ``agconflo run`` runs ``review`` where none failed and ``fix`` where one
   did, never both, as the record says. An order after an ending not
   declared: ``check`` exits 4 naming both nodes and the ending.

   Catches: the ending left out of the printout; the order kept on both.

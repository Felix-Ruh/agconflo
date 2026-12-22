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
   an ending, the binding then needing no ``input``; an input with an ending
   beside it, of a binding with a first context and of an ``either`` source,
   each with both. Endings on a router's
   type and one named twice are refused at the key, and an ``endings`` not an
   array as a wrong type, each message read as a sentence.

   Catches: the ending passed over in any of the places it stands; endings on a
   router read.

.. test_case:: The ending a binding takes is written back, and never beside a failure
   :id: TEST_WRITER_NODE_ENDINGS_WRITTEN
   :verifies: CREQ_WRITER_WRITES_NODE_ENDINGS
   :test_kind: positive
   :coverage: full

   A binding, an alternative and a workflow's ending each naming an ending
   are written back byte for byte, then each changed and written anew, read
   back as the definition; the binding's ending taken out, it is written as
   its source's name alone. An ending beside an input, of a binding and of an
   alternative, is written with it and read back. An alternative's beside a
   failure is refused as an unwritable shape, the document left as it was.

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

.. test_case:: The branch a workflow ends on is read with its input
   :id: TEST_READER_ENDING_BRANCH_READ
   :verifies: CREQ_READER_READS_ENDING_BRANCH, CREQ_READER_READS_ENDINGS
   :test_kind: error_path
   :coverage: full

   An ending on a branch with its input, alone and labelled, beside one
   passed on and one by name, which have no branch. A branch without its
   input, an input of another kind and an ending
   passed on beside a branch are each refused where written, read as a
   sentence.

   Catches: half an ending read; an ending passed on beside a branch kept.

.. test_case:: The branch a workflow ends on is written back with its input
   :id: TEST_WRITER_ENDING_BRANCH_WRITTEN
   :verifies: CREQ_WRITER_WRITES_ENDING_BRANCH
   :test_kind: positive
   :coverage: full

   An ending on a branch, its keys in another order than the writer's and a
   comment beside it, is written back byte for byte; on another branch, with
   another input and a label, it is written anew and read back as the
   definition. Beside an ending passed on it is refused, the document left as
   it was.

   Catches: the branch dropped; a document written that its reader refuses.

.. test_case:: An ending on a branch no run could end on is a defect
   :id: TEST_WIRING_ENDING_BRANCHES_CHECKED
   :verifies: CREQ_VALIDATOR_ENDING_BRANCH_FITS, CREQ_VALIDATOR_BRANCH_NAMES_APART, CREQ_VALIDATOR_ENDINGS_RESOLVE, CREQ_VALIDATOR_BRANCHES
   :test_kind: error_path
   :coverage: full

   A router stopping, skipping or going on: ended on one of the two branches
   naming none, and on both, no defect; on neither, the two repeat one
   another. A branch not declared, one naming an instance, an input not
   declared and a branch of what is no router are each one defect saying
   which. Two endings on one branch with one input are one defect naming
   both. A branch naming none called as an instance another names is refused
   where the workflow ends on a branch of that router, and not where it does
   not. Each read as a sentence.

   Catches: a misspelt branch let through; two branches told apart by name
   refused as one; a workflow that ran refused for a branch's name.

.. test_case:: A run ends on the branch its router takes, with the input named
   :id: TEST_RUN_A_RUN_ENDS_ON_A_BRANCH
   :verifies: FEAT_RUN_ENDS_ON_A_BRANCH, CREQ_RUN_ENDS_ON_A_BRANCH, CREQ_RECORD_NAMES_THE_ENDING
   :test_kind: positive
   :coverage: full

   ``ask`` is given ``q`` and ``failed``, and the workflow ends on ``stop``
   with ``failed``. On ``stop`` the run ends there with the very context
   ``ask`` was given, its record naming the ending; on ``on`` it goes on and
   ends elsewhere; on ``skip``, which names nothing either, nothing more runs
   and it is no ending. Each record of each run, resumed and driven on, ends
   with the very record the run ended with.

   Catches: the run ended on another branch naming nothing; the result the
   other input or a new context.

.. test_case:: A loop's router ends the run with what it was given on that pass
   :id: TEST_RUN_A_LOOP_ENDS_ON_A_BRANCH
   :verifies: CREQ_RUN_ENDS_ON_A_BRANCH
   :test_kind: positive
   :coverage: partial

   ``ask`` sends ``work`` round twice, then stops: the result is what ``work``
   made on the third pass. Each record resumes alike.

   Catches: the input of an earlier pass given back.

.. test_case:: A branch is taken by its name, and nothing named takes the one naming none
   :id: TEST_RUN_A_BRANCH_IS_TAKEN_BY_ITS_NAME
   :verifies: FEAT_BRANCH_TAKEN_BY_NAME, CREQ_RUN_TAKES_A_BRANCH_BY_NAME, CREQ_RUN_REFUSES_UNDECLARED_BRANCH
   :test_kind: error_path
   :coverage: full

   A branch named with nothing outstanding, for a node that does not route
   and with a name not declared are each refused, and so is no name where two
   branches name nothing, the branches listed, the step outstanding and
   counted once. A branch naming an instance, taken by its name, is recorded
   as that instance's route. Where one branch names nothing, naming nothing
   takes it, its record that of its name given.

   Catches: a misspelt branch taken as nowhere; the first of two branches
   taken where nothing was named.

.. test_case:: The branch taken is recorded where it names no instance, and held to on resume
   :id: TEST_RECORD_BRANCH_RECORDED_AND_RESUMED
   :verifies: CREQ_RECORD_HOLDS_THE_BRANCH, CREQ_RECORD_REFUSES_DIVERGENCE, CREQ_RECORD_REFUSES_UNREADABLE
   :test_kind: error_path
   :coverage: full

   A route taking ``skip`` holds the branch beside a route of none, and
   resumes to the same record. The branch renamed to one not declared, to one
   naming an instance or taken out is refused at the router's report, saying
   why; a route to nowhere resumes where no branch names none, and is refused
   where one does now. A branch beside a route of instances, or a number for
   one, is no record's.

   Catches: a resume taking another branch than the run did, or ending where
   it went on.

.. test_case:: A router's script names a branch with a string
   :id: TEST_HOST_ROUTE_BY_BRANCH
   :verifies: CREQ_HOST_ROUTE_BY_BRANCH, CREQ_RUN_TAKES_A_BRANCH_BY_NAME
   :test_kind: error_path
   :coverage: full

   ``host.route('both')`` runs both instances of that branch, recorded as
   their route. A string that is no branch fails the step naming the branches;
   a branch's name in a table is no instance's; a number, nothing and a
   context are each refused saying what may be given.

   Catches: a name in a table taken for a branch; nothing given taken as
   nowhere.

.. test_case:: A person's one name is a branch's where it is no instance's
   :id: TEST_SCRIPTED_PERSON_NAMES_A_BRANCH
   :verifies: CREQ_HOST_TAKES_PERSON_BRANCH, CREQ_HOST_REFUSES_BAD_PERSON_ROUTE
   :test_kind: error_path
   :coverage: full

   The review loop's router answered with ``again`` hands over the very
   records it does answered with ``drafter``, and with ``done`` it ends. Two
   branches' names, and a name that is neither, are refused as instances no
   edge enters, nothing run.

   Catches: a misspelt name refused as a branch's; two names taken as one.

.. test_case:: An ending on a branch gives back its input's type
   :id: TEST_PROJECT_AN_ENDING_ON_A_BRANCH_GIVES_BACK_ITS_INPUT
   :verifies: CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION
   :test_kind: error_path
   :coverage: partial

   A workflow ending on a branch with a ``note`` is invoked by a node type
   giving back a ``note``, and read; by one giving back a ``verdict`` it is
   refused, naming both.

   Catches: the step given back a context of a type it does not declare,
   found only once the run ended there.

.. test_case:: A person ends a run on a branch, asked, answering or by default, through the binary
   :id: TEST_COMMAND_A_WORKFLOW_ENDS_ON_A_BRANCH_A_PERSON_TAKES
   :verifies: FEAT_RUN_ENDS_ON_A_BRANCH, FEAT_BRANCH_TAKEN_BY_NAME, CREQ_RUNNER_TELLS_BRANCHES_NAMING_NONE, CREQ_RUNNER_TAKES_A_DEFAULT_BY_NAME, CREQ_HOST_TAKES_PERSON_BRANCH, CREQ_COMMAND_PRINTS_STRUCTURE
   :test_kind: positive
   :coverage: full

   ``check --structure`` prints each ending's branch and input. Awaited, the
   step is shown with ``go stop skip``; ``--route ""`` and a misspelt name are
   refused saying why, and ``--route skip`` ends the run there with the input
   named, as its record says and a resume again. Asked on standard input,
   nothing named is refused and asked again, and ``stop`` ends it. Where
   nobody answers, each of the three defaults is taken and told.

   Catches: "stop" a way out nobody is told of; two branches naming nothing
   taken for one another; a default naming nothing refused.

.. test_case:: A branch ends a workflow invoked for each item, through the binary
   :id: TEST_COMMAND_A_BRANCH_ENDS_A_WORKFLOW_INVOKED_FOR_EACH_ITEM
   :verifies: FEAT_RUN_ENDS_ON_A_BRANCH, CREQ_RUNNER_PASSES_THE_INVOKED_ENDING, CREQ_HOST_ROUTE_BY_BRANCH
   :test_kind: positive
   :coverage: full

   ``judge`` is invoked for each word and ends on its router's branch for
   "stop". Every word fine: the list is gathered and its ending passed on;
   the second word "stop": the list stops there and the run ends with the
   word. Each resumes to the same.

   Catches: an invoked run's ending on a branch dropped on the way up.

.. test_case:: A run whose output is made in rounds ends once they have
   :id: TEST_RUN_A_RUN_ENDS_ONCE_ITS_ROUNDS_HAVE
   :verifies: CREQ_RUN_ENDS_ONCE_ROUNDS_HAVE, CREQ_SCHEDULER_ENDS_THE_ROUNDS
   :test_kind: positive
   :coverage: full

   The step taking its list in rounds, and one after it on the cycle, each in
   turn the workflow's output and its ending: the run ends with every round's
   results, at an empty list and at the cap. Every record but the last resumes
   to a run not yet ended, and the last to one that has.

   Catches: the run ended after its first round, or never at the cap.

.. test_case:: The endings a list goes on at are read
   :id: TEST_READER_GOES_ON_READ
   :verifies: CREQ_READER_READS_GOES_ON
   :test_kind: error_path
   :coverage: full

   Two endings beside ``each`` and ``rounds``, read in the order written, and
   none without the key. Without ``each``, naming none, one twice, and values
   of other kinds are each refused where written, read as a sentence.

   Catches: the key read past; a key that says nothing read.

.. test_case:: The endings a list goes on at are written back
   :id: TEST_WRITER_GOES_ON_WRITTEN
   :verifies: CREQ_WRITER_WRITES_GOES_ON
   :test_kind: positive
   :coverage: full

   A binding whose keys stand in another order than the writer's is written
   back byte for byte; one ending taken out, then the last, it is written anew
   and read back as the definition. Without ``each``, and with an ending
   twice, it is refused, the document left as it was.

   Catches: the endings dropped, or a document written that its reader
   refuses.

.. test_case:: An ending a list cannot go on at is a defect, and so are endings made together
   :id: TEST_WIRING_GOES_ON_CHECKED
   :verifies: CREQ_VALIDATOR_GOES_ON_FITS, CREQ_VALIDATOR_ENDINGS_TOLD_APART, CREQ_VALIDATOR_NODE_ENDINGS_TAKEN, CREQ_VALIDATOR_REPORTS_SHARED_SOURCES
   :test_kind: error_path
   :coverage: full

   A list ending at ``none``, ``kept``, where it goes on, and ``halted``:
   sound where something reads either of the first two, by a binding or an
   order; with neither read, the first is untaken, and ``kept`` never is. The
   first ending named, one not declared, and one named where no list is taken
   are each a defect saying which. Two workflow endings passing on the first
   two are one defect, two on one ending the one they always were, and one
   beside ``halted`` is sound. In one ``either`` the first two are refused as
   made on one pass, both named, and either with ``halted`` is sound.

   Catches: a misspelt ending let through; an ending nobody reads refused
   though it was named; an ending of the workflow no run reaches.

.. test_case:: Rounds are taken of a list no ending stops, and of no other
   :id: TEST_WIRING_ROUNDS_WITH_ENDINGS_CHECKED
   :verifies: CREQ_SCHEDULER_LIST_NEVER_STOPS, CREQ_VALIDATOR_ROUNDS_ON_A_CYCLE
   :test_kind: error_path
   :coverage: full

   The step making the list reads one ending back, with ``rounds``: sound with
   both later endings named, and with one left out refused as rounds off a
   cycle.

   Catches: rounds refused on a loop nothing leaves, or let through on one a
   part may leave.

.. test_case:: A list is gone through past the endings it names, each reader given its own
   :id: TEST_RUN_A_LIST_GOES_ON_AT_AN_ENDING_IT_NAMES
   :verifies: FEAT_LIST_GOES_ON_AT_NAMED_ENDINGS, CREQ_SCHEDULER_LIST_GOES_ON, CREQ_SCHEDULER_GIVES_ENDINGS_GONE_ON, CREQ_RUN_GATHERS_EACH_ENDING, CREQ_SCHEDULER_PART_ENDING_ELSEWHERE, CREQ_RECORD_HOLDS_ENDINGS_GONE_ON
   :test_kind: positive
   :coverage: full

   Of four parts the second and fourth end where the list goes on: all four
   are judged, the readers of each ending given its parts in order, one
   reading both run once, and one taking the kept part by part run for each.
   Where none ends there, and where the list has no part, the same readers run
   on a list of none and the last for no part. A part ending where the list
   does not go on, after one where it did, stops it: nothing later is judged
   and its reader alone runs. In the document's order and reversed, each
   record of each run, resumed and driven on, ends with the very record the
   run ended with.

   Catches: the list stopped where it is to go on, or gone on where it is to
   stop; a reader given another ending's parts; a step reading two never run.

.. test_case:: An ending a list goes on at ends the workflow passing it on, and all are made or none
   :id: TEST_RUN_AN_ENDING_GONE_ON_AT_IS_PASSED_ON
   :verifies: CREQ_SCHEDULER_GIVES_ENDINGS_GONE_ON, CREQ_RUN_GATHERS_EACH_ENDING, CREQ_RUN_ENDS_AT_AN_ENDING, CREQ_SCHEDULER_LIST_GOES_ON
   :test_kind: error_path
   :coverage: full

   The workflow ends at ``kept`` once the list was gone through, with the
   parts that ended there or none, and at ``halted`` where a part stopped it,
   whichever ending it names first. A part whose failure is kept stands among
   the first ending's. With a source that can issue one identifier and not
   two, the gathering is refused and stays due, nothing taken.

   Catches: an ending passed on made where the list was stopped; half of what
   a gathering makes taken.

.. test_case:: An ending a list goes on at meets what was made elsewhere
   :id: TEST_RUN_ENDINGS_GONE_ON_AT_MEET_ALTERNATIVES
   :verifies: CREQ_SCHEDULER_GIVES_ENDINGS_GONE_ON, CREQ_SCHEDULER_GIVES_WHICHEVER, CREQ_SCHEDULER_LIST_NEVER_STOPS
   :test_kind: positive
   :coverage: partial

   One binding names ``kept``, where the list goes on, beside ``halted``,
   where it stops: it is given the parts kept, or the part that halted it. Of
   a list no ending stops, itself on a router's branch, it is given the parts
   kept, none among them, or what the branch beside it made. Each record
   resumes alike.

   Catches: the first ending's parts given where alternatives meet.

.. test_case:: Any lists round a loop are sorted by their endings pass by pass
   :id: TEST_RUN_A_LIST_IS_SORTED_BY_ITS_ENDINGS
   :verifies: FEAT_LIST_GOES_ON_AT_NAMED_ENDINGS, CREQ_SCHEDULER_LIST_GOES_ON, CREQ_SCHEDULER_GIVES_ENDINGS_GONE_ON, CREQ_RECORD_HOLDS_ENDINGS_GONE_ON
   :test_kind: positive
   :coverage: full

   A property: up to three passes round a router's loop, each with a list of
   its own of up to four parts, each part ending at any of four endings, one
   of which stops its list, and a most of one to five. What each reader is
   given on each pass is what a plain sort of the parts taken gives, until a part stops one or the passes
   are done; and a run cut at any record on the way, one a case, goes on to the
   same last record.

   Catches: one pass's parts read on another's; the endings' order in the
   binding taken for the node type's.

.. test_case:: A list no ending stops is read by its endings on its own pass
   :id: TEST_RUN_A_LIST_THAT_NEVER_STOPS_IS_READ_BY_ITS_ENDINGS
   :verifies: CREQ_SCHEDULER_LIST_NEVER_STOPS, CREQ_SCHEDULER_GIVES_ENDINGS_GONE_ON, CREQ_SCHEDULER_KEEPS_ORDERS_AT_ENDINGS
   :test_kind: positive
   :coverage: full

   ``judge`` ends at ``none`` or ``kept`` and goes on at both: each ending's
   reader is given its parts or none, a step after ``kept`` runs, and one
   joining them with a step on no branch runs once. Each record resumes alike.

   Catches: every reader given the first ending's parts.

.. test_case:: Rounds of a list no ending stops give each ending every round's parts so far
   :id: TEST_RUN_ROUNDS_OF_A_LIST_THAT_NEVER_STOPS
   :verifies: FEAT_LIST_NEVER_STOPPING_IN_ROUNDS, CREQ_SCHEDULER_LIST_NEVER_STOPS, CREQ_SCHEDULER_GIVES_EVERY_ROUND, CREQ_SCHEDULER_READS_ROUNDS_ONCE_ENDED, CREQ_RUN_ENDS_ONCE_ROUNDS_HAVE
   :test_kind: positive
   :coverage: full

   Three rounds whose items are found or missed, ended by an empty list and by
   their cap: the step making the lists reads back what was found so far,
   round by round, and steps off the loop are given all that was found, and
   all that was missed, once the rounds have ended. A workflow passing on what
   was found ends with all of it. Every record resumes.

   Catches: one round's parts alone given; one ending's rounds given to the
   other's readers.

.. test_case:: What each ending was given is recorded, and held to on resume
   :id: TEST_RECORD_ENDINGS_GONE_ON_RECORDED_AND_RESUMED
   :verifies: CREQ_RECORD_HOLDS_ENDINGS_GONE_ON, CREQ_RECORD_HOLDS_GATHERINGS, CREQ_RECORD_REFUSES_DIVERGENCE
   :test_kind: error_path
   :coverage: full

   The gathering's entry names the composition of each ending the list goes on
   at, and resumes to the same record; cut before the gathering, the resumed
   run makes the very record again. An ending left out, one the list does not
   go on at, two swapped, the first's given for one, one too many, and one
   empty context for two are each refused as gathered otherwise.

   Catches: a resume taking one ending's parts for another's; compositions
   made again under other identifiers.

.. test_case:: Every item is judged, two workflows deep, through the binary
   :id: TEST_COMMAND_EVERY_ITEM_JUDGED_TWO_WORKFLOWS_DEEP
   :verifies: FEAT_LIST_GOES_ON_AT_NAMED_ENDINGS, CREQ_COMMAND_PRINTS_STRUCTURE, CREQ_RUNNER_PASSES_THE_INVOKED_ENDING, CREQ_VALIDATOR_GOES_ON_FITS
   :test_kind: positive
   :coverage: full

   A workflow sorts the words of a line, halting at "stop"; another invokes it
   for each line and goes on past a halted one. ``check --structure`` prints
   what each list goes on at, and a misspelt ending is refused. Three lines,
   the second halted: each is gone through, sorted by its own words, the
   halted one apart; where no word is a yes and no line halts, both lists of
   them are empty. Each resumes to the same.

   Catches: a list inside an invoked workflow stopped, or its ending taken for
   the invoking list's.

.. test_case:: The most parts taken of a list are read
   :id: TEST_READER_MOST_READ
   :verifies: CREQ_READER_READS_MOST
   :test_kind: error_path
   :coverage: full

   A most beside ``each`` and ``goes_on``, and none without the key. Without
   ``each``, beside ``rounds``, of 0, below 0 and of another kind it is refused
   at the key or the number, read as a sentence.

   Catches: a list never taken, or one cut in rounds.

.. test_case:: The most parts taken of a list are written back, and an unchanged number left
   :id: TEST_WRITER_MOST_WRITTEN
   :verifies: CREQ_WRITER_WRITES_MOST, CREQ_WRITER_WRITES_ROUNDS
   :test_kind: positive
   :coverage: full

   A binding holding a most, and one holding rounds, each with its keys in
   another order than the writer's, are written back byte for byte. Another
   number, then none, is written anew and read back as the definition. 0, a
   number no document holds, one without ``each`` and one beside rounds are
   refused, the document left as it was.

   Catches: a binding written anew for holding a number, which one with
   rounds was before; a document written that its reader refuses.

.. test_case:: A list is taken no further than its most
   :id: TEST_RUN_A_LIST_IS_TAKEN_NO_FURTHER_THAN_ITS_MOST
   :verifies: FEAT_LIST_TAKEN_SHORT, CREQ_SCHEDULER_TAKES_NO_FURTHER, CREQ_RECORD_HOLDS_LISTS_TAKEN_SHORT
   :test_kind: positive
   :coverage: full

   With a most of three: of five parts and of four the first three are judged
   and gathered, and the record says three of how many; three, one and none
   are taken whole and nothing is said, and so of a list a part stops before.
   A part past the most that would have stopped the list is never judged. Each
   record of each run, resumed and driven on, ends with the very record the
   run ended with.

   Catches: a part past the most judged; the run stuck waiting for the parts
   left; a list taken whole said to be short.

.. test_case:: The scheduler offers no part past a list's most
   :id: TEST_SCHEDULER_NO_PART_OFFERED_PAST_THE_MOST
   :verifies: CREQ_SCHEDULER_TAKES_NO_FURTHER
   :test_kind: positive
   :coverage: partial

   Asked alone, with no run handing over its gathering first, the scheduler
   offers two parts of a list of three and then none, the list due for
   gathering as two taken of three.

   Catches: a part past the most offered where the gathering waits.

.. test_case:: What was taken of a list is recorded, read alone, and held to on resume
   :id: TEST_RECORD_A_LIST_TAKEN_SHORT_RECORDED_AND_HELD_TO
   :verifies: CREQ_RECORD_HOLDS_LISTS_TAKEN_SHORT, CREQ_RECORD_REFUSES_UNREADABLE
   :test_kind: error_path
   :coverage: full

   Two of three items worked: the record read alone gives the instance and
   both numbers, and that of a list taken whole gives none. Another number and
   none at all are refused as gathered otherwise; one number missing, one that
   is no number and a key too many are no record's, read alone or resumed.

   Catches: a record telling another count than the run took.

.. test_case:: A list taken short is told however often the run stops, through the binary
   :id: TEST_COMMAND_A_LIST_TAKEN_SHORT_IS_TOLD
   :verifies: FEAT_LIST_TAKEN_SHORT, CREQ_RUNNER_TELLS_LISTS_TAKEN_SHORT, CREQ_COMMAND_TELLS_LISTS_TAKEN_SHORT, CREQ_COMMAND_PRINTS_STRUCTURE
   :test_kind: positive
   :coverage: full

   A workflow takes two words of a line and asks a person; another invokes it
   for two of four lines. ``check --structure`` prints both. Stopped at the
   first line's question, standard error tells that line's list by its path;
   stopped at the second's, whose line has two words, it tells the first alone
   again; answered, the run ends with its result alone on standard output, and
   the lines left are told too, as on a resume. With no most in the invoked
   workflow its list is taken whole and nothing of it is told.

   Catches: a list inside an invoked run cut unseen; one told once in the
   process that took it and not beside the result.

.. test_case:: One workflow with every kind of ending, alone and invoked for each item, through the binary
   :id: TEST_COMMAND_EVERY_KIND_OF_ENDING_IN_ONE_WORKFLOW
   :verifies: FEAT_LIST_GOES_ON_AT_NAMED_ENDINGS, FEAT_RUN_ENDS_ON_A_BRANCH, FEAT_BRANCH_TAKEN_BY_NAME, FEAT_ORDER_AFTER_AN_ENDING, FEAT_LIST_TAKEN_SHORT, FEAT_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST, CREQ_RUNNER_TAKES_THE_DEFAULT
   :test_kind: positive
   :coverage: full

   The rules of a change are judged, three at most, going on past broken
   ones; a review comes after them where all were judged; a person asked about
   the broken ones stops the workflow with them or goes on, naming an instance
   or a branch. Each way ends as said, tells the rules left, and resumes to the
   same. A rule that cannot be read ends it there, nothing reviewed and nobody
   asked. Invoked for each of four changes with nobody answering, a stopped
   change is gone past, and an unreadable one ends the run.

   Catches: the four working alone and not beside one another.

.. test_case:: A global is supplied behind an ending only where that ending is always reached
   :id: TEST_WIRING_SUPPLIERS_BESIDE_ENDINGS_CHECKED
   :verifies: CREQ_VALIDATOR_GLOBAL_MADE_ONCE, CREQ_SCHEDULER_LIST_NEVER_STOPS, CREQ_SCHEDULER_KEEPS_ORDERS_AT_ENDINGS
   :test_kind: error_path
   :coverage: partial

   Of a list no ending stops, a step reading what was kept and one coming
   after it may supply a global, each running exactly once; the step taking
   the list may not, a reader saying not which of its endings it is given.
   Where a part may stop the list, both are refused, their passes said.

   Catches: a global whose supplier may never run let through; one that runs
   exactly once refused.

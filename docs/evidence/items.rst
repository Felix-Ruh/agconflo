=======================================================
Evidence on running a step once for each item of a list
=======================================================

Measurements behind ``STKH_EACH_ITEM`` and the decisions of
``decisions/items``.

.. evd:: A list gone through by a loop built by hand costs four activations an item and runs on an empty list
   :id: EVD_EACH_HAND_LOOP_REMEASURED
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: A model-free loop handing each item to an activation of its own spent 4n+2 activations: 6 for 1 item, 14 for 3, 22 for 5, and 6 for none, running the work step once on an empty item.

   ``EVD_PER_ITEM_WITHOUT_THE_ENGINE`` measured again on c026ca7 over more
   lengths of list. The loop is the one a workflow's author builds without the
   engine's help: a step picking the next item by counting the lines done so
   far, the step doing the work, a step appending its result, a router going
   round again while fewer results than items stand, and a step giving the
   results back; the list is the text given to the run, one item a line. Run
   with ``agconflo run`` and no model mapping, the record's ``spent`` read
   after each. The loop runs its body before its router first asks, so a list
   with no item gave a result for an item that does not exist.

.. evd:: A second input taken part by part was given whole, and nothing reported it
   :id: EVD_TWO_EACH_SILENTLY_WRONG
   :evd_kind: prototype
   :observed_on: 2026-12-17
   :observation: On a prototype that ran an instance once per part of its first binding taken part by part, an instance taking two inputs so was checked clean and given the second list whole on every run.

   The prototype was rolled back; it read ``each``, ran the instance once per
   part of the first binding declaring it, and checked nothing about where
   ``each`` stood. An instance of two parameters, both taken part by part from
   two lists of two and three items: ``agconflo check`` reported nothing that
   would refuse a run, and the run made two activations, each given one part
   of the first list and all three parts of the second.

.. evd:: A list taken part by part cost one activation an item, none for an empty list, and resumed between items and before its gathering
   :id: EVD_EACH_PART_PROTOTYPE
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: A model-free run of an instance taken part by part spent n+1 activations for n items (1, 2 and 4 for none, one and three), one gathering each; parts by an invoked workflow, loops of lists and lists in sequence completed.

   Measured with ``agconflo run`` built from this work, no model mapping: a
   step splitting the run's text into its lines, a step taking them part by
   part, the record's ``spent`` and ``gathered`` read after each run. The
   list with no line gave an empty result and no activation of the step
   taking it. Each of three parts performed by an invoked workflow ran in a
   record of its own, ``2-work``, ``4-work`` and ``6-work``, 8 activations in
   all; a loop making a longer list on each of three passes and going
   through it completed with 13 activations and 3 gatherings; three items
   worked and their three results worked again spent 7. A record of the
   three-item run cut after its second part resumed to the same result with
   one activation and the gathering; cut after its third part and before the
   gathering, it resumed with the gathering alone; with the gathering's parts
   written in reverse order it was refused, "the run gathers the outputs of
   its parts otherwise there", and left unchanged. Measured first on a
   prototype, rolled back, which gave the same counts.

.. evd:: A text taken part by part gave no activation and an empty result, silently
   :id: EVD_TEXT_TAKEN_PART_BY_PART_GIVES_NOTHING
   :evd_kind: prototype
   :observed_on: 2026-12-17
   :observation: On a prototype without a check of what is taken part by part, a step's text of two lines taken part by part gave no activation and an empty result, the run completing; with the check, the run stops at the step that made the text, naming it.

   A text has no part, so a list of no item was what the prototype saw. The
   check built since refuses the output when its maker reports it: "split was
   reported producing a text, which work takes part by part for item and
   which has no part: a list is a composition of its items".

.. evd:: A cycle of gatherings alone went round for ever
   :id: EVD_GATHERING_CYCLE_SPINS
   :evd_kind: prototype
   :observed_on: 2026-12-17
   :observation: On a prototype gathering whenever an instance's parts all had outputs, an instance taking an empty list part by part beside its own last result made 1263 gatherings in 10 s; with the rule built since, the run completed.

   On the prototype the designated output was never reached. The workflow: a step making a list, empty; an instance taking it part by
   part beside its own last result, so that nothing on that cycle is ever
   activated; and the designated output, made by an activation of its own.
   Stopped by ``timeout`` after 10 s, the record grown with each gathering.
   Built since with ``DEC_NO_GATHERING_WITHOUT_PROGRESS``: two activations,
   one gathering, completed.

.. evd:: A list made inside an invoked workflow arrives as a text without its parts
   :id: EVD_PARTS_LOST_ACROSS_AN_INVOCATION
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: A node given a list of two lines made by an invoked workflow found 0 parts in it, and the same list made in its own run 2.

   ``DEC_TEXT_ACROSS_AN_INVOCATION`` hands an invoked run's result back as a
   text, so a list made inside one is no list outside it. Taking such a
   result part by part is then refused as a text is; a step splitting it at
   the boundary makes the list. The decision itself names a workflow shown to
   need the parts of an invoked result as what would reopen it, and one
   splitting step is not that. One was shown since, and the list crosses with
   its parts (``DEC_PARTS_ACROSS_AN_INVOCATION``).

.. evd:: The second of three items failing inside an invoked workflow ended the list and the run
   :id: EVD_ITEM_FAILURE_ENDS_THE_LIST
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: On 8219f23, a list of three items each checked by an invoked workflow whose script fails on the second ended the run with exit status 5 at that item; the third item was never worked, and a resume ended the same way.

   Model-free, with ``agconflo run`` built at ``8219f23``: a step splitting
   the run's text ``a``, ``b``, ``c`` into a list, a step taking it part by
   part performed by an invoked workflow of one script raising "no usable
   answer after 3 tries" for ``b`` and answering the others, and a step
   reading the results. The run printed the failure, "the node check failed:
   the workflow check/manifest.toml ended with the node look failed: the
   script raised an error", and stopped; the invoked runs' records were
   ``2-check`` and ``4-check``, none for ``c``; the top record said ``spent =
   "3"``: the list, the first item and what its invoked run spent, nothing of
   the second item's. ``agconflo resume`` ended alike and changed no record.
   The same binding with ``failed = "unchecked"`` added was refused, "is not a
   key this table holds". Measured first on ``c026ca7`` with a deeper nesting
   (Felix-Ruh/agconflo-issues#33), which ended alike.

.. evd:: Built, the failed item was kept in its place and the list went on, every activation counted
   :id: EVD_ITEM_FAILURE_KEPT_BUILT
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: With failed = "unchecked", the probe of EVD_ITEM_FAILURE_ENDS_THE_LIST exited 0, the second item's failure between the first and third results; 8 activations counted, 11 with the item's workflow invoked from another.

   The probe of ``EVD_ITEM_FAILURE_ENDS_THE_LIST`` run with ``agconflo run``
   built from Felix-Ruh/agconflo-issues#33's work. The result read
   ``verdict: refuted a``, then ``unchecked:`` and the failure, "the workflow
   check/manifest.toml ended with the node look failed: the script raised an
   error", then ``verdict: refuted c``. The record held one ``failed`` event,
   the invoked runs' records were ``2-check``, ``4-check`` and ``6-check``, and
   a resume of the finished record gave the same and changed it in nothing.
   The same binding without ``failed`` still ended at the second item with
   exit status 5.

   Measured first, before the runner counted it, the failed item's invoked
   run reported 0 activations, its one activation lost: an invoked run's
   spending was read from its last record, which a failing run hands over
   before its failing activation. Counted since as a resume would count it
   (``CREQ_RUNNER_HANDS_ON_THE_BUDGET``): 8, the list, three items of two and
   the step reading them. With each item's workflow invoked from a workflow
   of one step, 11, the failed item counting 2 though both of its runs'
   records say 0.

.. evd:: A list step, a step over its list and an arrow back ran without end, and the step after them never ran
   :id: EVD_ROUNDS_NEVER_END
   :evd_kind: measurement
   :observed_on: 2026-12-20
   :observation: On the integration branch at bfad351, two model-free probes of a list step fed back from inside a loop over its list, or from a step after it, ran until stopped by hand, 5,638 and 1,154 activations, and their designated step never ran.

   The shapes of the one workflow's six loops whose results name new items
   (Felix-Ruh/agconflo-issues#61), with no router: ``candidates`` lists
   items, ``look`` takes its list part by part, and ``candidates`` reads
   back, its first context declared, what ``look`` gave back, or what a
   step ``answer`` after it made of that; ``decide``, the output, reads
   ``look`` or ``answer``. Items ``a b``; a and b name c, c names d, d
   nothing. ``agconflo check`` found nothing to refuse. A run of scripts
   alone has no budget (``USE_MANIFEST``), and each ran at full load for
   ten minutes and for seventeen seconds, its record growing to 7,892 and
   1,483 events, until its process was ended; ``decide``, written after
   the others, was never offered, a step of the cycle always ready before
   it. Given nothing new, the probe's ``candidates`` listed the first items
   again; listing nothing, it would have been given an empty gathering and
   listed nothing again for ever, no step able to end the cycle.

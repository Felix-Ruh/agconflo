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

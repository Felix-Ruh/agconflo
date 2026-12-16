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

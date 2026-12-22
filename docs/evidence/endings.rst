=========================================
Evidence about a workflow's named endings
=========================================

What was measured before a workflow could end in one of several named ways
(Felix-Ruh/agconflo-issues#62), and before an ending could let a list go on,
lie on a router's branch or order a step (Felix-Ruh/agconflo-issues#71).

.. evd:: An invoked workflow ending early by design failed the step invoking it and the run
   :id: EVD_INVOKED_ENDING_EARLY_FAILS
   :evd_kind: measurement
   :observed_on: 2026-12-20
   :observation: On the integration branch at d12cc65, an invoked workflow whose router sent its input to a step other than its output ended the run with exit 5, the invoking step failed as able to make no further progress.

   A model-free probe: ``inner`` routes its argument through ``gate`` to
   ``done``, its output, or for ``stop`` to ``early``; ``one`` invokes it
   once from ``seed`` and ``after`` reads what it gave back, and ``each``
   invokes it once for each word of ``split``'s list. ``go`` and ``go go``
   complete. ``stop`` exits 5 with "the node run failed: the workflow
   ../inner/manifest.toml could make no further progress; nothing came
   from done", and ``go stop go`` the same at the second word, the third
   never run. A workflow ending early by design is a failure of the step
   invoking it and of the run; its only other way out is saying so in its
   output's text, which the next step reads back.

.. evd:: A list stops at the first part ending otherwise, whatever the workflow wants of the rest
   :id: EVD_LIST_STOPS_AT_A_JUDGED_ITEM
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: On the integration branch at 5f823cc, of three items each judged to end at one of two endings, the second ending at the second, the third was never judged and what the first gave was handed to nobody.

   A probe of scripts alone, run through the binary: ``list`` gives ``go``,
   ``stop``, ``go``; ``each`` invokes a workflow judging one item, its
   endings ``no`` and ``yes``, ``stop`` being the ``yes``; ``last`` reads
   ``no`` and ``found`` reads ``yes``. The run ended at ``found`` with
   ``judged stop`` alone. Nothing the documents hold says of an ending that
   the list goes on past it, nor how many parts of a list are taken:
   ``goes_on`` and ``most`` are keys the reader refuses.

.. evd:: A workflow could not end on a branch, and a branch naming no instance ends a run as stuck
   :id: EVD_NO_ENDING_ON_A_BRANCH
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: At 5f823cc an ending naming a router's branch is refused as a key its table does not hold, a run taking a branch that names no instance exits 7 as stuck, and two such branches on one router are refused as the same.

   Probes of scripts and one person's step, run through the binary.
   ``endings = { stop = { from = "r", branch = "stop", input = "v" } }``
   exits 4: ``'endings.stop.branch' is not a key this table holds``. A
   person's router with ``branches = { stop = [], go = ["go"] }`` is awaited
   with ``routes to: go`` alone, so the person is not told of ``stop``; with
   ``default = "stop"`` its run says the default was taken and exits 7, "no
   node can make further progress; nothing came from go". ``branches = {
   stop = [], skip = [], go = ["go"] }`` is refused: "the branches 'stop'
   and 'skip' of the router 'r' name the same instances". A script names
   where its run goes with instances alone, so it could not say which of
   two such branches it takes either.

.. evd:: An order names an instance alone, and is kept whichever ending that instance reached
   :id: EVD_ORDER_KEPT_AT_EVERY_ENDING
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: At 5f823cc an order naming an ending is refused as a key its table does not hold, and one naming an instance with two endings alone ran its instance on a pass that ended at the second.

   ``after = [{ from = "judge", ending = "none" }]`` exits 4:
   ``'instances.next.after.ending' is not a key this table holds``. With
   ``after = ["judge"]``, ``judge`` ending at ``found``, the second of its
   endings, the instance ran and the run completed on its output: an order
   without an ending is kept on every pass of the instance it names, as one
   after an instance ending one way is.

.. evd:: A text made at one ending was refused as no list for the reader of another
   :id: EVD_TEXT_REFUSED_FOR_ANOTHER_ENDINGS_READER
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: At 5f823cc a step ending at its first ending with a text failed the run, refused as producing a text that a reader taking its second ending part by part takes, which that pass never hands it.

   ``judge`` declares ``none`` and ``found``; ``next`` reads ``none``, and
   ``fix`` takes ``found`` part by part. ``check`` found nothing. The script
   returned the text ``nothing`` at ``none``, and the run exited 5: "the
   node judge failed: the run refused the output: judge was reported
   producing a text, which fix takes part by part for input". A step that
   ends with a list or with nothing to list could not be written.

.. evd:: A run whose output is made in rounds ended after the first round
   :id: EVD_ROUNDS_CUT_SHORT_BY_THE_OUTPUT
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: On 22c6a62, whose rounds are 5f823cc's, a workflow designating the step that takes its list in rounds ended with the first round's results where a step reading them was given every round's.

   ``find`` lists one item more on each of two rounds and then none, ``look``
   takes them with ``rounds = 5``. With a step reading ``look`` as the output
   the run ends with ``look(item0) look(item1)``; with ``output = "look"``, and
   with an ending naming it, it ended with ``look(item0)``, the second round
   never run and nothing said. ``check`` finds nothing in any of the three.

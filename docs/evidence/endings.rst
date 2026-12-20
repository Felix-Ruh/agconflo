=========================================
Evidence about a workflow's named endings
=========================================

What was measured before a workflow could end in one of several named ways
(Felix-Ruh/agconflo-issues#62).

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

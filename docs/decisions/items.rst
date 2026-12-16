========================================================
Decisions on running a step once for each item of a list
========================================================

How a workflow says that a step runs once for each item of a list, and what the
engine does to run it (``STKH_EACH_ITEM``). They were planned and measured on a
prototype on 2026-12-17 (Felix-Ruh/agconflo-issues#2) and ruled on by the
coordinating agent of that day's round, to whom the maintainer handed the
decisions evidence or logic can settle.

.. dec:: Which input is taken part by part is said on its binding
   :id: DEC_EACH_DECLARED_ON_THE_BINDING
   :dec_status: accepted
   :decided_on: 2026-12-17
   :statement: Agconflo shall take the input an instance runs once per part of from a binding declaring each = true, and never infer it from what that input holds.

   Written ``item = { from = "split", each = true }``. A composition cannot by
   itself mean a list: a tool step's output, a prompt a script builds and a
   step's text made of one part are compositions too, so which input is a list
   is said in the workflow document.

   On the instance, as ``each = "item"``, was the alternative: as much to check
   - a parameter named that nothing binds, in the place of two bindings of one
   instance both taken part by part - and further from the edge whose behaviour
   changes. On the node type, it lost because a type declaring a list could only
   be used per item, where running per item is how one instance is wired.

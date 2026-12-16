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

.. dec:: One input of an instance is taken part by part, and only a node's output
   :id: DEC_EACH_ONCE_OF_A_NODE_OUTPUT
   :dec_status: accepted
   :decided_on: 2026-12-17
   :supported_by: EVD_TWO_EACH_SILENTLY_WRONG
   :statement: Agconflo shall let an instance that does not route take at most one input part by part, and that one only from another node's output bound with no input and no first context.

   One list drives an instance's runs. Two taken part by part would need their
   parts paired, the lists of equal length or the shorter one's end decided, or
   every part of one run with every part of the other; no workflow has needed
   either, and left unchecked the second is given whole
   (``EVD_TWO_EACH_SILENTLY_WRONG``).

   A list is checked as one when the node making it reports it
   (``DEC_EACH_TAKES_PARTS_OF_ITS_TYPE``). A router's input passed on and a
   declared first context never are: the first is a text, which has no part,
   and the second may be an argument of the run. Following a router's input
   back to the node that made it, and checking arguments at the start, was the
   alternative: more to build, for a list a node in between can hand on. A
   router's instance run once per part would take a branch per part, where a
   run goes one way.

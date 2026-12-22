==============================
Evidence about global contexts
==============================

What was measured before anything supplied the global contexts a node type reads
(Felix-Ruh/agconflo-issues#69).

.. evd:: A global a node type reads was given to no step and told to nobody
   :id: EVD_GLOBAL_READ_AS_NOTHING
   :evd_kind: measurement
   :observed_on: 2026-12-21
   :observation: At 2fae85a, agconflo check passed and agconflo run ran a script, a router, a person's step and an invoked workflow whose node types read a global nothing supplied, each given nothing for it and nobody told.

   Model-free probes through the binary, each a workflow of two or three steps
   whose reading node type declares ``globals = ["policy"]``. The script's
   ``given.policy`` was ``nil``, exit 0, alone and in an invoked workflow; the
   router's was too; the person's step was printed without it.

   - ``--arg second policy P`` was refused: "no instance second of the
     workflow declares a parameter policy".
   - A ``[globals]`` table naming an instance, and one that is none, was passed
     over, ``check`` finding nothing.
   - A node type with a parameter ``policy`` beside the global ran, given the
     parameter.
   - A tool fixing its command and naming ``policy`` under ``arguments`` was
     refused, "its node type declares no parameter policy"; one leaving it out
     passed ``check``.

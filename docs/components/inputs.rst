===============================================
Components of inputs read where they are needed
===============================================

What the project reader does so that a manifest says which parameter of an
invoked workflow each parameter fills.

.. comp_req:: What each parameter fills is read from a workflows entry
   :id: CREQ_PROJECT_READS_FILLS
   :derived_from: FEAT_HANDED_OVER_BY_NAME
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: event
   :statement: When a workflows entry is a table, Project reader shall read its manifest and what its fills says each parameter fills, and find that among the parameters nothing binds in the workflow of that manifest.

   A parameter ``fills`` leaves out fills the one parameter left on the
   instance it is named as, those others are said to fill set aside. A text in
   place of the table is the manifest's path
   (``CREQ_PROJECT_READS_WORKFLOWS``). The name ``edit.item`` is compared as
   each pair is written and never split: a name may hold a dot.

   Failure modes:

   - **The pairs in the entry's order** rather than the node type's, and an
     argument given under another's name.
   - **A dotted name split at its first dot**, and an instance whose name holds
     one never found.
   - **An instance with one parameter left refused** for the one another fills.

.. comp_req:: What a workflows entry says amiss is refused where it says it
   :id: CREQ_PROJECT_REFUSES_FILLS
   :derived_from: FEAT_HANDED_OVER_AMISS_REFUSED
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: unwanted
   :statement: If fills names a parameter its node type lacks or says of one that it fills what nothing leaves unbound or what another fills or what two are written as, then Project reader shall refuse the manifest at that place naming both.

   Told beside every other mismatch of the manifest
   (``CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION``): one said to fill a
   parameter of another type, one of the workflow that none then fills, and one
   named as an instance with nothing left for it.

   Failure modes:

   - **A misspelt parameter passed over**, and what it was to fill reported
     alone, which says nothing of the spelling.
   - **The first of two pairs written alike taken** without a word.
   - **A parameter bound inside taken**, and the run refusing to start for an
     argument it does not take.

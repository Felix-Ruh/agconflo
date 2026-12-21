======================================
Components of contexts many steps read
======================================

What each component does for a context many steps of a workflow read without a
wire drawn to each (``ARCH_GLOBALS``).

.. comp_req:: The instances supplying a workflow's globals are read
   :id: CREQ_READER_READS_GLOBALS
   :derived_from: FEAT_GLOBAL_GIVEN_TO_ITS_READERS
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a workflow document holds a globals table, Topology reader shall read each context type it names with the instance supplying it in the order written and refuse any other value where it is written.

   ``[globals]`` keys each context type to an instance's name, looked up
   nowhere (``CREQ_READER_NAMES_UNRESOLVED``).

   Failure modes:

   - **The table passed over**, its readers then taken for ones a run's
     arguments give.
   - **A value that is no name read**, as a table of ``from``, and its global
     supplied by nothing.

.. comp_req:: The instances supplying a workflow's globals are written back
   :id: CREQ_WRITER_WRITES_GLOBALS
   :derived_from: FEAT_GLOBAL_GIVEN_TO_ITS_READERS
   :allocated_to: COMP_TOPOLOGY_WRITER
   :ears_pattern: event
   :statement: When Topology writer writes a definition, Topology writer shall write each global it supplies with its instance, keep an unchanged entry as written, remove one no longer held and refuse one supplied twice.

   Failure modes:

   - **An entry dropped or kept past its removal**, the workflow then taking
     the global from the run or from an instance it no longer names.
   - **A comment lost** beside an entry nothing changed.
   - **One of two suppliers written and the other dropped** without a word.

.. comp_req:: An instance that cannot make a global is a defect
   :id: CREQ_VALIDATOR_GLOBAL_SUPPLIED
   :derived_from: FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If a definition supplies a global twice or from no instance of it or from one not making one output of that type or with no instance reading it, then Wiring validator shall report a defect naming that global.

   A router makes no output, and an instance declaring a failure or endings
   makes one on some of its branches (``DEC_GLOBAL_ONE_CONTEXT_A_RUN``). An
   instance reads the globals of its own node type and of each node type its
   model may call. Every such defect is reported at once, in the order the
   definition names its globals.

   Failure modes:

   - **An entry naming nothing let through**, its readers waiting for ever.
   - **An entry nothing reads let through**, a misspelt type then asked of
     the run as an argument.
   - **A global read only through a call taken for one nothing reads.**

.. comp_req:: A supplier not run exactly once is a defect
   :id: CREQ_VALIDATOR_GLOBAL_MADE_ONCE
   :derived_from: FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If an instance supplying a global runs on other passes than the run's one pass, then Wiring validator shall report a defect naming the instance, the global and the passes it runs on.

   On a cycle, on a router's branch, behind a step's failure or ending, or on
   a cycle run in rounds. One taking a list part by part on the run's one pass
   makes one composition, and one reading what rounds left runs once.

   Failure modes:

   - **A supplier on a loop let through**, its readers given whichever pass
     had been made.
   - **A supplier a route leaves out let through**, its readers waiting for
     ever.
   - **One gathering a list's parts refused**, though it makes one output.

.. comp_req:: A supplier waiting on a reader of its own global is a defect
   :id: CREQ_VALIDATOR_SUPPLIER_WAITS_ON_NO_READER
   :derived_from: FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If an instance supplying a global reads it or waits itself or through others on an instance reading it, then Wiring validator shall report a defect naming both instances and the global.

   It waits on what its bindings name, on what it comes after, and on the
   supplier of each global it reads. The reader named is the nearest.

   Failure modes:

   - **A wait through an order, a list in rounds, a call or another global
     missed**, the run ending unable to go on and naming neither.
   - **An instance reading the global after the supplier refused.**

.. comp_req:: A node type two of whose inputs share a name is a defect
   :id: CREQ_VALIDATOR_INPUTS_NAMED_ONCE
   :derived_from: FEAT_GLOBAL_UNSUPPLIED_REFUSED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If a node type reads a global named as one of its parameters is or lists a global twice, then Wiring validator shall report a defect naming the node type and the global.

   A step is given each input under its name
   (``DEC_GLOBAL_GIVEN_AS_AN_INPUT``). Every node type the definition carries
   is looked at, one no instance is of too.

   Failure modes:

   - **One input written over the other**, the step given the wrong one.
   - **A global whose type a parameter also has refused**, though their names
     tell them apart.

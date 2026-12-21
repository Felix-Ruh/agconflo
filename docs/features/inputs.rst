=================================
Inputs read where they are needed
=================================

What a workflow hands to another said by name (``STKH_HANDED_OVER_BY_NAME``).
How a workflow is invoked is ``features/invocation``'s.

.. feat_req:: What is handed to an invoked workflow fills the parameter it is said to
   :id: FEAT_HANDED_OVER_BY_NAME
   :derived_from: STKH_HANDED_OVER_BY_NAME
   :ears_pattern: event
   :verification_method: test
   :statement: When a manifest says which parameter of an invoked workflow's step a parameter of the invoking node type fills, Agconflo shall give that step's parameter what the invoking step was given for the other.

   Several may fill parameters of one step. One the manifest says nothing of
   fills as before, by its name (``DEC_FILLS_SAID_WHERE_NAMES_DO_NOT``). It can
   be false while its parent holds: a host could let a manifest say it, and
   hand everything over as one text.

.. feat_req:: What a manifest says is handed over and cannot be refuses the run before it starts
   :id: FEAT_HANDED_OVER_AMISS_REFUSED
   :derived_from: STKH_HANDED_OVER_BY_NAME, STKH_WIRING_CHECKED
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a manifest has a parameter fill what an invoked workflow takes from no one or takes from another parameter too, then Agconflo shall refuse the run before any node runs naming the node type and the parameter.

   It can be false while its parents hold: a parameter said to fill nothing
   is dropped without a word, and the workflow run without it.

.. feat_arch:: Handing over by name is the project reader's, and the command line prints it
   :id: ARCH_HANDED_OVER_BY_NAME
   :realises: FEAT_HANDED_OVER_BY_NAME, FEAT_HANDED_OVER_AMISS_REFUSED
   :uses: COMP_PROJECT_READER, COMP_RUNNER, COMP_COMMAND_LINE
   :statement: Agconflo shall allocate handing over by name to the project reader, the runner and the command line.

   - The project reader reads what an entry says, finds each parameter said to
     be filled in the invoked workflow, and refuses what does not match.
   - The runner gives each argument to the instance and parameter so found, as
     it did for one found by name (``CREQ_RUNNER_PERFORMS_INVOKED``).
   - The command line prints the pairs with the structure
     (``CREQ_COMMAND_PRINTS_STRUCTURE``).

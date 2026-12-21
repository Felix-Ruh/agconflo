=================================
Inputs read where they are needed
=================================

What a workflow hands to another said by name (``STKH_HANDED_OVER_BY_NAME``),
and a list handed to a workflow gone through one item at a time
(``STKH_LIST_HANDED_TO_A_WORKFLOW``). How a workflow is invoked is
``features/invocation``'s, and how a step goes through a list
``features/items``'s.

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

.. feat_req:: A list given to a workflow is gone through by the step taking it
   :id: FEAT_ARGUMENT_PART_BY_PART
   :derived_from: STKH_LIST_HANDED_TO_A_WORKFLOW
   :ears_pattern: event
   :verification_method: test
   :statement: When a workflow takes the argument of a step's parameter part by part, Agconflo shall take a list for it from whoever runs the workflow and activate that step once for each part of it on each pass the step runs.

   As a list a step made (``FEAT_EACH_PART_ON_A_PASS``), its results given back
   as one. The parameter is one the workflow takes, asked for as any other. It
   can be false while its parent holds: a host could go through a list and take
   it from a person alone, no workflow handing it one.

.. feat_req:: An argument that is no list where one is gone through refuses the run
   :id: FEAT_ARGUMENT_NOT_A_LIST_REFUSED
   :derived_from: STKH_LIST_HANDED_TO_A_WORKFLOW, STKH_WIRING_CHECKED
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If what a workflow is given for a parameter taken part by part is a text or holds a part of another type than the parameter's, then Agconflo shall refuse the run before any node runs naming the parameter and what it was given.

   It can be false while its parents hold: a text has no part, so a run given
   one goes through nothing and ends well
   (``EVD_TEXT_TAKEN_PART_BY_PART_GIVES_NOTHING``). What a person gives is made
   a list of texts (``DEC_EACH_ARGUMENT_TEXT_AN_ITEM``), so it is a workflow's
   step that is told so.

.. feat_arch:: An argument gone through is said in the workflow, held to be a list by the run and made one by the runner
   :id: ARCH_ARGUMENT_PART_BY_PART
   :realises: FEAT_ARGUMENT_PART_BY_PART, FEAT_ARGUMENT_NOT_A_LIST_REFUSED
   :uses: COMP_TOPOLOGY_READER, COMP_TOPOLOGY_WRITER, COMP_RUN_SCHEDULER, COMP_WORKFLOW_RUN, COMP_RUNNER, COMP_COMMAND_LINE
   :statement: Agconflo shall allocate going through an argument to the topology reader and writer, the run scheduler, the workflow run, the runner and the command line.

   - The topology reader and writer read and write ``argument`` in the place of
     a binding's source.
   - The run scheduler gives the step the argument's parts as any list's, and
     waits for no instance for it.
   - The workflow run counts the parameter among those the workflow takes, and
     refuses to start with an argument for it that is no list.
   - The runner makes the texts a person gives for it one list.
   - The command line prints the binding with the structure.

   The wiring validator holds such a binding to what any taken part by part is
   held to (``ARCH_EACH_WIRING_CHECKED``), and the record holds the list as any
   argument.

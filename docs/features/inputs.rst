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

.. feat_req:: A step is given what another step was given
   :id: FEAT_INPUT_OF_ANOTHER_STEP
   :derived_from: STKH_STEP_READS_WHAT_ANOTHER_WAS_GIVEN
   :ears_pattern: event
   :verification_method: test
   :statement: When a step another reads an input of has run, Agconflo shall give that other the context the step was given for that input on the pass its output would be read on.

   Written ``item = { from = "edit", input = "item" }``, of a step of any kind,
   beside ``ending`` on the passes it ended there on, beside ``first`` and as a
   source of ``either`` (``DEC_INPUT_OF_ANY_STEP``). Of a list the step takes
   part by part it is the whole list
   (``DEC_INPUT_TAKEN_BY_PARTS_IS_ITS_LIST``). It can be false while its parent
   holds: a host could copy what each step was given into its output.

.. feat_req:: A workflow ends with what its last step was given
   :id: FEAT_RUN_ENDS_WITH_AN_INPUT
   :derived_from: STKH_STEP_READS_WHAT_ANOTHER_WAS_GIVEN, STKH_WORKFLOW_ENDS_IN_NAMED_WAYS
   :ears_pattern: event
   :verification_method: test
   :statement: When a run reaches an ending naming an input of its step, Agconflo shall end the run there with the context that step was given for that input.

   ``proven = { from = "judge", ending = "yes", input = "case" }``
   (``DEC_ENDING_GIVES_AN_INPUT``). A workflow invoking this one is so given
   the thing judged, where the step says what it found of it. It can be false
   while its parents hold: every ending could give an output, and a step hand
   its input on.

.. feat_req:: An input no run could hand on refuses the run before it starts
   :id: FEAT_INPUT_AMISS_REFUSED
   :derived_from: STKH_STEP_READS_WHAT_ANOTHER_WAS_GIVEN, STKH_WIRING_CHECKED
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a binding or an ending names an input that its step does not declare or takes as a list in rounds, then Agconflo shall refuse the run before any node runs naming the step and the input.

   It can be false while its parents hold: a misspelt input could leave its
   reader waiting for ever, and one round's list be read beside the results of
   them all.

.. feat_arch:: An input of another step is the scheduler's to give and the validator's to hold
   :id: ARCH_INPUT_OF_ANOTHER_STEP
   :realises: FEAT_INPUT_OF_ANOTHER_STEP, FEAT_RUN_ENDS_WITH_AN_INPUT, FEAT_INPUT_AMISS_REFUSED
   :uses: COMP_TOPOLOGY_READER, COMP_TOPOLOGY_WRITER, COMP_WIRING_VALIDATOR, COMP_RUN_SCHEDULER, COMP_WORKFLOW_RUN, COMP_PROJECT_READER, COMP_COMMAND_LINE
   :statement: Agconflo shall allocate an input read of another step to the topology reader and writer, the wiring validator, the run scheduler, the workflow run, the project reader and the command line.

   - The reader and the writer take a binding of any step's input as they took
     one of a router's (``CREQ_READER_READS_ROUTED_INPUT``).
   - The scheduler holds, pass by pass, what each step something reads an input
     of was given, as it holds what each made; which pass a reader is given is
     worked out as for an output.
   - The run ends with an input held so.
   - The validator refuses an input that is none and one taken in rounds.
   - The project reader holds an ending's input to the invoking node type's
     output (``CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION``), and the command
     line prints it (``CREQ_COMMAND_PRINTS_STRUCTURE``).
   - The record needs nothing new: a resumed run is given the same.

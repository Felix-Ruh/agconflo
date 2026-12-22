===============================================
Components of inputs read where they are needed
===============================================

What the project reader does so that a manifest says which parameter of an
invoked workflow each parameter fills, and what each component does so that a
workflow's argument is gone through part by part.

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

.. comp_req:: A binding taking the workflow's argument is read in the place of a source
   :id: CREQ_READER_READS_ARGUMENT
   :derived_from: FEAT_ARGUMENT_PART_BY_PART
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a binding's table holds argument as true, Topology reader shall read it as taking the workflow's argument from no source, with any each and what goes beside that but rounds, and refuse at its place any other key.

   ``DEC_ARGUMENT_TAKEN_PART_BY_PART``. ``goes_on``, ``most`` and ``failed`` are
   read as beside a source; ``rounds`` go round the step making the list, which
   an argument has none of. Without ``each`` it says what a parameter no binding
   names is, and may carry a ``label``. ``argument = false`` is refused: such a
   binding names a source.

   Failure modes:

   - **Read as a binding of an instance named by no name**, waited for for ever.
   - **A source beside it passed over**, and which of the two is taken nowhere
     said.

.. comp_req:: A binding taking the workflow's argument is written back
   :id: CREQ_WRITER_WRITES_ARGUMENT
   :derived_from: FEAT_ARGUMENT_PART_BY_PART
   :allocated_to: COMP_TOPOLOGY_WRITER
   :ears_pattern: event
   :statement: When Topology writer writes a definition, Topology writer shall write a binding taking the workflow's argument as argument in the place of a source, keep an unchanged one as written, and refuse one that names a source too.

   Failure modes:

   - **Written as a binding of a name that is empty.**
   - **What goes with a source alone dropped** beside it, without a word.

.. comp_req:: A parameter taking the workflow's argument is given it on every pass
   :id: CREQ_SCHEDULER_GIVES_ARGUMENT_PARTS
   :derived_from: FEAT_ARGUMENT_PART_BY_PART
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When an instance's binding takes the workflow's argument part by part, Run scheduler shall give the instance the argument's parts on each pass its other inputs come on, as it gives those of a list another instance made.

   An argument is there from the start and pairs with every pass, so an
   instance in a loop goes through it again on each
   (``CREQ_SCHEDULER_GIVES_EACH_PART``).

   Failure modes:

   - **Its passes paired with the loop's**, and the workflow refused, or the
     list gone through on the first pass alone.
   - **Waited for as an instance's output**, and the run ending able to go no
     further.

.. comp_req:: A run given no list where it takes one does not start
   :id: CREQ_RUN_REFUSES_ARGUMENT_NOT_A_LIST
   :derived_from: FEAT_ARGUMENT_NOT_A_LIST_REFUSED, FEAT_ARGUMENT_PART_BY_PART
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: unwanted
   :statement: If the argument of a parameter taken part by part is a text or holds a part of another type, then Workflow run shall refuse to start naming the parameter, its type and which of the two it was given.

   Beside the other faults of a run's arguments, all told at once
   (``CREQ_RUN_REFUSES_UNFILLED_SIGNATURE``): the parameter is one nothing
   binds, whether or not a binding says so. A record holding such an argument
   is refused on resume as its start would be
   (``CREQ_RECORD_REFUSES_WHAT_START_REFUSES``).

   Failure modes:

   - **The parameter taken for a bound one**, its argument then refused as
     matching nothing.
   - **A list of none refused.** It is one.

.. comp_req:: The texts given for a parameter taken part by part are made one list
   :id: CREQ_RUNNER_TEXTS_A_LIST
   :derived_from: FEAT_ARGUMENT_PART_BY_PART
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a person gives texts for a parameter whose argument is taken part by part, Runner shall supply the run one list of them in the order given, each text exactly an item of the parameter's type.

   ``DEC_EACH_ARGUMENT_TEXT_AN_ITEM``. What a step hands to an invoked workflow
   is no person's text and is given as it is.

   Failure modes:

   - **A text split**, or trimmed.
   - **A step's text made an item**, and a workflow handed no list running
     once on all of it.

.. comp_req:: A step handing in no list where its workflow takes one fails
   :id: CREQ_RUNNER_FAILS_A_STEP_HANDING_NO_LIST
   :derived_from: FEAT_ARGUMENT_NOT_A_LIST_REFUSED
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If the workflow a step invokes takes an input of it part by part and is given no list for that, then Runner shall fail the step naming the workflow and the parameter and what it was given, nothing counted as spent.

   What a step made is known once it is run, so this is no fault of the
   documents: the step fails as one whose workflow failed does
   (``CREQ_RUNNER_SETTLES_INVOKED_ENDING``), and its ``failed`` may keep it.

   Failure modes:

   - **The whole run refused** in its middle, as one that could not start.
   - **What the invoked run was given to spend counted**, though it ran
     nothing.

.. comp_req:: What a step was given is given to whoever reads that input of it
   :id: CREQ_SCHEDULER_GIVES_AN_INPUT
   :derived_from: FEAT_INPUT_OF_ANOTHER_STEP
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: event
   :statement: When an activation's input is bound to an input of another instance, Run scheduler shall give it the context that instance was given for that input on the pass whose output it would be given.

   The very context, by reference, once that instance's pass has been made: on
   the passes it ended at the ending named, beside a declared first context, as
   one of several sources, and from off a cycle run in rounds that of the last
   pass once they have ended. It was given it by any binding, by an argument or
   as a first context. A cycle closed through an input is found as one through
   an output is.

   Failure modes:

   - **Given before the instance has run**, and round a loop that of the pass
     before.
   - **The input of another pass given**, beside that pass's output.
   - **A cycle through an input missed**, its steps waiting for one another.
   - **A copy given**, a context no step made (``STKH_PROVENANCE``).

.. comp_req:: The input a step takes part by part is given whole
   :id: CREQ_SCHEDULER_GIVES_THE_WHOLE_LIST
   :derived_from: FEAT_INPUT_OF_ANOTHER_STEP
   :allocated_to: COMP_RUN_SCHEDULER
   :ears_pattern: state
   :statement: While an instance takes an input part by part, Run scheduler shall give whoever reads that input of it the whole list of the pass and never a part.

   ``DEC_INPUT_TAKEN_BY_PARTS_IS_ITS_LIST``: all of it, where a part stopped
   it, where it was taken no further than its ``most``, and where it has no
   part and the instance never ran; at whichever ending is named of those made
   on that pass. The instance's other inputs beside it are those of the pass.

   Failure modes:

   - **The last part given**, as the last activation was given it.
   - **Nothing given of an empty list**, no activation having been given
     anything, and its reader waiting for ever.
   - **The parts taken given for the list** where some were left.

.. comp_req:: A run ends with an input of the step it ends at
   :id: CREQ_RUN_ENDS_WITH_AN_INPUT
   :derived_from: FEAT_RUN_ENDS_WITH_AN_INPUT
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When a run reaches an ending naming an input of its instance, Workflow run shall end with the context that instance was given for that input on the pass reaching it.

   Reached as an ending with an output is (``CREQ_RUN_ENDS_AT_AN_ENDING``).

   Failure modes:

   - **The output given**, what a judge said where the thing judged is asked.
   - **The input of an earlier pass given.**

.. comp_req:: An ending's input is read beside its instance
   :id: CREQ_READER_READS_ENDING_INPUT
   :derived_from: FEAT_RUN_ENDS_WITH_AN_INPUT
   :allocated_to: COMP_TOPOLOGY_READER
   :ears_pattern: event
   :statement: When a workflow's ending is a table holding input and no branch, Topology reader shall read the input of its instance that the run ends with.

   Beside ``ending`` or alone, and beside ``label``. Whether the instance is a
   router, which ends on a branch, and declares that input is the validator's
   to say.

   Failure mode:

   - **The input passed over**, the run then ending with the output.

.. comp_req:: An ending's input is written beside its instance
   :id: CREQ_WRITER_WRITES_ENDING_INPUT
   :derived_from: FEAT_RUN_ENDS_WITH_AN_INPUT
   :allocated_to: COMP_TOPOLOGY_WRITER
   :ears_pattern: event
   :statement: When Topology writer writes a workflow ending with an input of its instance, Topology writer shall write that input beside the instance and refuse it beside a router's branch.

   Failure modes:

   - **The input dropped**, the ending written as its instance's name alone.
   - **Written beside a branch**, which has its own, one of the two lost.

.. comp_req:: An input taken in rounds is read by nothing
   :id: CREQ_VALIDATOR_INPUT_NOT_IN_ROUNDS
   :derived_from: FEAT_INPUT_AMISS_REFUSED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If a binding takes the input that an instance takes part by part in rounds, then Wiring validator shall report a defect naming that binding and saying why no list pairs with the results.

   ``DEC_INPUT_TAKEN_BY_PARTS_IS_ITS_LIST``. Any other input of that instance,
   and of any other on its cycle, is read once the rounds have ended.

   Failure modes:

   - **Let through**, each result of an earlier round beside another's item.
   - **Another input of that instance refused**, a question asked in rounds
     lost to the step answering it.

.. comp_req:: An ending names an input a run could end with
   :id: CREQ_VALIDATOR_ENDING_INPUT_FITS
   :derived_from: FEAT_INPUT_AMISS_REFUSED
   :allocated_to: COMP_WIRING_VALIDATOR
   :ears_pattern: unwanted
   :statement: If an ending names an input that its instance's node type does not declare or its instance takes in rounds, then Wiring validator shall report a defect naming that ending and that input.

   An ending on a router with an input and no branch is refused as naming a
   router alone (``CREQ_VALIDATOR_ENDINGS_RESOLVE``), and two endings on one
   ending of an instance as one another names, whatever the input.

   Failure modes:

   - **A misspelt input let through**, a run never ending there.
   - **Two endings told apart by the input alone let through**, a run reaching
     both at once.

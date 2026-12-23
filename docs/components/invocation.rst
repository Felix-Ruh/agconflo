===========================================
Components of invoking a workflow as a node
===========================================

The requirements ``ARCH_INVOCATION`` allocates to the six existing components
it divides invoking a workflow between: the workflow run and the run record
in ``agconflo-core``, the script host in ``agconflo-lua``, the project reader
and the runner in ``agconflo-runner``, and the command line. Each title is the
grammatical subject of the requirements allocated to it, as the gate in
``scripts/gates`` holds.

.. comp_req:: Each activation offered carries its number in the run
   :id: CREQ_RUN_NUMBERS_ACTIVATIONS
   :derived_from: FEAT_INVOKED_RECORD_SCOPED, FEAT_INVOKED_RESUMED
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: ubiquitous
   :statement: Workflow run shall number each activation it offers with the count of activations the run has spent once it is offered.

   What names the step an invoked run is recorded under
   (``DEC_INVOKED_RECORD_BESIDE_ITS_STEP``). The count includes the activation
   itself and anything reported spent elsewhere before it. An outstanding
   activation offered again, as a resumed run offers it, is the same
   activation, counted once, with the same number.

   Failure modes:

   - **The number taken before the activation is counted**: the first
     activation numbered 0, and the number of one step the same as the
     previous step's when nothing was spent between them.
   - **An activation offered again numbered again**: a resumed run looks for
     its invoked run's record under a number it never had, and starts it
     afresh.
   - **A call's activation numbered as its caller's**: two steps of one
     activation share a number, and the second invocation finds the first's
     record.

.. comp_req:: Activations spent elsewhere for an activation count against the run's budget
   :id: CREQ_RUN_COUNTS_ELSEWHERE
   :derived_from: FEAT_INVOKED_BUDGET_SHARED, FEAT_INVOKED_RECORD_SCOPED
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When its caller reports activations spent elsewhere for the outstanding activation, Workflow run shall count them against the run's budget and keep them with the place its caller names for them.

   ``DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION``. The place is text the run keeps and
   does not read; the runner names the invoked run's record with it. Reported
   with nothing outstanding, it is refused and nothing is counted.

   Failure modes:

   - **Counted into the next activation's number but not the budget**, or the
     reverse: a run that spends past its budget, or one that stops at a
     budget it was within.
   - **Kept apart from the activation it was spent for**: a reader of the
     record cannot tell which step the invoked run performed.
   - **Accepted with nothing outstanding**: activations counted against no
     step.

.. comp_req:: A budget that ran out elsewhere ends the run over its budget
   :id: CREQ_RUN_ENDS_OVER_BUDGET_ELSEWHERE
   :derived_from: FEAT_INVOKED_BUDGET_SHARED
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When its caller reports that the budget ran out while the outstanding activation was performed elsewhere, Workflow run shall end the run as over its budget.

   An invoked run that spent all its invoking run had left has no result for
   the step, and the invoking run is out of budget as well
   (``DEC_INVOKED_ENDING_SETTLES_THE_STEP``). The ending is the one a run
   reaching its budget itself has, carrying its budget.

   Failure modes:

   - **The run ended as failed** instead: a runaway recursion reported as a
     broken node.
   - **Accepted with nothing outstanding.**

.. comp_req:: A record holds what was spent elsewhere and replays it
   :id: CREQ_RECORD_HOLDS_ELSEWHERE
   :derived_from: FEAT_INVOKED_BUDGET_SHARED, FEAT_INVOKED_RESUMED, FEAT_INVOKED_RECORD_SCOPED
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: ubiquitous
   :statement: Run record shall write the activations reported spent elsewhere for an activation with the place named for them and report them to the run it resumes in the activation they were reported for.

   An event of its own kind among the events of a record, in the order
   accepted. The record's version moves from 5 to 6, since a reader of
   version 5 would refuse the new event rather than count it, and this module
   reads the version it writes.

   Failure modes:

   - **Replayed outside the activation it was spent for**: a resume refused as
     a record whose spent count disagrees with its events.
   - **The place lost** on the way through the record.
   - **The version left at 5**, so a record holding the new event claims a
     version that cannot hold it.

.. comp_req:: An answer from elsewhere reports what was spent before it
   :id: CREQ_HOST_REPORTS_SPENT_WITH_ANSWER
   :derived_from: FEAT_INVOKED_BUDGET_SHARED
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When the awaited step is answered with activations spent elsewhere, Script host shall report them and their place to the run before it reports the answer.

   Before, so that the step's output is accepted with the spending already
   counted, and an output that completes the run completes it rather than
   being refused for a budget.

   Failure modes:

   - **Reported after the answer**, to an activation no longer outstanding,
     and refused.
   - **Dropped when the answer is refused**, as a context for a router's step
     is: then nothing at all is reported, the refusal is handed back, and the
     record is as it was.

.. comp_req:: A step answered as failed ends the run with that step failed
   :id: CREQ_HOST_FAILS_ANSWERED_STEP
   :derived_from: FEAT_INVOKED_FAILURE_FAILS_STEP
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When the awaited step is answered as failed, Script host shall end the run with that step's instance failed carrying the reason its caller gave, unless the failure is its own and its item's binding or its instance takes it.

   Restated by ``DEC_CHANGE_HOST_FAILS_ANSWERED_STEP``: such a failure is
   reported to the run as the item's (``CREQ_HOST_TAKES_ITEM_FAILURE``), and
   a record is handed over after it, holding it and what was spent for it.

   The first answer to a step that is not an output: until now a person and
   a tool always answered with one. The failure is a script failure of its
   own kind, carrying the caller's text exactly, so the ending says which
   instance and why, as a failing script's does.

   What was spent for the step is reported to the run first, and no record is
   handed over after it, as for any failing activation.

   Failure modes:

   - **The reason changed or dropped**: a failure saying nothing of which
     invoked node failed.
   - **The run going on** past a failed step.
   - **A record handed over after it**, holding the spending, which a resume
     would count a second time.

.. comp_req:: A step answered as out of budget ends the run over its budget
   :id: CREQ_HOST_ENDS_ANSWERED_OVER_BUDGET
   :derived_from: FEAT_INVOKED_BUDGET_SHARED
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When the awaited step is answered as having run out of the budget handed on for it, Script host shall report what was spent for it and end the run as over its budget.

   No record is handed over after it, as none is after any activation that
   fails: the last one handed over stays the run's, the step still awaited
   in it, so that a resume settles the step again and its spending is counted
   once.

   Failure modes:

   - **Ended as a failure** of the step.
   - **A record handed over after it**, holding the spending: a resume reports
     the spending again and counts it twice.

.. comp_req:: A manifest gives the node types workflows perform, every manifest reached read once
   :id: CREQ_PROJECT_READS_WORKFLOWS
   :derived_from: FEAT_INVOKED_PERFORMED
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: event
   :statement: When a manifest is read, Project reader shall give the node types it names under workflows with the project each one names, reading every manifest so reached once.

   ``DEC_INVOKED_NAMED_IN_THE_MANIFEST``: a ``workflows`` table beside
   ``scripts``, ``persons`` and ``tools``, each key a node type and each value
   a manifest's path relative to the naming manifest. A manifest is the same
   one when its path resolves to the same file, so a workflow invoking itself,
   or one invoking it, is read once and the reading ends. Such a node type is
   handed to the scripted run as one a person performs, as a tool's is.

   A manifest reached that cannot be read is refused as the manifest itself
   would be (``CREQ_PROJECT_REFUSES_UNREADABLE``), naming its path as the
   naming manifest gives it.

   Failure modes:

   - **A path resolved against the working directory** rather than the naming
     manifest's.
   - **Reading that does not end** on a manifest invoking itself.
   - **A manifest reached twice read twice**, so two node types performed by
     one workflow hold two projects that can differ.

.. comp_req:: An invocation that does not match its workflow's signature is refused
   :id: CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION
   :derived_from: FEAT_INVOKED_MISMATCH_REFUSED
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: unwanted
   :statement: If a node type a manifest names under workflows is undeclared or performed otherwise too or does not match that workflow's signature, then Project reader shall refuse the manifest naming the node type and the mismatch.

   ``DEC_FILLS_SAID_WHERE_NAMES_DO_NOT``. They match when each parameter fills
   exactly one unbound parameter of the invoked workflow, of the parameter's
   type, as its entry says (``CREQ_PROJECT_READS_FILLS``) or the only one of
   the instance it is named as; when every unbound parameter of that workflow
   is so filled; when the node type's output is of the type of that workflow's
   designated output; and when it declares the endings that workflow names,
   in any order (``DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE``). The signature is every parameter of
   the invoked workflow's instances that nothing binds
   (``DEC_SIGNATURE_WITH_ENDINGS``), and its output the type the
   node type of its designated instance declares. A workflow designating no
   output, or several, is refused by its own wiring check before this one is
   asked. Every mismatch of a manifest is named, not only the first, and
   those of the node type's globals beside them
   (``CREQ_PROJECT_REFUSES_MISMATCHED_GLOBALS``).

   Failure modes:

   - **A parameter filling an instance with two unbound parameters** taken for
     the first of them.
   - **A type compared by its rendering** rather than its name.
   - **An unfilled parameter of the signature** found only when the invoked
     run is started, which refuses it after every step before it was paid for.
   - **A node type named under workflows and under scripts** run by one of the
     two without a word.

.. comp_req:: A step a workflow performs is answered with that workflow's result
   :id: CREQ_RUNNER_PERFORMS_INVOKED
   :derived_from: FEAT_INVOKED_PERFORMED
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a run awaits a step of a node type its manifest names under workflows, Runner shall run that workflow with each input's text for the instance its parameter names and answer the step with its result's text.

   ``DEC_WORKFLOW_PERFORMED_BY_THE_RUNNER``.
   The instance a parameter names is the one it fills, by its own name or as
   its entry's ``fills`` says (``CREQ_PROJECT_READS_FILLS``). Each text
   crosses in a context
   of the type both workflows were checked to declare
   (``CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION``), with the parts it has
   (``CREQ_RUNNER_CARRIES_PARTS``). A step a model called is performed the
   same way.

   Failure modes:

   - **An input's text changed** on the way in, or the result's on the way
     out.
   - **An argument given to an instance of the same name in the invoking
     workflow** rather than the invoked one.
   - **A step a model called** handed back to the person instead.

.. comp_req:: An invoked run's record is kept beside the invoking run's and named with the step's answer
   :id: CREQ_RUNNER_INVOKED_RECORD
   :derived_from: FEAT_INVOKED_RECORD_SCOPED
   :allocated_to: COMP_RUNNER
   :ears_pattern: ubiquitous
   :statement: Runner shall keep each invoked run's record in a folder beside the invoking run's record named after it and in a file named by the invoking step's number and instance, and name that file with the step's answer.

   ``DEC_INVOKED_RECORD_BESIDE_ITS_STEP``: for ``run.toml``, the folder
   ``run.toml.invoked`` and the file ``4-repro.toml`` for the fourth
   activation, an instance ``repro``. The name given with the answer is the
   file's path relative to the folder the invoking record is in. The file is
   held as any record file is, for one run at a time.

   Failure modes:

   - **A file named by the instance alone**: the second invocation of one
     instance finds the first's record and is answered with its result.
   - **An absolute path named with the answer**: a run folder moved elsewhere
     names records that are not there.
   - **A file written without the invoking run's record held.**

.. comp_req:: An invoked run that has a record is resumed, not started again
   :id: CREQ_RUNNER_RESUMES_INVOKED
   :derived_from: FEAT_INVOKED_RESUMED
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a run awaits a step whose invoked run already has a record, Runner shall resume that run from its record and not start it again.

   A run interrupted inside an invoked run, or after the invoked run ended
   and before the step's answer was kept, comes back awaiting the same step
   with the same number; its invoked run's record is where it was left. An
   invoked run already ended gives its ending again at once, and the step is
   settled by it.

   Failure modes:

   - **The invoked run started again over its own record**, which the
     record keeper refuses, ending the resume.
   - **An ended invoked run run again** rather than read.

.. comp_req:: An invoked run is given the budget left and its spending is reported with the answer
   :id: CREQ_RUNNER_HANDS_ON_THE_BUDGET
   :derived_from: FEAT_INVOKED_BUDGET_SHARED
   :allocated_to: COMP_RUNNER
   :ears_pattern: ubiquitous
   :statement: Runner shall start an invoked run with no budget where its invoking run has none and otherwise with what that run has left or the invoked manifest's budget when smaller, and report every activation it spent with the step's answer.

   ``DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION``. What the invoking run has
   left is its budget less the number of the step, which counts every
   activation it has spent, the step included. A resumed or answered run's
   budget is the one its record holds. What the invoked run spent includes
   what its own invoked runs spent, since each was reported to it.

   Revised under ``DEC_CHANGE_RUNNER_HANDS_ON_NO_BUDGET``: it had always
   handed on a budget.

   Failure modes:

   - **The invoked run given the whole budget**, so a workflow invoking itself
     is stopped by nothing.
   - **The step itself counted twice**, once as the step and once more in
     what is handed on.
   - **The invoked manifest's budget applied where the run has none.** The
     count the maintainer ruled out, one level down.
   - **A resumed run's budget taken from the mapping** rather than its record:
     its invoked runs held to a budget the run itself is not, or the reverse.
   - **A failed invoked run's spending read from its last record alone**,
     which a run hands over before the activation it fails on, and that
     activation, with what any run it was invoking spent, never counted
     (``EVD_ITEM_FAILURE_KEPT_BUILT``). Counted since as a resume would count
     it: the activation it stopped in, and what a workflow performing that
     spent, as its run was counted when it ended.

.. comp_req:: How an invoked run ended settles the step that invoked it
   :id: CREQ_RUNNER_SETTLES_INVOKED_ENDING
   :derived_from: FEAT_INVOKED_FAILURE_FAILS_STEP, FEAT_INVOKED_BUDGET_SHARED
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If an invoked run ends without its result, then Runner shall answer the invoking step as out of budget when the budget handed on to that run ran out and as failed saying how the run ended otherwise.

   ``DEC_INVOKED_ENDING_SETTLES_THE_STEP``. The failure names the invoked
   workflow by its file, from the folder of the run's first manifest
   (``DEC_INVOKED_NAMED_BY_ITS_FILE``), and the ending: the instance and its
   failure, the instances that never activated, or the budget of its own it
   stopped at.

   Failure modes:

   - **The step answered with the failure's text** as if it were a result.
   - **A budget of the invoked manifest's own taken for the one handed on**,
     ending the invoking run as over budget when only the invoked workflow's
     guard was reached.
   - **Each workflow named from another folder**, and a failure passed up
     through several invocations that no one folder resolves
     (``EVD_NESTED_FAILURE_NAMES_PATHS_AS_WRITTEN``).
   - **A workflow named at every run of it a failure comes up through**, 185
     times before the reason (``DEC_NESTED_FAILURE_TOLD_ONCE``).

.. comp_req:: A step whose run's record cannot be kept fails for the whole run
   :id: CREQ_RUNNER_FAILS_A_STEP_WITHOUT_A_RECORD
   :derived_from: FEAT_NESTING_ENDS_AT_A_FAILED_STEP
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If the record of a run that a step invokes cannot be kept, then Runner shall fail that step as the whole run's failure naming the workflow, the record, how deep the run is nested and why, with nothing counted as spent for it.

   ``DEC_NESTING_ENDS_WHERE_NO_RECORD_FITS``. Known before the run is started,
   as its record file is held first. The record is named as the step's answer
   would name it, by its folder and its file: its whole path is as long as a
   path may be. A record found there is another matter: its run is resumed
   (``CREQ_RUNNER_RESUMES_INVOKED``).

   Failure modes:

   - **The run refused**, with the status of one that ran nothing.
   - **Taken as the step's own failure**, by a workflow that keeps those, so
     that every level goes on and the run completes on nothing.
   - **The invoked run started without a record**, and nothing to resume it
     from.
   - **The reason left out**, and a folder nobody may write taken for a
     workflow without end.

.. comp_req:: A run invoked at any depth takes the stack that one run takes
   :id: CREQ_RUNNER_NESTS_WITHOUT_STACK
   :derived_from: FEAT_NESTING_ENDS_AT_A_FAILED_STEP, FEAT_INVOKED_PERFORMED
   :allocated_to: COMP_RUNNER
   :ears_pattern: ubiquitous
   :statement: Runner shall perform, resume and answer a run invoked at any depth on no more of its thread's stack than one invoked by the run a person asked for.

   ``DEC_NESTED_RUNS_IN_A_LIST``. A stack that runs out ends the process, and
   neither a record nor an exit status of the command line says why
   (``EVD_SELF_INVOCATION_WITHOUT_A_BUDGET_OVERFLOWS``).

   Failure modes:

   - **Each run performed inside the call performing the one above it.**
   - **A walk down the records of the tree that calls itself**: to find the
     step awaited, or the lists taken short.

.. comp_req:: A step awaited inside an invoked run is handed back named by its path
   :id: CREQ_RUNNER_INVOKED_STEP_AWAITED
   :derived_from: FEAT_INVOKED_PERSON_STEP
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When an invoked run awaits a step, Runner shall hand back that step named by the path of instances leading to it and take an answer naming that path as that step's.

   A person's step and a tool step the engine could not perform alike: the
   path is the invoking step's instance, then the invoked run's, separated by
   ``/``, one more for each level. A route a router's step may take is handed
   back with it, as for a step of the invoking run. An answer naming any other
   path is refused as an answer for a step the run does not await.

   Failure modes:

   - **A step inside named by its own instance alone**, which an answer would
     give to an instance of the same name in the invoking run.
   - **An answer reaching the invoked run and its result not reaching the
     invoking step** in the same answer.

.. comp_req:: An invoked run's tool steps and invocations are performed as the invoking run's are
   :id: CREQ_RUNNER_INVOKED_TOOLS
   :derived_from: FEAT_INVOKED_PERFORMED
   :allocated_to: COMP_RUNNER
   :ears_pattern: ubiquitous
   :statement: Runner shall perform the tool steps and invocations of an invoked run as it performs its invoking run's, under the same grants and with the same model map.

   ``DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN``. So a run invoking a workflow
   that invokes another is performed level by level, each settling the step
   above it. Which containers an invoked run's tools use is
   ``CREQ_RUNNER_STEPS_IN_THEIR_RUNS_CONTAINERS``'s to say. Changed by
   ``DEC_CHANGE_RUNNER_INVOKED_TOOLS``.

   Failure modes:

   - **A tool step of an invoked run handed back to the person** as if no tool
     performed it.
   - **Other grants or another model map for the invoked run**, so the person
     is asked a second time, or its tools reach what the run's were not given.

.. comp_req:: Every workflow a run may invoke is checked before anything runs
   :id: CREQ_RUNNER_CHECKS_INVOKED
   :derived_from: FEAT_INVOKED_MISMATCH_REFUSED, FEAT_TOOL_UNGRANTED_REFUSED
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a run is checked or started, Runner shall find the wiring defects and script faults of every workflow its manifest reaches and every tool of theirs the grants do not provide for before any node runs.

   ``agconflo check`` names each, with the manifest it belongs to; a start is
   refused on the first workflow found faulty, naming it.

   Failure modes:

   - **Only the invoking workflow checked**, and a defect of an invoked one
     found when its step is reached.
   - **A tool of an invoked workflow left out** of what the grants are held to.

.. comp_req:: A step inside an invoked run is printed and answered by its path
   :id: CREQ_COMMAND_NAMES_INVOKED_STEP
   :derived_from: FEAT_INVOKED_PERSON_STEP
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: event
   :statement: When a run awaits a step inside an invoked run, Command line shall print the step's path as its instance and take that path given as the instance of an answer as the step it answers.

   Failure modes:

   - **The invoked step's own instance printed**, and a person answering it
     reaching an instance of the same name in the invoking run.

.. comp_req:: An invoked run is given the step's inputs, and the step its result, with their parts
   :id: CREQ_RUNNER_CARRIES_PARTS
   :derived_from: FEAT_INVOKED_PARTS_KEPT
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When it starts a run of an invoked workflow, Runner shall give it each of the invoking step's inputs made anew from that run's own source of identifiers and answer the step with the context the run ends with.

   ``DEC_PARTS_ACROSS_AN_INVOCATION``: the inputs its parameters name and the
   globals it needs (``CREQ_RUNNER_HANDS_ON_GLOBALS``) alike, each made anew
   (``CREQ_VALUE_MADE_ANEW``), and what the run ends with at an ending too.
   That one the script host makes anew (``CREQ_HOST_MAKES_ELSEWHERE_ANEW``). A
   step's failure read in place of its output is a text of another type than
   the parameter's and is given as one of that; one the run ends with, given
   back by a router's branch (``CREQ_RUN_ENDS_ON_A_BRANCH``), answers the step
   as a text of the type the step declares. A run that has a record is
   resumed with what its record holds, a text where the engine that began it
   handed on the text alone.

   Failure modes:

   - **A failure given under its own type**: the invoked run is refused for an
     argument of a type its signature does not declare.
   - **A failure answering the step under its own type**: the step fails for
     an output it does not declare, though the run it invoked ended well.
   - **An input's text given alone**: a script inside reading its parts finds
     none and is told nothing.
   - **An input given as it is**, under the invoking run's identifiers, which
     the invoked run's source issues again.
   - **A global given as its text** where a parameter keeps its parts.
   - **An input given anew to a run resumed from its record**, in place of the
     one it holds.
   - **The result's text answering the step**: a list made inside is refused
     where it is taken part by part.

.. comp_req:: A step answered with a context made elsewhere has one like it as its output
   :id: CREQ_HOST_MAKES_ELSEWHERE_ANEW
   :derived_from: FEAT_INVOKED_PARTS_KEPT
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When the awaited step is answered with a context made elsewhere, Script host shall report as its output that context made anew from the resumed run's source of identifiers.

   ``DEC_PARTS_ACROSS_AN_INVOCATION``. The source a resumed run goes on with
   comes back inside the host's call (``DEC_TOOL_ANSWER_MADE_BY_THE_HOST``),
   so what its caller made is from another one. Making it anew keeps its type
   and its parts (``CREQ_VALUE_MADE_ANEW``); one of another type than the step
   declares is refused by the run, as any output is. The ending its caller
   names goes with it (``CREQ_RUNNER_PASSES_THE_INVOKED_ENDING``).

   Failure modes:

   - **Reported as it was made**: under an identifier the run holds already,
     and refused, or under one the run's source issues again later.
   - **Its text alone made the output**: a list made elsewhere has no item.
   - **A source running out part way**: the step completed with less than was
     made, or a record handed over for a step that failed.

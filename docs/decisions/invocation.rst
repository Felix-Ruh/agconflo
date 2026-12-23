==========================================
Decisions on invoking a workflow as a node
==========================================

How a workflow is invoked as a node of another (``STKH_WORKFLOW_AS_NODE``):
who performs it, how a manifest names it, what crosses between the two runs,
where the invoked run's record is kept, how the budget is shared, and what an
invoked run that does not complete does to the step that invoked it.

The need was shown by a development workflow (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``).
The single-issue workflow of 2026-12-12 has seven stages, two of which hold a
retry loop and are used many times in one run, and the engine could not nest
them, so a shell script started one run for each stage and each item. The
stakeholder requirement had said since the start what invoking needs: a
signature, the invoked activations shown under the invoking one, and the
budget as the valve against recursion.

.. dec:: A workflow invoked as a node is performed by the runner as it answers a person's step
   :id: DEC_WORKFLOW_PERFORMED_BY_THE_RUNNER
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_90
   :supported_by: EVD_ANSWER_COST_FLAT
   :statement: Agconflo shall perform a node type that a workflow performs as a step the runner is handed and answers with the result of a run of that workflow.

   ``DEC_RUN_IS_DRIVEN`` gives performing an activation to the caller, and
   ``DEC_TOOL_PERFORMED_BY_THE_RUNNER`` made a tool one more thing the caller
   answers a step with. A workflow is a third: the runner is handed the step
   as a person's, runs the invoked workflow as a run of its own, and answers
   the step with its result. Everything a step is comes with it, as it did
   for a tool: the answer is an output of the run, recorded, and never
   performed again once recorded; a model calls such a node type as it calls
   any other (``DEC_CALL_IS_AN_ACTIVATION``). Answering from outside the run
   was measured costing nothing that matters (``EVD_ANSWER_COST_FLAT``).

   Two alternatives lost. Sub-runs inside the core would have the core hold
   several runs, each with its clock, its identifier source and its budget,
   and drive one from inside another: the driving ``DEC_RUN_IS_DRIVEN`` keeps
   out of it. And ``agconflo-lua`` reads no manifest and holds no grants or
   containers, while an invoked workflow's own tools need both.

.. dec:: Which node types a workflow performs is named in the manifest
   :id: DEC_INVOKED_NAMED_IN_THE_MANIFEST
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_90
   :statement: Agconflo shall take the node types that workflows perform, and the manifest of each workflow, from a workflows table of the manifest beside its scripts, persons and tools.

   The manifest already says what performs every node type
   (``DEC_RUN_FROM_A_MANIFEST``, ``DEC_TOOLS_NAMED_IN_THE_MANIFEST``), and a
   workflow is one more answer to the same question. Its value is the path of
   the invoked workflow's manifest, relative to the manifest naming it, as
   every path in a manifest is.

   Every manifest reachable this way is read once, by the path it resolves to,
   so a workflow may invoke itself or one that invokes it: the recursion is
   the budget's to stop (``STKH_STEP_BUDGET``'s body) where the run has one
   and the person's where not (``STKH_STEPS_BOUNDED_BY_COST``), at the latest
   its records' (``DEC_NESTING_ENDS_WHERE_NO_RECORD_FITS``), and reading does
   not loop. A manifest reached that cannot be read refuses the run that
   reaches it, as its own manifest would.

   Naming the workflow in the workflow document or in the node type document
   was the alternative. Both are kept free of file paths, and what performs a
   node type is the manifest's to say for scripts, persons and tools alike.
   Copying the invoked workflow's documents into the invoking one was the
   other, and is the copying that drifts, which is why the stakeholder
   requirement exists.

.. dec:: Each parameter of an invoking node type names the instance whose unbound parameter it fills
   :id: DEC_PARAMETER_NAMES_ITS_INSTANCE
   :dec_status: superseded
   :decided_on: 2026-12-12
   :decided_in: PR_90
   :supported_by: EVD_RUN_ENTRY_NAME_SHARED
   :statement: Agconflo shall fill the signature of an invoked workflow by taking each parameter of the invoking node type as the name of the instance of that workflow whose one unbound parameter it fills.

   A workflow's signature is the parameters nothing in it binds, each a pair
   of an instance and a parameter (``DEC_SIGNATURE_IS_WHAT_NOTHING_BINDS``,
   ``DEC_ARGUMENTS_PER_PARAMETER``), and the invoking node type declares
   parameters by name alone. A parameter names the instance it fills, which
   must have exactly one parameter nothing binds, of the same type
   (``DEC_CONTEXT_TYPING``). Every pair of the signature must be filled, by
   exactly one parameter, and the node type's output must be of the type of
   the invoked workflow's designated output. Each mismatch refuses the run
   before any node runs, and ``agconflo check`` names it.

   Matching by parameter name was the alternative, and two instances of one
   node type share their parameter names (``EVD_RUN_ENTRY_NAME_SHARED``): the
   reason runs take their arguments by instance and parameter. A mapping
   written in the manifest was the other. It says the same as the names for
   the shape every workflow here has, pass-through instances of one parameter
   each, and it is added the day a workflow is shown to need an instance with
   two parameters filled from outside.

.. dec:: Text crosses between an invoking run and the run it invoked
   :id: DEC_TEXT_ACROSS_AN_INVOCATION
   :dec_status: superseded
   :decided_on: 2026-12-12
   :decided_in: PR_90
   :statement: Agconflo shall give an invoked workflow the text of each input of the invoking step as the argument its parameter fills, and answer the invoking step with the text of the invoked run's result.

   Each side keeps its own identifiers. An identifier names one context in
   one run, and a run resumes with a source continuing from its own recorded
   position (``DEC_RECORD_CARRIES_THE_SOURCE``), so a context made by the
   invoked run carries identifiers the invoking run's source may issue again.
   Text is what a person's answer and a tool's are, and an argument given
   from the command line already is (``DEC_ARGUMENTS_AS_TEXT_PER_PARAMETER``).

   Provenance is not lost but chained. The invoking step's recorded answer
   names the invoked run's record (``DEC_INVOKED_RECORD_BESIDE_ITS_STEP``),
   whose arguments are the texts given, and whose result is the context the
   answer's text came from, with everything it was made from.

   Handing the contexts themselves across was the alternative. It needs both
   runs to share one source, which needs the invoking run to know where the
   invoked one left it: the core knowing about invocation, the option
   ``DEC_WORKFLOW_PERFORMED_BY_THE_RUNNER`` rejected. A workflow shown to need
   the parts of an invoked result rather than its text is the evidence that
   would reopen it.

   Superseded by ``DEC_PARTS_ACROSS_AN_INVOCATION``, which keeps each side's
   identifiers its own and has the parts cross with the text.

.. dec:: An invoked run's record is a file of its own beside the invoking run's
   :id: DEC_INVOKED_RECORD_BESIDE_ITS_STEP
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_90
   :supported_by: EVD_CALL_ANSWER_COST_LINEAR
   :statement: Agconflo shall keep the record of an invoked run in a file of its own in a folder beside the invoking run's record and named after it, the file named by the number and instance of the invoking step.

   For a record ``run.toml`` the folder is ``run.toml.invoked``, and the step
   that is the fourth activation of the run, of the instance ``repro``, has
   its invoked run recorded in ``4-repro.toml`` there. A run that invoked
   others has a folder of its own beside its own record, so the tree of runs
   is a tree of folders, and a person finds the activations of an invoked
   workflow under the step that invoked it (``STKH_WORKFLOW_AS_NODE``'s
   body). The invoking step's recorded answer names the file as well.

   The number is the count of activations the invoking run had spent when it
   offered the step, the step itself included. It does not change while the
   step is awaited, and a resumed run offers the step again counted once, so
   a resume finds the record it left. The runner writes these files only
   while it holds the invoking run's record (``DEC_ANSWER_ONCE_BY_THE_KEEPER``).

   One file holding every run of the tree was the alternative. It stops being
   a record that a run is resumed from as it is, every reader has to take it
   apart, and since a record is written whole after each output
   (``DEC_RECORD_WRITTEN_WHOLE``), growing by about 2.8 kB a call
   (``EVD_CALL_ANSWER_COST_LINEAR``), each step of an invoked run would
   rewrite the records of every run above it.

.. dec:: One budget holds a run and every run it invokes
   :id: DEC_ONE_BUDGET_FOR_AN_INVOCATION
   :dec_status: superseded
   :decided_on: 2026-12-12
   :decided_in: PR_90
   :statement: Agconflo shall start an invoked run with the budget its invoking run has left or its own manifest's when that is smaller, and count every activation the invoked run spent against the invoking run's budget.

   ``STKH_STEP_BUDGET`` names the budget as the valve for the recursion that
   invoking makes possible, and wants no other. A budget per run is no valve:
   a workflow invoking itself starts each run with a full one.

   ``DEC_BUDGET_COUNTS_ACTIVATIONS`` stands, and counts activations. What it
   said of the engine seeing every activation holds for a run's own; an
   invoked run's are spent elsewhere and reported. The runner reports them
   with the answer, and the run counts them and records them with where they
   were spent, the invoked run's record, so that a resumed run counts them
   again without running anything.

   Counting in the runner alone was the alternative, and leaves the invoking
   run free to spend its whole budget again after the invoked one spent most
   of it. An invoked run whose own manifest's budget is the smaller one
   stops at that, which is that workflow's own guard, and fails the step that
   invoked it; one that ran out of what its invoking run had left ends the
   invoking run as over its budget (``DEC_INVOKED_ENDING_SETTLES_THE_STEP``).

   Superseded by ``DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION``, which keeps it
   for a run held to a budget and hands on none where the run has none.

.. dec:: One budget or none holds a run and every run it invokes
   :id: DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION
   :dec_status: accepted
   :decided_on: 2026-12-13
   :decided_in: PR_116
   :supersedes: DEC_ONE_BUDGET_FOR_AN_INVOCATION
   :supported_by: EVD_AGCONFLO_RUN_ENDED_AT_THE_BUDGET
   :statement: Agconflo shall start an invoked run with no budget where its invoking run has none, and otherwise with what that run has left or its own manifest's budget when smaller, counting what it spent against the invoking run's.

   One model mapping serves the whole tree (``DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN``),
   and whether a run is held to a budget follows from the mapping alone
   (``DEC_STEPS_BOUNDED_BY_PRICE_OR_COUNT``), so the tree is held to one or to
   none as a whole. Where it is held, everything
   ``DEC_ONE_BUDGET_FOR_AN_INVOCATION`` said stands. Where it is not, an
   invoked manifest's own budget would be the count the maintainer ruled out,
   one level down, and is not applied.

.. dec:: How an invoked run stopped settles the step that invoked it
   :id: DEC_INVOKED_ENDING_SETTLES_THE_STEP
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_90
   :statement: Agconflo shall fail the step that invoked a run ending without its result, end the invoking run over its budget when the budget it handed on ran out, and stop the invoking run awaiting any step the invoked run awaits.

   An invoked run ends in one of four ways or stops awaiting someone, and
   each has one meaning for the step:

   - **completed**: its result answers the step;
   - **a node failed**, or **nothing more could activate**, or **its own
     budget ran out**: the step fails, saying which workflow, and how it
     ended, with the instance and the failure or the instances that never
     activated;
   - **the budget it was handed ran out**: the invoking run is over its
     budget too, and ends so;
   - **awaiting a person**: the invoking run stops awaiting the same step,
     named by the path of instances leading to it, and a person's answer
     naming that path reaches it;
   - **a tool step the container engine failed**: the same, as for a tool
     step of the invoking run (``DEC_ENGINE_FAILURE_LEAVES_THE_STEP``).

   A run that could not be started for want of a record has a meaning of its
   own (``DEC_NESTING_ENDS_WHERE_NO_RECORD_FITS``).

   Answering the step with the text of the failure was the alternative, and
   hands the invoking run an error as if it were a result, to go on with.
   Ending the invoking run directly was the other, and would skip the run's
   own way of ending on a failed step and what its record says of it. A
   failed step needs the caller to be able to fail a step handed to it, which
   no caller could before: a person and a tool always answered.

.. dec:: One set of grants and one model mapping serve every workflow a run invokes
   :id: DEC_ONE_GRANT_FOR_AN_INVOCATION
   :dec_status: superseded
   :decided_on: 2026-12-12
   :decided_in: PR_90
   :statement: Agconflo shall perform the tools of every workflow a run invokes within the grants and the containers of the run a person asked for, and call their models through that run's model mapping.

   The person granting is the one asking for the run
   (``FEAT_TOOL_GRANTED_BY_THE_PERSON``), and an invoked workflow is part of
   that run. Its tools are checked against those grants before anything runs,
   as the invoking workflow's are, and its steps are performed in the same
   containers by name within one start, resume or answer
   (``DEC_ONE_CONTAINER_PER_NAME``), so a tool of an invoked workflow sees
   what a tool of the same container name left.

   Grants or a model mapping per manifest were the alternative: they are the
   machine's and the person's, not the workflow's (``DEC_GRANTS_IN_A_FILE_OF_THEIR_OWN``),
   so a workflow invoked from another would ask a second time for what the
   person already gave.

   Superseded by ``DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN``, which keeps its
   grants and its model mapping and gives an invoked run containers of its own.

.. dec:: An invoked run's tools run in containers of its own, under the grants and the model mapping of the run asked for
   :id: DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_123
   :supersedes: DEC_ONE_GRANT_FOR_AN_INVOCATION
   :supported_by: EVD_INVOKED_TOOL_RAN_IN_ITS_INVOKERS_IMAGE, EVD_NO_MANIFEST_INVOKES_A_WORKFLOW, EVD_ENGINE_COST_PER_CONTAINER
   :statement: Agconflo shall perform the tools of every workflow a run invokes within the grants of the run a person asked for and in containers of the invoked run's own, and call their models through that run's model mapping.

   The grants and the model mapping are those of the run asked for, as
   ``DEC_ONE_GRANT_FOR_AN_INVOCATION`` decided and for its reasons: the
   person granting is the one asking for the run
   (``FEAT_TOOL_GRANTED_BY_THE_PERSON``), an invoked workflow's tools are
   checked against those grants before anything runs, and grants or a model
   mapping per manifest would have a workflow invoked from another ask a
   second time for what the person already gave.

   The containers are each run's own: the run asked for and each run a step
   invokes have one container per name their tools use
   (``DEC_ONE_CONTAINER_PER_NAME``), and an invoked run's are removed when it
   returns to the step that invoked it. The grounds:

   - Sharing by name ran an invoked workflow's tool in its invoker's
     container and image, the one its own manifest named never made, and no
     check saw it (``EVD_INVOKED_TOOL_RAN_IN_ITS_INVOKERS_IMAGE``).
   - ``STKH_TOOL_ENVIRONMENT`` has a workflow name the environment of its own
     tools because it knows what they do, and every tool naming no container
     shares the default one: two workflows that never agreed on a name shared
     a container as soon as one invoked the other.
   - The superseded decision weighed grants and model mappings per manifest
     and nothing about containers, and rested on no evidence.
   - No manifest in the repository invokes a workflow
     (``EVD_NO_MANIFEST_INVOKES_A_WORKFLOW``), so nothing relied on the
     sharing; what crosses an invocation is otherwise its parameters and its
     one output (``DEC_PARTS_ACROSS_AN_INVOCATION``).
   - Several experiments a workflow invokes, each working on a throwaway copy
     of a folder, must not disturb each other
     (Felix-Ruh/agconflo-issues#6), which one copy shared by name through a
     whole call would break.

   It costs a container start for each invoked run that has a tool step,
   and the start of its Docker engine where the grants give one: 6.4 s for
   the issue workflow's profile on Agconflo (``EVD_ENGINE_COST_PER_CONTAINER``),
   which that workflow pays today for each stage, every stage being a run of
   its own.

   Sharing only where the name, the image and what the tool sees of the
   folders all agree, with containers per run only for copies, was the first
   alternative: it keeps the letter of the sharing and fixes the defect, at
   the price of two lifetimes and more code. Refusing a container name used
   two ways anywhere in a tree was the second: it refuses invoking any
   reusable workflow whose default container its invoker uses differently,
   against ``STKH_WORKFLOW_AS_NODE``. Keeping the sharing by name was the
   third, and leaves the defect. Chosen on this evidence on 2026-12-17; it
   changes a behaviour decided on purpose on 2026-12-12, which the maintainer
   is told of before it is merged.

.. dec:: A failure that ends its run stays out of the run's record
   :id: DEC_RUN_ENDING_FAILURE_UNRECORDED
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_125
   :supported_by: EVD_FAILED_RUN_RECORDS_REMEASURED
   :statement: Agconflo shall keep out of a run's record a failure that ends the run, and what a step that failed spent elsewhere, leaving the record as it was before the step, so that a resume performs the step again and counts its spending once.

   Decides Felix-Ruh/agconflo-issues#29, planned with
   Felix-Ruh/agconflo-issues#33 and approved by the maintainer on
   2026-12-17: "note the gaps for later. then proceed with the plan as you
   proposed". A resume performs the failed step again, an invoked workflow by
   resuming its run, which reports what it spent again; a record holding
   that spending already would count it twice, the failure mode
   ``CREQ_HOST_FAILS_ANSWERED_STEP`` names. A failure a list keeps is the
   item's result and is recorded, with what it spent
   (``DEC_FAILED_ITEM_RECORDED``), since the item is never performed again;
   so is a failure a step declares, its pass's result
   (``DEC_PASS_FAILURE_RECORDED``).

   An ending written after a failure and ignored by a resume, holding where
   the run failed and what the whole tree spent, was the alternative, and
   lost for now: about an hour's work, while nothing reads records for what
   runs cost and standard error and the exit status already say how a run
   ended. What it would hold can be found without it: the failure is
   performed again by a resume, and what a resume counts is what the runner
   counts for a failed invocation (``EVD_FAILED_RUN_RECORDS_REMEASURED``). A
   reader of records for cost, or a person asking the record alone whether a
   run failed, is what would reopen it.

.. dec:: An invoked workflow is named in a failure by its file, from the folder of the run's first manifest
   :id: DEC_INVOKED_NAMED_BY_ITS_FILE
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_144
   :supported_by: EVD_NESTED_FAILURE_NAMES_PATHS_AS_WRITTEN, EVD_CHECK_NAMES_THE_JOINED_PATH, EVD_RECORD_REPLAYS_A_FAILURE_AS_WRITTEN
   :statement: Agconflo shall name an invoked workflow in the failure it hands its invoking step by the file its manifest resolves to, as a path from the folder of the manifest the run was started with.

   Every name of a failure passed up through several invocations is read from
   that one folder, a file gets the same name whichever manifest names it,
   and a ``..`` comes only for a workflow lying outside the folder. The
   failure stays in the run's record, and in its output where a list keeps
   it as an item's data, and a resume from any folder prints it as written
   (``EVD_RECORD_REPLAYS_A_FAILURE_AS_WRITTEN``), so the names start from a
   folder of the workflows, not from the one the run was started in. A check
   names the joined path below (``EVD_CHECK_NAMES_THE_JOINED_PATH``).

   Lost: the path as the naming manifest writes it, as today, each relative
   to another folder (``EVD_NESTED_FAILURE_NAMES_PATHS_AS_WRITTEN``); the
   file's absolute path, readable from anywhere but long, putting the
   machine's folders, a home folder's user name among them, into records,
   outputs, prompts and whatever a workflow posts; the path joined to the
   naming manifest's folder, as a check names it, which carries a ``..`` for
   each level climbed and no longer resolves once a record is resumed from
   another folder; and the instance's path from the top, the form
   ``agconflo answer --instance`` takes, which says where in the run but not
   which file to open, and could be added beside the file later.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_144``,
   "ok, approve", for the file's absolute path, on the reason that a check
   names it, which ``EVD_CHECK_NAMES_THE_JOINED_PATH`` then showed false.
   Asked again the same day, the maintainer chose "File, relative to top
   (Recommended)".

.. dec:: Runs invoked one inside another are kept in a list and performed one after another
   :id: DEC_NESTED_RUNS_IN_A_LIST
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_191
   :supported_by: EVD_SELF_INVOCATION_WITHOUT_A_BUDGET_OVERFLOWS, EVD_NESTED_RUNS_COST_STACK, EVD_NESTED_RUNS_BUILT
   :statement: Agconflo shall keep the runs invoked one inside another in a list and perform the last of them, and perform none inside the call that performs the run above it.

   The runner called itself for each workflow invoked, so every run stood on
   the thread's stack until it ended, 25 KiB each in a release build and 88
   in a debug one (``EVD_NESTED_RUNS_COST_STACK``). Where the stack ran out the
   process aborted, at a depth that turned on the build and the thread. In a
   list a run costs what is held of it, its latest record above all, and what
   ends a nesting is the disk (``DEC_NESTING_ENDS_WHERE_NO_RECORD_FITS``).

   A run stopped inside another is still told by the path to it, and the
   walks that read a tree of records, for the step awaited and for the lists
   taken short, go down it by a list too.

   The alternatives lose:

   - **The depth noticed before the stack runs out, and the run ended there.**
     The standard library does not tell what is left of a stack, and the
     workspace forbids the unsafe code that would ask. A count of runs in its
     place is a count nobody chose, right for one build and one thread. And
     a nesting its records have room for would be ended.
   - **A crate that moves to another stack when one runs out.** Less code
     changed, but a dependency that switches stacks in assembly written for
     each platform, for what a list does.
   - **A thread for each invoked run.** What a script runs in cannot leave its
     thread (``DEC_RUNNER_ON_ONE_THREAD``), and threads run out too.

   Accepted on 2026-12-23 with ``PR_191``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A nesting ends where the record of the next run cannot be kept
   :id: DEC_NESTING_ENDS_WHERE_NO_RECORD_FITS
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_191
   :supported_by: EVD_NESTED_RUNS_COST_STACK, EVD_NESTED_RUNS_BUILT
   :statement: Agconflo shall fail the step that invokes a run whose record cannot be kept, as a failure of the whole run, and end no nesting of runs at a depth of its own choosing.

   Each invoked run's record lies in a folder beside the record above it
   (``DEC_INVOKED_RECORD_BESIDE_ITS_STEP``), so its path is longer with every
   level, and a run whose record cannot be kept is not started: nothing could
   resume it. That ends a workflow invoking itself with no number set. On
   Linux, whose paths take 4,096 bytes, a step named ``second`` goes 185 runs
   deep (``EVD_NESTED_RUNS_BUILT``), one of a shorter name deeper, and another
   file system or fewer files allowed open end it elsewhere. A budget, where
   one holds the run, still ends it sooner.

   It is a failed step, with a failed step's exit status, and not a run
   refused, which says nothing ran (``DEC_EXIT_STATUS_PER_ENDING``). As with
   any failure that ends a run, its record stays as it was before the step
   (``DEC_RUN_ENDING_FAILURE_UNRECORDED``), so a resume tries again and says
   the same. It is the whole run's, as the spending limit is
   (``DEC_ITEM_FAILURE_IS_ITS_OWN``): a workflow keeping its step's failure as
   a result would otherwise go on with it at each of the 185 levels and
   complete, and a list would begin such a nesting for each item.

   Any reason a record cannot be kept is told so, a folder nobody may write
   among them. Each used to refuse the run in its middle.

   The alternatives lose:

   - **Ended as over its budget.** No budget was given, and a person would
     look for one.
   - **An ending of its own**, with an exit status of its own. It says nothing
     the step's reason does not, and every reader of endings has to learn it.
   - **All records of a tree in one folder**, no path longer than another. A
     nesting then ends once the disk is full, and with it whatever else
     writes there.

   Accepted on 2026-12-23 with ``PR_191``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A failure coming up through several runs of one workflow names it once
   :id: DEC_NESTED_FAILURE_TOLD_ONCE
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_191
   :supported_by: EVD_NESTED_RUNS_BUILT
   :statement: Agconflo shall name a workflow and the node it ended with once in a failure that comes up through several runs of that workflow ending with that node.

   Every run a failure comes up through says before it which workflow ended,
   by its file (``DEC_INVOKED_NAMED_BY_ITS_FILE``), and with which node. From
   185 runs of one workflow that is the same sentence 185 times, 11 KB on
   standard error, and the reason after it. Each is told where the failure
   first came through it and not again; two workflows invoking each other are
   both told.

   The alternatives lose:

   - **Every run told.** Which runs they were is the tree of their records.
   - **The lowest run alone.** Of two workflows invoking each other one would
     go unnamed, and so would any workflow that invoked the one that failed.
   - **Told once with a count of the runs.** With two workflows taking turns
     the count belongs to neither.

   Accepted on 2026-12-23 with ``PR_191``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A context crosses an invocation made anew on the other side, with its parts
   :id: DEC_PARTS_ACROSS_AN_INVOCATION
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_173
   :supersedes: DEC_TEXT_ACROSS_AN_INVOCATION
   :supported_by: EVD_PARTS_GONE_ACROSS_AN_INVOCATION, EVD_CROSSING_COST
   :statement: Agconflo shall hand each input of an invoking step to the invoked run and that run's result back as contexts made anew from the receiving run's source, of the type both sides declare, their parts at any depth each of the type it had.

   ``DEC_TEXT_ACROSS_AN_INVOCATION`` named what would reopen it, a workflow
   shown to need the parts of an invoked result, and one was: a step asking
   several questions is a workflow of its own
   (``DEC_BOARD_BLOCK_OF_SEVERAL_QUESTIONS``) that gives back a list whose
   items are lists, and hands what it found on as named parts
   (Felix-Ruh/agconflo-issues#74). As text the first was refused and the
   second lost with nobody told (``EVD_PARTS_GONE_ACROSS_AN_INVOCATION``).

   What it was chosen for stands: each side keeps its own identifiers, for a
   run resumes with a source of its own (``DEC_RECORD_CARRIES_THE_SOURCE``).
   So a context does not cross itself; one like it is made there, under an
   identifier of that run's. It renders to the text that crossed before, byte
   for byte, so a model and a person are shown what they were. Its type is
   the one both sides were checked to declare
   (``CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION``), its parts' types their
   own. Provenance stays chained: the invoking step's answer names the
   invoked run's record (``DEC_INVOKED_RECORD_BESIDE_ITS_STEP``), whose
   arguments and result have the shape of what the invoking run holds, so
   what a part was made from stands in the same place there.

   One input can be of another type than its parameter: a step's failure read
   in place of its output (``DEC_FAILURE_TOLD_APART_BY_TYPE``). The invoked
   workflow's signature takes the parameter's type and no other, so the
   failure, always a text, arrives as a text of that type, as it did before,
   and a script inside cannot tell it from an output. Handed over under its
   own type it had the invoked run refused. One result can be so too: a router
   given such a failure, whose branch ends the run with it
   (``DEC_WORKFLOW_ENDS_ON_A_BRANCH``); it comes back as a text of the type the
   invoking step declares, and under its own type had that step refused. A
   failure held in a list is a part of it and keeps its type.

   A person's answer and an argument given on the command line are texts as
   before (``DEC_PERSON_SUPPLIES_TEXT``,
   ``DEC_ARGUMENTS_AS_TEXT_PER_PARAMETER``).

   The alternatives lose:

   - **The contexts themselves handed across.** Both runs would share one
     source of identifiers, which has the core know of invocations
     (``DEC_WORKFLOW_PERFORMED_BY_THE_RUNNER``).
   - **One level of parts.** The items of the list that was needed are lists.
   - **Parts crossing only where an author asks for them.** Without them a
     script loses what it was handed and nobody is told, and where a context
     has parts nothing is gained by leaving them behind.
   - **A context coming back to the run it came from taken as that run's
     own.** A list handed through a workflow on every pass of a loop would be
     recorded once and not on each pass (``EVD_CROSSING_COST``). It needs the
     invoked run's arguments read back and paired with the step's inputs, on
     a resume too, where text crossed once a pass as well and fields of a few
     hundred bytes cost an eighth more than they did. It can follow without a
     script seeing it; a run held up by its records would bring it.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

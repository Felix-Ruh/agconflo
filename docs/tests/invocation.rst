=========================================
Invoking a workflow as a node: test cases
=========================================

How each requirement in ``components/invocation`` is to be checked, with cases
at the feature level where the claim is about a whole run through the
command. Results are never written here: they are imported from the test
runner.

A case's id is the path of the Rust test that implements it, uppercased. The
cases live in ``agconflo-core``'s modules ``run`` and ``record``, in
``agconflo-lua``'s module ``scripted``, in ``agconflo-runner``'s modules
``project`` and ``runner``, and in ``agconflo-cli``'s integration test file
``command``, which runs the real binary. A run's tool steps are performed by
the stand-in for the sandbox the tool cases use, and no case reaches the
network, a provider or Docker.

Every failure mode listed in ``components/invocation`` is named by the case
that catches it, and where one is caught only in part the case says so.

.. test_case:: Each activation is numbered by what the run has spent
   :id: TEST_RUN_ACTIVATIONS_NUMBERED
   :verifies: CREQ_RUN_NUMBERS_ACTIVATIONS
   :test_kind: positive
   :coverage: full

   An instance whose model makes one call, then two more instances. The
   first is numbered 1; offered again while outstanding it keeps 1 and is not
   counted again; the call it makes is numbered 2, and the caller resumed
   after the call keeps 1. Three activations reported spent elsewhere for the
   caller put the next two instances at 6 and 7.

   Catches: the number taken before the activation is counted, an activation
   offered again numbered again, a call's activation numbered as its
   caller's.

.. test_case:: Activations spent elsewhere count against the budget
   :id: TEST_RUN_ELSEWHERE_COUNTED
   :verifies: CREQ_RUN_COUNTS_ELSEWHERE
   :test_kind: positive
   :coverage: partial

   A run of budget 4: the first activation reports three activations spent
   elsewhere and produces, and the run ends over its budget before offering
   another. The same run whose first output is its designated result
   completes instead. With budget 5 it offers the second activation, numbered
   5. The place each report named is in what the run records, beside the
   activation it was reported for.

   Catches: counted into the number but not the budget or the reverse, kept
   apart from the activation it was spent for.

.. test_case:: Spending reported with nothing outstanding is refused
   :id: TEST_RUN_ELSEWHERE_WITHOUT_ACTIVATION_REFUSED
   :verifies: CREQ_RUN_COUNTS_ELSEWHERE, CREQ_RUN_ENDS_OVER_BUDGET_ELSEWHERE
   :test_kind: error_path
   :coverage: partial

   Before the first step and after an output, a report of activations spent
   elsewhere is refused as nothing outstanding, and the next activation's
   number shows nothing was counted. A report that the budget ran out
   elsewhere, with nothing outstanding, is refused the same way.

   Catches: accepted with nothing outstanding, for both reports.

.. test_case:: A budget run out elsewhere ends the run over its budget
   :id: TEST_RUN_OVER_BUDGET_ELSEWHERE
   :verifies: CREQ_RUN_ENDS_OVER_BUDGET_ELSEWHERE
   :test_kind: positive
   :coverage: partial

   The outstanding activation of a run of budget 7 is reported as having run
   out of budget elsewhere: the run ends over its budget, carrying 7, and not
   as a failed node.

   Catches: the run ended as failed instead.

.. test_case:: A record holds what was spent elsewhere and a resume counts it again
   :id: TEST_RECORD_ELSEWHERE_REPLAYED
   :verifies: CREQ_RECORD_HOLDS_ELSEWHERE
   :test_kind: positive
   :coverage: partial

   A run whose first activation reports two activations spent elsewhere under
   a place with a space and a slash in it, then produces; its record is
   written and resumed. The resumed run's record is the same text, its next
   activation has the same number the original's had, and the record says
   version 6. A record taken while the activation was still outstanding,
   after the spending and before its output, resumes with that activation
   offered again and the spending counted once.

   Catches: the place lost, the version left at 5.

.. test_case:: Spending recorded outside its activation is refused on resume
   :id: TEST_RECORD_ELSEWHERE_OUT_OF_PLACE_REFUSED
   :verifies: CREQ_RECORD_HOLDS_ELSEWHERE
   :test_kind: error_path
   :coverage: partial

   A record whose spending event names an instance the run would not have
   outstanding at that point is refused as diverging from the workflow,
   naming that instance; one whose spent count leaves out the spending is
   refused as a count that disagrees with its events. A record of version 5
   is refused as unreadable.

   Catches: replayed outside the activation it was spent for, in part: what
   the record holds is checked, not where a writer put it.

.. test_case:: An answer with spending counts it before the answer
   :id: TEST_SCRIPTED_ANSWER_WITH_SPENT_COUNTED
   :verifies: CREQ_HOST_REPORTS_SPENT_WITH_ANSWER
   :test_kind: positive
   :coverage: partial

   A person's step answered with a context and three activations spent
   elsewhere: the record handed over after it counts the three, with the place
   named, and holds the step's output. With a budget exactly enough for the
   step before it, the step, its spending and the step after it, the run
   completes; with one less it ends over its budget.

   Catches: reported after the answer.

.. test_case:: A refused answer reports no spending
   :id: TEST_SCRIPTED_REFUSED_ANSWER_SPENDS_NOTHING
   :verifies: CREQ_HOST_REPORTS_SPENT_WITH_ANSWER
   :test_kind: error_path
   :coverage: partial

   A step the run does not await, answered with a context and spending, is
   refused naming the step answered; a router's step answered so is refused as
   text for a router's step. Neither hands a record over: the spending went
   nowhere.

   Catches: dropped when the answer is refused.

.. test_case:: A step answered as failed ends the run with its instance failed
   :id: TEST_SCRIPTED_ANSWERED_FAILURE_ENDS_RUN
   :verifies: CREQ_HOST_FAILS_ANSWERED_STEP
   :test_kind: error_path
   :coverage: full

   A person's step answered as failed with a reason spanning two lines: the
   run ends with that instance failed, and the failure carries the reason
   byte for byte and is told as it. Nothing after the step runs, and no
   record is handed over.

   Catches: the reason changed or dropped, the run going on, a record handed
   over after it.

.. test_case:: A step answered as out of budget ends the run over its budget
   :id: TEST_SCRIPTED_ANSWERED_OVER_BUDGET_ENDS_RUN
   :verifies: CREQ_HOST_ENDS_ANSWERED_OVER_BUDGET
   :test_kind: error_path
   :coverage: full

   A person's step of a run of budget 6 answered as out of budget with five
   activations spent for it: the run ends over its budget, carrying 6, and no
   record is handed over.

   Catches: ended as a failure, a record handed over after it.

.. test_case:: A manifest's workflows are read, each manifest once
   :id: TEST_PROJECT_READS_WORKFLOWS
   :verifies: CREQ_PROJECT_READS_WORKFLOWS
   :test_kind: positive
   :coverage: full

   A manifest naming two node types under workflows, one performed by a
   manifest in a folder below it and one by itself; the manifest below names
   one performed by the first manifest by a path going up. Read by its full
   path from a working directory where those relative paths name nothing,
   each node type is given the project its path names from its own
   manifest's directory, the two naming the first manifest give one and the
   same project, the reading ends with two projects, and each node type's
   parameter fills the instance it names. A manifest reached through a link
   reads what it names beside the link, as a manifest always did.

   Catches: a path resolved against the working directory, reading that does
   not end, a manifest reached twice read twice.

.. test_case:: An invoked manifest that cannot be read refuses the manifest naming it
   :id: TEST_PROJECT_INVOKED_UNREADABLE_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_UNREADABLE
   :test_kind: error_path
   :coverage: partial

   A manifest naming under workflows a manifest that does not exist is
   refused naming that path as given; one naming a manifest holding a
   misspelt key is refused as that workflow, at that key, in that file.

.. test_case:: An invocation not matching its workflow's signature is refused
   :id: TEST_PROJECT_MISMATCHED_INVOCATION_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION
   :test_kind: error_path
   :coverage: full

   One manifest per mismatch, each refused naming the node type and the
   mismatch: a node type its documents do not declare; one named under
   workflows and under scripts; a parameter naming no instance of the invoked
   workflow; one naming an instance with two unbound parameters; one of a
   type whose name differs from the unbound parameter's only in case; a
   parameter of the signature no parameter fills; an output of another type
   than the designated one; endings declared where the workflow names none,
   read as a sentence. A manifest with two mismatches names both. A manifest
   matching in every respect is read.

   Catches: a parameter filling an instance with two unbound parameters, a
   type compared by its rendering, an unfilled parameter found only at the
   step, a node type named twice run by one of the two.

.. test_case:: A step a workflow performs is answered with its result
   :id: TEST_RUNNER_PERFORMS_INVOKED
   :verifies: CREQ_RUNNER_PERFORMS_INVOKED, FEAT_INVOKED_PERFORMED
   :test_kind: positive
   :coverage: partial

   An invoking workflow whose middle step is performed by a workflow of two
   scripted steps, whose first instance has the same name as an instance of
   the invoking workflow. The run completes; the middle step's output is the
   invoked run's result, of the type the invoking node type declares;
   the invoked workflow's first script was given the input's text, and the
   invoking workflow's instance of the same name was given nothing of it.

   Catches: an argument given to an instance of the same name in the invoking
   workflow.

.. test_case:: Text crosses an invocation byte for byte
   :id: TEST_RUNNER_INVOKED_TEXT_KEPT_EXACTLY
   :verifies: CREQ_RUNNER_PERFORMS_INVOKED
   :test_kind: positive
   :coverage: partial

   A property: for any text of spaces, line breaks of both kinds and letters,
   given as the input of an invoked step whose workflow passes its argument
   through as its result, the step's output is that text exactly.

   Catches: an input's text changed on the way in, or the result's on the
   way out.

.. test_case:: A model calls a node type a workflow performs
   :id: TEST_RUNNER_MODEL_CALLS_AN_INVOKED_WORKFLOW
   :verifies: CREQ_RUNNER_PERFORMS_INVOKED
   :test_kind: positive
   :coverage: partial

   A stand-in model calls a node type a workflow performs, then answers with
   what the call gave it. The run completes with that text; nothing was
   handed back to a person. The workflow ending with a composition in place of
   the same text, the model is sent the same bodies, and the run's record
   holds the composition's parts.

   Catches: a step a model called handed back to the person.

.. test_case:: Each invocation is recorded beside the invoking record under its step's number
   :id: TEST_RUNNER_INVOKED_RECORD_BESIDE
   :verifies: CREQ_RUNNER_INVOKED_RECORD, FEAT_INVOKED_RECORD_SCOPED
   :test_kind: positive
   :coverage: full

   One instance whose model calls the invoked node type twice: two record
   files under ``run.toml.invoked``, named by the two calls' numbers and the
   instance, each a record of its own invocation with its own argument and
   not the other's. The invoking record names each file, relative to its own
   folder, with the step it answered.

   Catches: a file named by the instance alone, an absolute path named with
   the answer. A run whose folder was moved is caught by
   ``TEST_RUNNER_RESUMES_INSIDE_INVOKED``, a file written without the
   invoking record held by ``TEST_RUNNER_INVOKED_PERSON_STEP_BY_PATH``.

.. test_case:: A run awaiting inside an invoked run resumes it without repeating anything
   :id: TEST_RUNNER_RESUMES_INSIDE_INVOKED
   :verifies: CREQ_RUNNER_RESUMES_INVOKED, FEAT_INVOKED_RESUMED
   :test_kind: positive
   :coverage: partial

   An invoked workflow whose first step is scripted and second a person's.
   The run stops awaiting the person's step; resumed twice, it stops there
   again each time, the invoked run's record the same text and its first
   step recorded once. Resumed from a copy of its folder elsewhere, it finds
   the invoked run's record there and starts nothing. Answered, it
   completes.

   Catches: the invoked run started again over its own record, and in part
   an invoked record found by anything but where the invoking one is.

.. test_case:: An invoked run that ended before its step was answered is read, not run again
   :id: TEST_RUNNER_ENDED_INVOKED_RUN_READ
   :verifies: CREQ_RUNNER_RESUMES_INVOKED, FEAT_INVOKED_RESUMED
   :test_kind: positive
   :coverage: partial

   A run whose invoking record is put back to what it was while the step was
   awaited, after the invoked run completed: resumed, the step is answered
   with the invoked run's result and no script of the invoked workflow runs
   again.

   Catches: an ended invoked run run again rather than read.

.. test_case:: An invoked run is given the budget left and its spending is charged
   :id: TEST_RUNNER_BUDGET_HANDED_ON
   :verifies: CREQ_RUNNER_HANDS_ON_THE_BUDGET, FEAT_INVOKED_BUDGET_SHARED
   :test_kind: positive
   :coverage: full

   Under a mapping giving a role no price, an invoking run of budget 10
   whose second step invokes a workflow of budget 20 and three steps: the
   invoked record says budget 8, and the
   invoking record counts the three spent for the step, its spent count 6
   once its third step is done. With the invoked manifest's budget at 3, its
   record says 3.

   Catches: the invoked run given the whole budget, the step counted twice.

.. test_case:: A workflow invoking itself is stopped by the one budget
   :id: TEST_RUNNER_RECURSION_STOPS_AT_BUDGET
   :verifies: CREQ_RUNNER_HANDS_ON_THE_BUDGET, CREQ_RUNNER_SETTLES_INVOKED_ENDING, FEAT_INVOKED_BUDGET_SHARED
   :test_kind: error_path
   :coverage: partial

   A workflow whose second step invokes the workflow itself, budget 12, under
   a mapping giving a role no price: the run ends over its budget, carrying
   12. Each run of the tree was given what
   the one above had left - 12, 10 and on down to 0 - and no run was started
   past the one given nothing.

   Catches: the invoked run given the whole budget, a budget handed on taken
   for the invoked manifest's own.

.. test_case:: Without a budget, a workflow invoking itself and two invoking each other end at a failed step
   :id: TEST_RUNNER_NESTING_WITHOUT_A_BUDGET_ENDS
   :verifies: CREQ_RUNNER_FAILS_A_STEP_WITHOUT_A_RECORD, CREQ_RUNNER_NESTS_WITHOUT_STACK, CREQ_RUNNER_SETTLES_INVOKED_ENDING, FEAT_NESTING_ENDS_AT_A_FAILED_STEP
   :test_kind: error_path
   :coverage: full

   Each workflow's second step invokes the next, keeps its failure as a
   result and has a third step take either. With no model mapping the run
   goes down until no record can be kept and ends with the second step failed
   for the whole run: the reason names the workflow that was not started, its
   record and one more than the records there are as its depth, and each
   workflow it came up through once. Resumed it ends the same, every record
   as it was.

   Catches: the stack running out before the paths do; the failure kept as a
   result, and the run completing on it; a sentence for every run; a depth
   miscounted.

.. test_case:: A hundred and fifty runs inside one another await, are answered and complete on a stack of 1 MiB
   :id: TEST_RUNNER_NESTED_FAR_ON_A_SMALL_STACK
   :verifies: CREQ_RUNNER_NESTS_WITHOUT_STACK, CREQ_RUNNER_INVOKED_STEP_AWAITED, FEAT_INVOKED_PERFORMED
   :test_kind: positive
   :coverage: partial

   A workflow invoking itself until a text is 150 long, where a person is
   asked: the step is awaited by a path of 149 invoking steps, and answered
   by it each run adds its part to what came back, 150 of them.

   Catches: a run performed inside the call performing the one above it, and
   a search for the awaited step that calls itself at each level.

.. test_case:: A step whose run has no place for its record fails the run, and a resume performs it once there is
   :id: TEST_RUNNER_STEP_WITHOUT_A_RECORD_FAILS_THE_RUN
   :verifies: CREQ_RUNNER_FAILS_A_STEP_WITHOUT_A_RECORD
   :test_kind: error_path
   :coverage: partial

   A file stands where the folder of the invoked runs' records is to be: the
   step fails for the whole run, naming the workflow, the record and a depth
   of one, and so it does for an item of a list keeping what its items fail
   for. With the file gone a resume performs the step and the run completes.

   Catches: the run refused in its middle; the failure kept as the item's; a
   run that cannot be resumed after it.

.. test_case:: What a failed run spent two invocations down is counted for the step at the top
   :id: TEST_RUNNER_FAILURE_TWO_INVOCATIONS_DOWN_COUNTED
   :verifies: CREQ_RUNNER_HANDS_ON_THE_BUDGET
   :test_kind: error_path
   :coverage: partial

   Two items of a list, each handed to a workflow that invokes one failing at
   its third step, the list keeping what its items fail for: each item is
   recorded with the five activations of its two runs, and the run with 14.

   Catches: what the lower run spent left out, or counted for one run alone.

.. test_case:: A record two invocations down that was not kept is told when the run completes
   :id: TEST_RUNNER_RECORD_UNKEPT_TWO_INVOCATIONS_DOWN_TOLD
   :verifies: CREQ_RUNNER_NESTS_WITHOUT_STACK, CREQ_KEEPER_TELLS_WHICH_IS_KEPT
   :test_kind: error_path
   :coverage: partial

   Every write of the lowest of three runs' records is blocked. The run
   completes, and tells that record file by its path and that it holds none.

   Catches: an unkept record forgotten once the step its run performed is
   settled, by the run above it or the one above that.

.. test_case:: Lists taken short are told in the order their runs were invoked
   :id: TEST_RUNNER_SHORT_LISTS_TOLD_IN_THE_ORDER_INVOKED
   :verifies: CREQ_RUNNER_TELLS_LISTS_TAKEN_SHORT, CREQ_RUNNER_NESTS_WITHOUT_STACK
   :test_kind: positive
   :coverage: partial

   A list of two of three lines, each handed to a workflow taking one word of
   it: told are the list of lines, then the first line's words and the
   second's, each by its path.

   Catches: the runs invoked told last first, or before the run invoking them.

.. test_case:: An invoked run is handed no budget where its invoking run has none
   :id: TEST_RUNNER_NO_BUDGET_HANDED_ON
   :verifies: CREQ_RUNNER_HANDS_ON_THE_BUDGET
   :test_kind: positive
   :coverage: full

   Under a mapping priced at nothing, an invoking run and the workflow it
   invokes, each of budget 2 and each needing three activations: the run
   completes, and neither record holds a budget.

   Catches: the invoked manifest's budget applied where the run has none.

.. test_case:: An answered run hands on the budget its record holds
   :id: TEST_RUNNER_ANSWERED_RUN_HANDS_ON_ITS_RECORDED_BUDGET
   :verifies: CREQ_RUNNER_HANDS_ON_THE_BUDGET
   :test_kind: positive
   :coverage: full

   A run awaiting a person before the step that invokes a workflow, started
   under a mapping giving a role no price and answered under one priced at
   nothing: the invoked run's record holds a budget. Started under the
   priced mapping and answered under the other: it holds none.

   Catches: a resumed run's budget taken from the mapping rather than its
   record.

.. test_case:: A resumed run hands on the budget its record holds
   :id: TEST_RUNNER_RESUMED_RUN_HANDS_ON_ITS_RECORDED_BUDGET
   :verifies: CREQ_RUNNER_HANDS_ON_THE_BUDGET
   :test_kind: positive
   :coverage: full

   The same as the answered case, the run interrupted while a model is
   asked before the invoking step and resumed under the other mapping: the
   invoked run's record holds a budget exactly when the invoking run's
   record does.

   Catches: a resumed run's budget taken from the mapping rather than its
   record.

.. test_case:: An invoked run ending without its result fails the step
   :id: TEST_RUNNER_INVOKED_FAILURE_FAILS_STEP
   :verifies: CREQ_RUNNER_SETTLES_INVOKED_ENDING, FEAT_INVOKED_FAILURE_FAILS_STEP
   :test_kind: error_path
   :coverage: full

   Three invoked workflows, each in its own run: one whose script raises
   an error, one with a node that can never activate, and one of its own
   budget 1 with two steps, under a mapping giving a role no price. Each
   ends the invoking run with the invoking
   instance failed, the failure naming the invoked manifest and how its run
   ended: the instance and its error, the instance that never activated, its
   budget of 1. None ends the invoking run as over its budget, and no step
   after the invoking one runs.

   Catches: the step answered with the failure's text, a budget of the
   invoked manifest's own taken for the one handed on.

.. test_case:: A person's step inside an invoked run is awaited and answered by its path
   :id: TEST_RUNNER_INVOKED_PERSON_STEP_BY_PATH
   :verifies: CREQ_RUNNER_INVOKED_STEP_AWAITED, FEAT_INVOKED_PERSON_STEP
   :test_kind: positive
   :coverage: full

   Two levels deep: the run stops awaiting ``second/s1/s1``, a router's step
   a person performs, handed back with its routes. An answer naming ``s1``
   alone, ``second/s1`` or ``second/s2/s1`` is refused naming the awaited
   path, every record file left as it was. While the run's record is held,
   an answer is refused by its lock. Answered by the path with a route, the
   run stops at the review after it, ``second/s1/s2``; answered by that path
   with text, it completes, its result carrying the person's text through
   both levels.

   Catches: a step named by its own instance alone, an answer not reaching
   the invoking step, a file written without the invoking record held.

.. test_case:: An invoked run's tool steps are performed as the invoking run's are, for their own run
   :id: TEST_RUNNER_INVOKED_TOOL_STEPS
   :verifies: CREQ_RUNNER_INVOKED_TOOLS, CREQ_RUNNER_STEPS_IN_THEIR_RUNS_CONTAINERS, CREQ_RUNNER_RELEASES_INVOKED
   :test_kind: positive
   :coverage: full

   An invoked workflow with two tool steps naming the container the invoking
   workflow's tool names: the stand-in is asked for all three by that
   container's name, in order, and the run completes. The invoking run's step
   is asked for its own record file and the invoked run's two for the invoked
   run's, in ``run.toml.invoked``, and that run alone is released, once.
   When the stand-in fails the invoked run's second tool step as an engine
   failure, the run stops awaiting that step by its path, with the failure;
   resumed, it is performed and the run completes.

   Catches: a tool step of an invoked run handed back to the person, the run
   asked for named for every step, no release, the invoking run released.

.. test_case:: A check and a start find every invoked workflow's faults
   :id: TEST_RUNNER_CHECK_REPORTS_INVOKED
   :verifies: CREQ_RUNNER_CHECKS_INVOKED
   :test_kind: error_path
   :coverage: full

   An invoked workflow whose wiring is defective and that names a tool the
   grants do not allow: a check reports both, each naming the invoked
   manifest, and a start is refused with nothing run and no record file
   taken.

   Catches: only the invoking workflow checked, a tool of an invoked workflow
   left out.

.. test_case:: Loops nest in and follow one another through invoked workflows
   :id: TEST_RUNNER_LOOPS_NEST_AND_FOLLOW_BY_INVOCATION
   :verifies: CREQ_RUNNER_PERFORMS_INVOKED, CREQ_RUNNER_INVOKED_RECORD, FEAT_INVOKED_PERFORMED
   :test_kind: positive
   :coverage: partial

   A workflow invoking a loop over the lines of a list, then the same loop
   over what the first one made; for each line the loop invokes a workflow
   making two attempts at it in a loop of its own. The run completes with each
   line of the second list attempted twice. Each line's invocation is recorded
   under its own activation's number, 4 and 14 inside each loop, which are 2
   and 26 in the run; the record for the line a holds a and not b; the run's
   record counts 23 spent for each loop and 49 in all.

   Catches: an invocation inside a loop recorded where a later pass finds it
   and is answered with an earlier line's result, a loop's spending not
   charged pass by pass.

.. test_case:: A run stopped inside nested loops resumes and is answered by path
   :id: TEST_RUNNER_RESUMED_INSIDE_NESTED_LOOPS
   :verifies: CREQ_RUNNER_RESUMES_INVOKED, CREQ_RUNNER_INVOKED_STEP_AWAITED, FEAT_INVOKED_RESUMED, FEAT_INVOKED_PERSON_STEP
   :test_kind: positive
   :coverage: partial

   The same workflows with each attempt a person's step. The run stops four
   times, at ``first/each/attempt`` for the lines a and b and at
   ``second/each/attempt`` for the two lines the first loop made, each time
   given its own line. Before each answer a resume stops at the same path and
   leaves every record file, at every depth, as it was. Each answer names the
   line it was given, and the run completes with the answers in their order.

   Catches: an invoked run inside a loop started again on resume, a recorded
   step performed again, an answer reaching another pass than the awaited one.

.. test_case:: A failure inside nested loops ends the run, and a resume ends it alike
   :id: TEST_RUNNER_FAILURE_INSIDE_NESTED_LOOPS_FAILS_THE_RUN
   :verifies: CREQ_RUNNER_SETTLES_INVOKED_ENDING, FEAT_INVOKED_FAILURE_FAILS_STEP
   :test_kind: error_path
   :coverage: partial

   The same workflows, the attempt's script raising an error at the second
   attempt at the line b of the first loop. The run ends with its step
   ``first`` failed, the failure naming each invoked workflow and node on the
   way down and the script's error, the workflows ``each/manifest.toml`` and
   ``retry/manifest.toml``, files from the first manifest's folder, though
   ``each`` names the second ``../retry/manifest.toml``. The records of the
   invocations for a and for b are kept, the first loop gathered a's result
   alone, and the second loop was never started. Resumed, the run ends with
   the same failure and no record file changes. Started from a manifest two
   folders below the workflows, the names are ``../../each/manifest.toml``
   and ``../../retry/manifest.toml``, both files from there.

   Catches: a failure two levels down handed on as a line's result, the next
   loop started after it, a pass's records written again on resume, each
   workflow named from another folder.

.. test_case:: The command prints a step inside an invoked run by its path and answers it so
   :id: TEST_COMMAND_INVOKED_STEP_ANSWERED_BY_PATH
   :verifies: CREQ_COMMAND_NAMES_INVOKED_STEP, FEAT_INVOKED_PERSON_STEP
   :test_kind: positive
   :coverage: full

   Through the binary: ``run`` exits 3 printing ``instance: second/last`` and
   telling on standard error that it awaits a person for ``second/last``;
   ``answer --instance last`` exits 4 naming the awaited path; and
   ``answer --instance second/last`` exits 0 printing the result.

   Catches: the invoked step's own instance printed.

.. test_case:: A workflow invoking another runs through the command
   :id: TEST_COMMAND_INVOKED_WORKFLOW_RUNS
   :verifies: FEAT_INVOKED_PERFORMED, FEAT_INVOKED_MISMATCH_REFUSED
   :test_kind: positive
   :coverage: partial

   Through the binary: ``check`` passes a manifest invoking another, and
   ``run`` exits 0 printing the result made from the invoked run's. The same
   manifest with the invoked node type's output type changed is reported by
   ``check`` naming the node type, and refused by ``run`` with exit status 4.

.. test_case:: A step answered with a composition made elsewhere has all of it as its output
   :id: TEST_SCRIPTED_MADE_ELSEWHERE_KEEPS_PARTS
   :verifies: CREQ_HOST_MAKES_ELSEWHERE_ANEW
   :test_kind: positive
   :coverage: partial

   A property: for any composition made from a source of its own, a type for
   each of its levels, the step answered with it has an output of its types,
   texts and parts at every place, which the next step is given, though the
   run holds the identifiers it was made under already. Settled twice from one
   record, the records handed over are the same; a run resumed from the first
   of them ends with the same result.

   Catches: reported as it was made, its text alone made the output.

.. test_case:: A composition made elsewhere that the source runs out on fails the step
   :id: TEST_SCRIPTED_MADE_ELSEWHERE_EXHAUSTED_SOURCE
   :verifies: CREQ_HOST_MAKES_ELSEWHERE_ANEW
   :test_kind: error_path
   :coverage: partial

   A step answered with a composition of five contexts in a run whose source
   has four identifiers left: the step fails as the source being exhausted and
   no record is handed over. With six left the run completes, the sixth being
   the next step's output.

   Catches: a source running out part way.

.. test_case:: A list a workflow ends with is taken part by part by the run that invoked it
   :id: TEST_RUNNER_INVOKED_LIST_TAKEN_PART_BY_PART
   :verifies: FEAT_INVOKED_PARTS_KEPT, CREQ_HOST_MAKES_ELSEWHERE_ANEW
   :test_kind: positive
   :coverage: partial

   A workflow of one script ends with a list of two items, the first a list
   itself of two other types. ``check`` finds nothing, each item is a step of
   its own, and the script of the first reads its parts with their types and
   texts. A list of no item runs nothing and the run completes. A text where
   the list is due, and a list with an item of another type, fail the step that
   invoked the workflow, each saying which, with no output in the run's record.

   Catches: its text alone made the output.

.. test_case:: What a workflow makes at the ending it reaches keeps its parts
   :id: TEST_RUNNER_INVOKED_ENDING_KEEPS_PARTS
   :verifies: FEAT_INVOKED_PARTS_KEPT, CREQ_HOST_MAKES_ELSEWHERE_ANEW, CREQ_RUNNER_PASSES_THE_INVOKED_ENDING
   :test_kind: positive
   :coverage: partial

   A workflow ends at ``done`` or ``early`` with a composition of two types.
   At ``done`` a script reading that ending is given both parts with their
   types and texts; at ``early``, which the run passes on as its own, the run
   ends with both.

   Catches: its text alone made the output, where the ending is named.

.. test_case:: A composition is read two workflows deep as it was made, and comes back so
   :id: TEST_RUNNER_COMPOSITIONS_CROSS_TWO_WORKFLOWS_DEEP
   :verifies: CREQ_RUNNER_CARRIES_PARTS, CREQ_RUNNER_HANDS_ON_GLOBALS, FEAT_INVOKED_PARTS_KEPT
   :test_kind: positive
   :coverage: partial

   A property: for any two compositions, of any texts and separators and a
   type for each of their levels, one the input of a step and one the run's
   global. A script two workflows down says of each what types and texts it
   finds at every place, which are those it was made with, and gives both back
   in one composition; the run ends with both, each alike at every place.

   Catches: an input's or a global's text given alone, an input given as it
   is, the result's text answering the step.

.. test_case:: A run handing compositions on resumes from any record it kept to the same end
   :id: TEST_RUNNER_COMPOSITIONS_RESUMED_AT_EVERY_SAVED_STATE
   :verifies: CREQ_RUNNER_CARRIES_PARTS, CREQ_HOST_MAKES_ELSEWHERE_ANEW, FEAT_INVOKED_RESUMED
   :test_kind: positive
   :coverage: partial

   Each of the two items a command prints as a list is handed to a workflow of
   two commands, and the list of what those made is handed to that workflow
   whole. Resumed from the records as they were before
   each of the seven commands, and as they would be had an invoked run ended by
   then with nobody told, the run ends each time with every record as the run
   left alone has it and performs no command again. The last invoked run's
   record holds the list it was given with the parts of its items.

   Catches: a result made anew under other identifiers on a resume, an input
   given anew to a run that has a record.

.. test_case:: An invoked run whose record holds a text goes on with that text
   :id: TEST_RUNNER_INVOKED_RECORD_BEGUN_WITH_A_TEXT
   :verifies: CREQ_RUNNER_CARRIES_PARTS, CREQ_RUNNER_RESUMES_INVOKED
   :test_kind: positive
   :coverage: partial

   A workflow handed a global of two parts awaits a person; answered, a script
   after the answer reads the two parts. With the invoked run's record put in
   place of one begun with the text of that global alone, as an earlier engine
   began it, the script reads that text and no part, and the run completes.

   Catches: an input given anew to a run that has a record.

.. test_case:: A step's failure is handed on as its parameter declares, and one in a list keeps its type
   :id: TEST_RUNNER_FAILURES_CROSS_AN_INVOCATION
   :verifies: CREQ_RUNNER_CARRIES_PARTS
   :test_kind: positive
   :coverage: partial

   A workflow handed a failed step's failure, read beside that step's output,
   and a list whose second item failed. The run completes: inside, the first is
   a text of the type its parameter declares, and the list holds an output and
   a part of the type its failure was declared.

   Catches: a failure given under its own type.

.. test_case:: What a script hands to a workflow it calls, and is given back, keeps its parts
   :id: TEST_RUNNER_COMPOSITIONS_CROSS_A_SCRIPTS_CALL
   :verifies: FEAT_INVOKED_PARTS_KEPT, CREQ_RUNNER_CARRIES_PARTS, CREQ_HOST_MAKES_ELSEWHERE_ANEW
   :test_kind: positive
   :coverage: partial

   A script composes a sheet holding a list, calls a workflow with it, and
   calls it again with what that gave back. In each a person answers, so the
   script runs again, the first call answered from the run's record. What the
   script reads of both, their types and texts at every place, is what was
   made, the person's words among them; a resume of the ended run says the
   same.

   Catches: what a call gives back made of its text alone.

.. test_case:: The lists past a workflow's named endings hold what it made, with its parts
   :id: TEST_RUNNER_LISTS_PAST_ENDINGS_KEEP_THEIR_PARTS
   :verifies: FEAT_INVOKED_PARTS_KEPT, CREQ_RUNNER_CARRIES_PARTS, CREQ_RUNNER_PASSES_THE_INVOKED_ENDING
   :test_kind: positive
   :coverage: partial

   A workflow invoked for each sheet of a list, going on past ``broken`` and
   not past ``halt``. Of four sheets, two broken, the list of the kept is read
   whole and that of the broken part by part, each item with the types and
   texts it was made of; of four whose third halts, what was made there is
   read so. Resumed, both runs end the same.

   Catches: an item's text alone made its output.

.. test_case:: What a router's branch ends a workflow with comes back as the step declares it
   :id: TEST_RUNNER_A_BRANCHS_INPUT_COMES_BACK_AS_DECLARED
   :verifies: CREQ_RUNNER_CARRIES_PARTS, FEAT_INVOKED_PARTS_KEPT
   :test_kind: positive
   :coverage: partial

   A workflow whose router, given a step's list or that step's failure, stops
   with it. The list comes back with its items and their parts; the failure as
   a text of the type the invoking step declares, read by the step after it;
   and where the router goes on, what the next step makes. Resumed, each run
   ends the same.

   Catches: a failure answering the step under its own type, which the run
   refuses.

.. test_case:: A list out of a workflow and a sheet into one run through the command
   :id: TEST_COMMAND_COMPOSITIONS_CROSS_AN_INVOCATION
   :verifies: FEAT_INVOKED_PARTS_KEPT
   :test_kind: positive
   :coverage: partial

   Through the binary, ``check`` passing each: a list of two sheets made in an
   invoked workflow and taken part by part by the one invoking it, each step
   reading its sheet's parts by their types; and the same list made outside and
   read so inside. Each ``run`` exits 0 printing what was read.

=========================================
Evidence on invoking a workflow as a node
=========================================

Measurements behind ``decisions/invocation``, and what was seen when a
development workflow's stage first ran invoked as a node.

.. evd:: A stage of the issue workflow invoked twice in one run on the local model
   :id: EVD_INVOKED_STAGE_ON_THE_LOCAL_MODEL
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: A workflow invoking the issue workflow's check stage for two claims about a fixture ran on the local model in 2 min 37 s, the true claim confirmed and the false one refuted, 33 of its 39 activations charged from the two invoked runs.

   The invoking workflow passed three texts - two claims about the fixture
   ``rotate`` and its task - to two instances of a node type the manifest
   names under ``workflows``, performed by ``workflows/issue/stages/check``,
   and joined their results. That stage holds a loop of up to three
   attempts, so the run held a loop on each of two invocations: a loop
   inside the invoking run, twice, which ``DEC_PAIRING_IS_WIRING`` refuses in
   one graph and which until this feature took a shell script starting one
   run per claim.

   Run with ``agconflo run`` from the branch's build, the model mapping of
   ``workflows/issue/models.toml`` (the local Qwen4 35B A3B preset for small
   steps) and grants of the stage's tool image with the fixture's project
   writable, from 20:38:26 to 20:41:03, exit status 0. The claim "rotate.sh
   leaves server.log as it is when the folder's name contains a space, and
   exits with status 0" came back confirmed and the claim "rotate.sh deletes
   the files in the folder whose names do not end in .log" refuted, each on
   its first attempt, with an experiment and an observation that bear the
   verdicts out.

   The records agree with ``DEC_INVOKED_RECORD_BESIDE_ITS_STEP`` and
   ``DEC_ONE_BUDGET_FOR_AN_INVOCATION``. The invoking run's three texts were
   activations 1 to 3; its first check, activation 4, was recorded in
   ``run.toml.invoked/4-check1.toml`` and spent 18, so the second check was
   activation 23, in ``run.toml.invoked/23-check2.toml``, and spent 15; the
   join was activation 39, and the record's spent count is 39. Each invoked
   run was given 80, its own manifest's budget, the smaller beside the 296 its
   invoking run had left. The invoking record holds each check's spending as
   ``elsewhere = { activations = "18", place = "run.toml.invoked/4-check1.toml" }``
   and its like.

.. evd:: Loops nest in, follow and sit beside one another through invoked workflows, and not in one graph
   :id: EVD_LOOPS_COMPOSED_BY_INVOCATION
   :concerns: WORKFLOW_ISSUE
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: Without a model, a loop inside a loop, a loop over an earlier loop's result and two loops joined were each refused in one graph, and each ran to completion with every loop a workflow of its own invoked as a node, three levels deep.

   Measured for Felix-Ruh/agconflo-issues#4, which asked whether invoking a
   workflow is enough for its two shapes or loops must nest in one graph.
   Workflows of scripts only, each loop going over the lines of a list with a
   router and a binding back declaring its first context, run with
   ``agconflo check`` and ``agconflo run`` built from c026ca7.

   In one graph each shape is refused, check and run alike exiting 4 with no
   record written: the loop inside a loop as "the inputs of 'attempt' come on
   passes no one of which encloses the others ...: 'item' on a first context
   declared, then the passes on which 'omore' takes 'again', 'tried' on a first
   context declared, then the passes on which 'imore' takes 'again'"; the loop
   over what an earlier loop gathered with three such defects, the first
   "'list' on the passes on which 'omore' takes 'done', 'sofar' on a first
   context declared, then the passes on which 'bmore' takes 'again'", both as
   on 52264f8 (``EVD_ONE_LOOP_PER_RUN``); and two loops over one list
   joined as "'sofar' on the passes on which 'omore' takes 'done', 'result' on
   the passes on which 'bmore' takes 'done'".

   With each loop a workflow of its own, each completes with exit status 0. A
   loop over three lines invoking for each a workflow with a loop of two
   attempts spent 32, each invocation 6 and recorded under its own number.
   Three such loops one after another, each over the one before's result,
   held nine loops in one run, three levels deep: spent 70 in 0.08 s. Two
   invoked loops joined spent 48; two in sequence inside one loop's body ran
   alike. With the innermost step a person's, the run stopped six times, at
   ``first/each/attempt`` and on, a resume before each answer changing no
   record file, and completed answered by path. An attempt failing on the
   second line ended the run with exit status 5, the failure naming each
   invoked manifest on the way down, the later loops never started. With its
   router first, a loop over an empty list cost 3 activations and invoked
   nothing; with its router last it invoked its body once on an empty line.

   The issue workflow written as one run - its stages invoked as they are,
   one loop workflow for its edits, tests and fixes, one for its checks and one
   for its revert proofs, git and its checks as tool steps - passed ``agconflo
   check`` with the workflow's model mapping and a grants file, and two faults
   planted in it were reported. That sketch was checked, never run, and is
   kept outside the repository for the workflow's rewrite.

   The shapes are held by ``TEST_RUNNER_LOOPS_NEST_AND_FOLLOW_BY_INVOCATION``,
   ``TEST_RUNNER_RESUMED_INSIDE_NESTED_LOOPS``,
   ``TEST_RUNNER_FAILURE_INSIDE_NESTED_LOOPS_FAILS_THE_RUN`` and
   ``TEST_WIRING_LOOPS_COMPOSED_IN_ONE_GRAPH_REPORTED``.

.. evd:: A workflow invoking itself with no budget overflowed the stack
   :id: EVD_SELF_INVOCATION_WITHOUT_A_BUDGET_OVERFLOWS
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: A workflow whose second step invokes the workflow itself, run with no model mapping and so no budget, aborted after 0.36 s with its thread's stack overflowed, its records nested 47 levels deep.

   ``TEST_RUNNER_RECURSION_STOPS_AT_BUDGET`` as it stood before it was given
   a role without a price, run alone under nextest in a debug build on the
   branch adding runs held to no budget. Its steps are scripts that call no
   model, so each level cost a few milliseconds; a step calling a model
   takes seconds to minutes, and a person sees the run before it gets so
   deep. The process ended with ``fatal runtime error: stack overflow``,
   which no record or exit status of the engine reports.

.. evd:: Each run invoked cost its thread 25 KiB of stack, 88 in a debug build
   :id: EVD_NESTED_RUNS_COST_STACK
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: At e9b78a0 agconflo run of a workflow invoking itself aborted 78 runs deep on a stack of 2 MiB in a release build and 19 in a debug one; on 8 MiB the debug one aborted at 88 and the release one was refused 185 deep, status 4.

   The shape of ``EVD_SELF_INVOCATION_WITHOUT_A_BUDGET_OVERFLOWS`` from the
   command line, the stack set by ``ulimit -s``. Refused, it said "File name
   too long" after the path of the record's lock, 4 KB on standard error.

   .. list-table::
      :header-rows: 1

      * - Stack
        - Release build
        - Debug build
      * - 256 KiB
        - aborted at 7
        - not run
      * - 512 KiB
        - aborted at 17
        - not run
      * - 1 MiB
        - aborted at 38
        - not run
      * - 2 MiB
        - aborted at 78
        - aborted at 19
      * - 4 MiB
        - aborted at 160
        - aborted at 42
      * - 8 MiB
        - refused at 185
        - aborted at 88
      * - 16 MiB
        - not run
        - aborted at 181
      * - 32 MiB
        - not run
        - refused at 185

.. evd:: Kept in a list, a workflow invoking itself ends 185 runs deep on 1 MiB in either build
   :id: EVD_NESTED_RUNS_BUILT
   :evd_kind: measurement
   :observed_on: 2026-12-23
   :observation: On a stack of 1 MiB both builds ran the workflow invoking itself 185 runs deep and ended it with a failed step, exit status 5, in 0.14 and 0.32 s; a person's step 160 runs deep was answered and the run completed.

   Through ``agconflo run``, ``resume`` and ``answer`` on Linux, on the branch
   of ``PR_191``. Run and resumed alike it said "the node second failed: the
   workflow manifest.toml ended with the node second failed: the workflow
   manifest.toml was not started: its record
   2-second.toml.invoked/2-second.toml, nested 186 deep, cannot be kept: File
   name too long (os error 36)". The longest path below the folder it was run
   in had 4,088 bytes.

   Allowed 64 open files, of which every run holds one, it ended 58 deep with
   "Too many open files (os error 24)" and exit status 8, for the last run
   started could not write its record. A file in the place of the records'
   folder ended it one deep with "Not a directory (os error 20)".

   A run that invokes nothing takes more stack than at e9b78a0: it needed
   between 100 and 150 KiB in the release build where 100 were enough, and
   between 500 and 550 in the debug one where it had been 350 to 400.

   What a failed run spent was first counted by reading the records below it
   once more at every level, 1.0 s in the release build and 6.6 in the debug
   one; each run now hands up what it was counted at.

.. evd:: An invoked workflow's tool ran in its invoker's container and image
   :id: EVD_INVOKED_TOOL_RAN_IN_ITS_INVOKERS_IMAGE
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :concerns: COMP_SANDBOX
   :observation: A tool of an invoked workflow naming the container c with the python image ran in the alpine container its invoker's tool had made under the name c, and agconflo check found nothing.

   Run with ``agconflo run`` built from ``c026ca7``: a workflow whose tool
   names ``{ action = "run", container = "c" }`` in the grants' alpine image
   runs ``head -n 1 /etc/os-release``, then a step another workflow performs,
   whose one tool names ``{ action = "run", image = <python by digest>,
   container = "c" }`` and runs ``python3 -c "print(6 * 7)" || echo no python
   here``. The grants list both images. ``agconflo check`` answered "nothing
   found that would refuse a run"; the run answered ``NAME="Alpine Linux"``,
   ``sh: line 0: python3: not found`` and ``no python here``, exit status 0.
   The invoked workflow run alone with the same grants answered
   ``PRETTY_NAME="Debian GNU/Linux 13 (trixie)"`` and ``42``. The sandbox
   found its containers by name alone, so the invoked tool's step went to
   the first container of that name made in the call. Filed as
   Felix-Ruh/agconflo-issues#31.

.. evd:: No manifest in the repository invokes a workflow
   :id: EVD_NO_MANIFEST_INVOKES_A_WORKFLOW
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: Of the 8 files named manifest.toml that git tracks at c026ca7 none holds a workflows table, while 6 hold a tools table.

   ``git ls-files '*manifest.toml' | xargs grep -l '^\[workflows\]'`` listed
   none, and the same over every tracked ``.toml`` file none; the tools
   table, asked the same way, was found in 6 of the 8, so the search does
   find a table that is there. Workflows are invoked only in the tests'
   scratch manifests and in experiments outside the repository
   (``EVD_INVOKED_STAGE_ON_THE_LOCAL_MODEL``).

.. evd:: A run ended by a failure two workflows down kept no failure and none of the failed item's spending in any record
   :id: EVD_FAILED_RUN_RECORDS_REMEASURED
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: The second of three items failing two invoked workflows down ended the run with exit status 5; the top record said spent 4 and held no failure, the failed item's two records said 0, and a resume ended alike, changing no record.

   Felix-Ruh/agconflo-issues#29's measurement taken again, built from the
   work of Felix-Ruh/agconflo-issues#33: the probe of
   ``EVD_ITEM_FAILURE_ENDS_THE_LIST`` with each item's workflow invoked from
   a workflow of one step, its binding keeping no failed item. The top record
   counted the list, the first item and the two activations its workflows
   spent, and named nothing of the second: neither the failure nor its two
   activations, which the failed item's own records, ``5-check`` and the one
   inside it, did not hold either, each run having handed over its record
   before the activation it failed on. The record alone does not tell this
   run from one interrupted at that step. What a resume would count is found
   by replaying the records as the runner now does for a failed item
   (``CREQ_RUNNER_HANDS_ON_THE_BUDGET``); no record is read for what a run
   cost.

.. evd:: A failure through nested invoked workflows names each relative to another folder
   :id: EVD_NESTED_FAILURE_NAMES_PATHS_AS_WRITTEN
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: A script failing three invoked workflows deep was reported naming ../eachf/manifest.toml, relative to the top workflow's folder, and ../retryf/manifest.toml, relative to eachf's; agconflo check named the same manifests by absolute paths.

   Measured on ``c026ca7`` with a probe calling no model
   (Felix-Ruh/agconflo-issues#28). ``runner.rs`` writes an invoked
   workflow's ending into the invoking step's failure with
   ``invoked.manifest``, the path as the naming manifest writes it, though
   the ``Invoked`` it reads also holds ``path``, the file the manifest
   resolves to, which every manifest naming it shares.

.. evd:: A check names an invoked workflow by the joined path, not by its file
   :id: EVD_CHECK_NAMES_THE_JOINED_PATH
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: A fault two invoked workflows down was reported by agconflo check as in proj/mid/../check/manifest.toml when given proj/nested-manifest.toml, and with the absolute folder before it when given an absolute path.

   Measured on ``d06500f``, whose naming is ``main``'s at ``af61d56``, with
   the workflows of ``TEST_COMMAND_FAILED_ITEMS_RUN_END_TO_END`` in a folder
   ``proj`` and ``look.lua`` named ``absent.lua`` in ``check``'s manifest. A
   check names each workflow by ``Project``'s ``manifest``, the naming
   manifest's folder as named joined to the path written there, so its names
   follow the form the first manifest was given in.
   ``EVD_NESTED_FAILURE_NAMES_PATHS_AS_WRITTEN`` saw absolute paths because
   its probe was given one.

.. evd:: A run's record keeps a failure's text, and a resume from another folder prints it as written
   :id: EVD_RECORD_REPLAYS_A_FAILURE_AS_WRITTEN
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: A failure kept as an item's data was written into the run's record and its output naming mid/manifest.toml and ../check/manifest.toml; resumed from another folder, the run printed the same text, both names unchanged.

   Measured on ``d06500f`` with the same workflows run from the folder above
   ``proj``, then resumed from a folder beside it. A name relative to the
   folder a run was started from no longer resolves once its record is
   resumed from another; a name from a folder of the workflows themselves
   does.

.. evd:: A composition lost its parts crossing an invocation either way, and a script passing them on passed on nothing
   :id: EVD_PARTS_GONE_ACROSS_AN_INVOCATION
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: At a490917 a list made by an invoked workflow was refused as a text where a step took it part by part, and a composition handed to one, or its result read as a whole, had no part; agconflo check found nothing in either.

   Model-free probes through the binary, each a workflow of scripts invoking
   another. The record of the invoked run held the parts in every one where
   its own script made them.

   - The result taken part by part ended the run, exit status 5: "block was
     reported producing a text, which each takes part by part for one and
     which has no part: a list is a composition of its items". So did a
     result with no part, an empty list.
   - A script counting ``given.one:parts()`` of what its workflow was handed
     counted 0, exit status 0.
   - A script composing its output from the parts of what it was handed, as
     one passing on a list does, made an empty context. The run completed,
     two workflows deep and at an ending alike, and nothing of the list
     reached its result.

.. evd:: A list grown on each pass and handed through an invoked workflow is recorded whole on each pass
   :id: EVD_CROSSING_COST
   :evd_kind: measurement
   :observed_on: 2026-12-22
   :observation: Sixty passes, each handing in and taking back a list grown by five short parts, took 230 ms and 325 kB of records crossing as text, and 2080 ms and 1670 kB crossing with their parts; items that are texts cost the same either way.

   Release builds of a490917 and of a prototype making each context that
   crosses anew, parts of parts included; the medians of 7 runs of processor
   time, the binaries taking turns, and the bytes of the invoking run's
   record and of the invoked runs' together. The scripts read only text, so
   that both give the same result, and did.

   .. list-table::
      :header-rows: 1

      * - Workflow
        - As text
        - With parts
      * - 300 items, each a text handed in and one taken back
        - 950 ms, 90 + 81 kB
        - 960 ms, 90 + 81 kB
      * - One list of 3000 short parts handed in and taken back
        - 30 ms, 239 + 50 kB
        - 60 ms, 380 + 189 kB
      * - 60 passes, the list grown by 5 parts of about 13 bytes on each
        - 230 ms, 177 + 149 kB
        - 2080 ms, 873 + 797 kB
      * - 12 passes, a sheet grown by 3 fields of 600 bytes on each
        - 30 ms, 169 + 144 kB
        - 50 ms, 190 + 162 kB

   The 60 passes with a script in the invoked workflow's place recorded
   39 kB: there each pass holds the parts of the one before by reference,
   where across an invocation each holds them anew, as each held their text.

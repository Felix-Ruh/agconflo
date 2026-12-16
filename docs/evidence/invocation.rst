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

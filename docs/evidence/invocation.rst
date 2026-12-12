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

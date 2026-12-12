=========================
The record-goals workflow
=========================

The development workflow that records approved stakeholder goals in the
requirements graph, and the flaws its runs have shown.

.. workflow:: The record-goals workflow
   :id: WORKFLOW_RECORD_GOALS
   :path: workflows/record-goals

   Given a brief listing stakeholder goals the maintainer has approved, it
   records each as a ``stkh_req`` in the right file under
   ``docs/stakeholder/``, checks the change, and stops at an approval step
   with the change staged (``STKH_SELF_HOSTING``). It opens nothing, pushes
   nothing and merges nothing. Its model mapping names deepseek-v4.1-flash
   through OpenRouter, from before ``DEC_WORKFLOWS_ON_THE_LOCAL_MODEL``; the
   reasons for its structure are the decisions of ``docs/decisions/workflows.rst``,
   their measurements in ``docs/evidence/workflows.rst``.

   **The brief** is the only input: each approved goal a numbered line quoting
   its statement, a quoted text beginning ``Agconflo shall``, optionally with
   ``(stakeholder: user)``, then an optional ``Maintainer's note:``. A goal
   without a stakeholder gets the one of the existing goal most like it. The
   note is checked sentence by sentence against each draft, and every need id
   it names must be cited by some body. ``briefs/`` holds the briefs of #55
   and #29, the two past pull requests the workflow is measured on, from
   ``1f67ee4`` and ``437f302``, against what they merged, ``a3a4066`` and
   ``3778551``.

   **Running it**, from the repository's root with Docker running and
   ``cargo build`` done: ``sh workflows/record-goals/prepare.sh ../run-55
   1f67ee4 [certificates]``, then ``sh workflows/record-goals/run.sh ../run-55
   workflows/record-goals/briefs/pr55.txt``. ``run.sh`` needs
   ``OPEN_ROUTER_API_KEY``, given to that one command, and only at the
   maintainer's word (``RULE_NO_PROVIDER_KEY_FROM_THE_ENVIRONMENT``).
   ``prepare.sh`` builds the two tool images - the ubc one from the version
   ``scripts/get-ubc.sh`` pins - clones the repository from GitHub at the
   commit into ``<run>/work`` (ubc grants its licence by the remote), and
   fills in the image ids and the work folder. ``run.sh`` keeps the record in
   ``<run>/run.toml`` and stops where ``agconflo`` stops; exit 3 is the
   approval step, after which ``git -C <run>/work diff --cached`` is the change.

   **What it does.** Once: the brief's statements and stakeholders, the
   stakeholder files, every goal and every need the brief names, the rules of
   writing a need meant for a workflow step, the stakeholders' definition and
   an example goal, all from the graph or the files. Then one loop per goal,
   the judge's output its state, a router passing it back to ``head`` and the
   judge while it names a goal and a pass: ``pick_file`` (a listed file),
   ``keywords`` (4 to 8 words for the decisions), ``neighbours`` (2 to 4
   needs to name, each with a quoted sentence), ``naming`` (id, title,
   precedent, stakeholder), ``place`` (after which goal), ``intro`` (the
   file's introduction or UNCHANGED) and ``draft`` (the directive), each
   checked by a script and asked again with the reasons, at most three times.
   A script splices the draft in, a ``write_file`` step writes it, and ubc
   checks the project. The review, one kind of finding per step: closing
   words, claims no need supports, each sentence naming a need against that
   need's statement, and each sentence of the maintainer's note. The judge
   counts a finding as a defect only when it quotes the rule it breaks word
   for word; a defect sends the goal back, at most three passes. At the end:
   ubc over the whole change, every statement with its stakeholder, nothing
   outside ``docs/stakeholder/``, every named need cited; a model writes the
   pull request's description, and the run waits at ``approval``. A run on
   three goals takes up to an hour and a few hundred activations.

   **Changing it.** Its documents are written by hand
   (``DEC_WORKFLOW_SCRIPTS_SHARE_A_MODULE``); what the scripts share is
   ``lib/help.lua``. A model step is ``m_<name>.lua``, a script step
   ``s_<name>.lua``, a script writing a tool step's command
   ``s_cmd_<name>.lua``. ``@UBC_IMAGE@`` and the placeholders of
   ``grants.template.toml`` stay in the committed files for ``prepare.sh`` to
   fill. A change is run on both briefs before it is relied on
   (``DEC_WORKFLOW_PER_KIND_OF_CHANGE``), and against a stub model first, a
   local server answering ``/v1/chat/completions`` in the OpenAI shape.

.. flaw:: A need the brief names can go uncited
   :id: FLAW_BRIEF_NEED_LEFT_UNCITED
   :flaw_status: open
   :seen_in: EVD_BRIEF_NEED_LEFT_UNCITED
   :concerns: WORKFLOW_RECORD_GOALS

   On #29, version 10 ended not ready because no body cited the measurement
   its note names, where the rewrite's run cited it. Which of the brief's
   needs concern a goal is left to the step choosing its neighbours.

.. flaw:: A goal goes on at the pass limit with a defect open
   :id: FLAW_GOAL_GOES_ON_WITH_A_DEFECT_OPEN
   :flaw_status: open
   :seen_in: EVD_REWRITE_ON_THE_WEAK_MODEL
   :concerns: WORKFLOW_RECORD_GOALS

   Each run of the rewrite on the weak model kept one. The final step then
   says the change is not ready, and a person decides.

.. flaw:: The bodies argue relations need by need
   :id: FLAW_RELATIONS_ARGUED_NEED_BY_NEED
   :flaw_status: open
   :seen_in: EVD_RECORD_GOALS_ON_TWO_PULL_REQUESTS
   :concerns: WORKFLOW_RECORD_GOALS

   The merged pull requests argue one or two relations at length.

.. flaw:: A goal's place within its file is a guess
   :id: FLAW_PLACEMENT_IS_A_GUESS
   :flaw_status: open
   :seen_in: EVD_RECORD_GOALS_ON_TWO_PULL_REQUESTS
   :concerns: WORKFLOW_RECORD_GOALS

   #55 put its goals a few goals earlier than the workflow does.

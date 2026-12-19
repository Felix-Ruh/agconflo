=====================
The Agconflo workflow
=====================

The one development workflow that replaces the issue workflow's chained
stages and the record-goals workflow, built as its planning board draws
it, and the maintainer's rulings on it.

.. workflow:: The Agconflo workflow
   :id: WORKFLOW_AGCONFLO
   :path: workflows/agconflo-workflow

   Works one issue from its text to a pull request of its own, in one run of
   the engine: understanding and reproducing, a plan whose every decision
   rests on research or an experiment, the change and its tests, a review
   by hypotheses each tested by experiment, the findings filed, and the
   proof. It is being built in ``PR_151`` and its folder holds nothing yet;
   until it replaces them, ``WORKFLOW_ISSUE`` and ``WORKFLOW_RECORD_GOALS``
   are the workflows to run.

   Its requirement is its planning board,
   https://claude.ai/artifact/L4GNe7sCvkFbupgfmLiqQf
   (``DEC_PLANNING_BOARD_IS_THE_REQUIREMENT``), recorded element by element
   as needs (``DEC_BOARD_ELEMENTS_AS_NEEDS``).

.. dec:: The workflow is built as its planning board draws it
   :id: DEC_PLANNING_BOARD_IS_THE_REQUIREMENT
   :dec_status: accepted
   :decided_on: 2026-12-19
   :decided_in: PR_151
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall be built as its planning board draws it, the engine gaining every feature the board needs.

   The maintainer's words of 2026-12-19, asked what to do where the build
   has to differ from the board: "then the engine misses a feature and we
   need to add an engine feature. My ask wasn't what to do if it has to
   differ, because that board is now the requirement. And the engine is
   built for the requirements. So may question was how to make sure that
   it *doesn't* differ, and to validate/test that it doesn't. Again, the
   engine conforms to our needs; it's still the core idea".

.. dec:: One workflow replaces the issue and record-goals workflows
   :id: DEC_ONE_WORKFLOW_REPLACES_TWO
   :dec_status: accepted
   :decided_on: 2026-12-19
   :decided_in: PR_151
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo shall hold one development workflow in workflows/agconflo-workflow and remove the issue and record-goals workflows once it passes its acceptance runs.

   The maintainer asked on 2026-12-19 for the unified workflow to be
   "just called workflow or agconflo_workflow and replace the old ones,
   which get removed or moved", then chose its place and the removal of
   both. Its check on recording goals is the first new issue that asks
   for it, since running the record-goals workflow's old briefs again
   would teach it those issues (``RULE_NO_OLD_ISSUE_AS_A_BENCHMARK``); the
   maintainer agreed to that correction. Removed rather than moved, since
   git keeps their history and a moved copy would be one more thing for
   the graph to describe.

.. dec:: The workflow's quality comes first and its runtime later
   :id: DEC_QUALITY_BEFORE_RUNTIME
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_151
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall have every value that bounds its work set for the quality of its result first, and cut for runtime only from measured runs.

   The maintainer's words of 2026-12-18: "the first goal is to make the
   implementation quality good, even if it takes hours and hours. later we
   can optimize and cutt things. It probably still makes sense to have the
   ranker already there." The tries, the caps, the ranking's top N and the
   snowballs' caps are chosen so.

.. dec:: Every step of the workflow uses the one local model
   :id: DEC_ONE_MODEL_FOR_EVERY_STEP
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_151
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall have every model step, the gut check included, answered by the one local model.

   The maintainer's words of 2026-12-18, of the gut check drawn for "a
   small model": "nono, for now everything should use that one model, what
   I said was only meant to say it's a small step and *could* be done by a
   small model; but loading another one would definitely be slower."

.. dec:: The review checks the rules of the change's activities one by one
   :id: DEC_RULES_CHECKED_BY_ACTIVITY
   :dec_status: accepted
   :decided_on: 2026-12-19
   :decided_in: PR_151
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall ask of each rule of the activities a change goes through, and of each decision the markers nearest its changed lines name, whether the change breaks it.

   Rules link to activities and tools, never to files, so the board's
   "rules linked to the changed files" would find none: on 2026-12-18 no
   rule was linked to a file, and 209 of 390 accepted decisions were named
   by a marker. Of the 181 rules not meant for chats alone, 116 apply
   during implementing, testing, writing needs, the metamodel, committing
   or recording. The maintainer chose this of three on 2026-12-19, over
   every rule one by one and over none; the open "Rules broken" branch
   stays beside it, and the rules the gate checks are left to the gate.

.. dec:: The review has a seventh kind of hypothesis, on what the change costs
   :id: DEC_COST_HYPOTHESES
   :dec_status: accepted
   :decided_on: 2026-12-19
   :decided_in: PR_151
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall have its review state what its change could make slower where code runs often, each a hypothesis its experiment settles by measuring before and after.

   From Felix-Ruh/agconflo-issues#36: the six kinds drawn ask nothing of a
   change's cost, which the maintainer's own self-review asks ("the cost
   on hot paths, measured when a hot path changes"). Chosen by the
   maintainer on 2026-12-19 over leaving it to the regressions.

.. dec:: A ruling given at an ask is proposed until the maintainer accepts it
   :id: DEC_RULING_AT_AN_ASK_PROPOSED
   :dec_status: accepted
   :decided_on: 2026-12-19
   :decided_in: PR_151
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall record a ruling its caller gives at an ask as a proposed decision quoting the caller.

   The run cannot know who answered. The maintainer's words of 2026-12-19:
   "I don't really review the RPs currently. You ask me, like you do right
   now and then record it as decided." So a chat agent asks the
   maintainer about each such decision, as about any other a run
   proposed, and records it accepted with the maintainer's words, before
   the pull request is merged (``RULE_NO_PROPOSED_DECISION_MERGED``),
   which is never the workflow's to do.

.. dec:: Online research searches through a SearXNG instance of Agconflo's own
   :id: DEC_OWN_SEARCH_INSTANCE
   :dec_status: accepted
   :decided_on: 2026-12-19
   :decided_in: PR_151
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall search the web through a SearXNG instance of its own, of the image and settings dsh's uses, started when it is not running.

   The maintainer pointed at "the tool also used by dsh" on 2026-12-18.
   dsh's instance has no port on the host and sits on dsh's own Docker
   network, so the workflow's containers cannot reach it; the maintainer
   chose an instance of Agconflo's own on 2026-12-19 over opening dsh's.
   How the research tool reaches it is settled by experiment.

.. dec:: A phase or a group of the board is a section of one workflow document
   :id: DEC_BOARD_PHASE_IS_A_SECTION
   :dec_status: proposed
   :decided_on: 2026-12-20
   :decided_in: PR_154
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall build each phase and group of its board as a named section of the workflow document holding its steps.

   Seven of the board's arrows run from a step of one phase to a step of
   another, and eight from phase to phase; a section of one document, which
   the engine reads but does not run by, keeps each of them one binding.

   The alternatives lose:

   - **A workflow invoked for each phase.** An invoked workflow takes its
     inputs as parameters and gives one output, so the seven arrows between
     phases' steps would each become a parameter, a binding to it and the
     output the step before feeds: three elements where the board draws one.
   - **A document of its own for each phase.** A workflow is one document
     today, and a group within a phase, as the tests' four kinds within the
     build, would still need a section.

.. dec:: An arrow carrying several things is one binding for each
   :id: DEC_BOARD_ARROW_IS_ITS_BINDINGS
   :dec_status: proposed
   :decided_on: 2026-12-20
   :decided_in: PR_154
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall build an arrow of its board as one binding for each thing its label names between the arrow's two ends, each binding labelled with the arrow.

   A label names what an arrow hands on, its things split by commas and
   after the route it is taken on, as "test wrong: why" or "the edit, the
   verdict, the whole history". An arrow leaving a router hands on the
   router's inputs, and a binding reads one input of a router
   (``USE_ROUTED_INPUT``), so "the edit, the verdict, the whole history" is
   three bindings; an arrow that only orders is one. Check 2 counts them.

   The alternatives lose:

   - **One composition made by the step before.** A router makes no
     output, and an arrow from phase to phase hands on what several steps
     made, so neither could compose them.
   - **One binding for an arrow, whatever it carries.** A step is given
     what it reads by name; a binding carrying three things would make the
     step take them apart again, which the board does not draw.

.. dec:: An arrow from phase to phase is the bindings between their steps carrying what it names
   :id: DEC_BOARD_PHASE_ARROW_IS_ITS_BINDINGS
   :dec_status: proposed
   :decided_on: 2026-12-20
   :decided_in: PR_154
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall build an arrow of its board from one phase to another as the bindings from the earlier phase's steps to the later phase's steps carrying what the arrow names, each labelled with the arrow.

   The board draws what a phase hands on to a later one as one dashed arrow
   down its right side ("the issue, facts, what repro showed"), not one
   arrow for each step reading it, so check 2 holds each binding between
   the two phases to name one of those things and each of them to be
   carried at least once.

   The alternatives lose:

   - **An arrow for each step reading it, drawn on the board.** The
     maintainer asked for the board to be "mainly the graph and clear
     things"; the long dashed arrows were drawn to keep it so.

.. dec:: The board's endings are the workflow's, given their status by its launcher
   :id: DEC_BOARD_ENDINGS_GIVEN_STATUS_BY_THE_LAUNCHER
   :dec_status: proposed
   :decided_on: 2026-12-20
   :decided_in: PR_154
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall end each run at a named ending of its own, its launcher exiting with the status the board writes beside that ending.

   "ends 3" means today's behaviour was not shown, while ``agconflo``
   exits 3 where a step awaits a person (``DEC_EXIT_STATUS_PER_ENDING``),
   which a run of this workflow also does; the two would be one status.
   The engine ends the run at the named ending and says which; the
   launcher, which also makes the run's clone and grants, gives the status.

   The alternatives lose:

   - **The workflow's statuses given by the engine.** They would collide
     with Agconflo's own, as 3 does.
   - **A step failing on purpose for each ending.** A failure is not an
     ending; the run would read as broken where it decided as designed.

.. dec:: The arrows of the board that only order stay arrows
   :id: DEC_BOARD_ORDERING_ARROWS_STAY
   :dec_status: proposed
   :decided_on: 2026-12-20
   :decided_in: PR_154
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall build each arrow of its board that hands on nothing as a binding that orders its two steps and hands on nothing.

   Eight arrows of the board carry no label, as the maintainer chose on
   2026-12-18 for the ones that only order ("just leave it empty for the
   order only ones"). The board is the requirement
   (``DEC_PLANNING_BOARD_IS_THE_REQUIREMENT``), so they stay, and the engine
   gains a binding that orders alone.

   The alternatives lose:

   - **Dropping them.** It changes the board, which is the maintainer's to
     do, and the two steps could then run in either order, as the baseline
     before the reproduction.
   - **A binding whose context the later step ignores.** A step would read
     a context only to be ordered, which its script must then not use: an
     order hidden in data, as #4's first plan warned.

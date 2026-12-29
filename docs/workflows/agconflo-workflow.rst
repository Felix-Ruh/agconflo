=====================
The Agconflo workflow
=====================

The one development workflow that replaces the issue workflow's chained
stages and the record-goals workflow, built as its planning board draws
it, and the maintainer's rulings on it.

.. workflow:: The Agconflo workflow
   :id: WORKFLOW_AGCONFLO
   :path: workflows/agconflo-workflow
   :replaces: WORKFLOW_ISSUE, WORKFLOW_RECORD_GOALS

   Works one issue from its text to a pull request of its own, in one run of
   the engine: understanding and reproducing, a plan whose every decision
   rests on research or an experiment, the change and its tests, a review
   by hypotheses each tested by experiment, the findings filed, and the
   proof. It merges nothing.

   **Running it.** ``cargo build``, once for each machine ``sh
   workflows/agconflo-workflow/prepare.sh``, then ``sh
   workflows/agconflo-workflow/run.sh --issue N --project DIR --profile
   workflows/agconflo-workflow/profiles/agconflo``. The run works in a clone
   of ``DIR`` at its commit checked out, or at ``--base``, in a new folder or
   the one ``--out`` names, and takes hours. Its pull request goes into the
   branch the profile names, or the one ``--into`` does. It is refused, with status 2,
   where the issue has a branch or an open pull request already, where the
   app's files are missing, or where ``agconflo check`` would refuse the
   workflow. With ``--ask`` a person at standard input answers its asks;
   without, each takes its default. ``--pause OUT``, from any terminal, has a
   run finish the step it performs and begin no other, which may take minutes;
   ``--resume OUT`` goes on with a run that was paused or stopped, ``--gate`` runs the project's checks alone, and
   ``--structure`` prints what a run would follow.

   **How it ends**, as the exit status: 0 committed, its pull request ready;
   1 a step failed twice the same way; 2 refused; 3 what the issue says is
   the case could not be shown; 4 the project's checks fail before any
   change; 5 no edit passed; 6 the checks fail on the finished work; 7 a
   requirement stands that would have to change; 8 the issue asks for
   nothing; 9 the change is wrong, and so was its one correction, why being
   recorded in a pull request of its own; 10 a step awaits an answer; 11 it
   was paused. One that ends with 1, 5, 6, 7 or 9
   tells its draft why. The run folder holds ``journal.txt``,
   ``run.toml`` with the records of what it invoked beside it, ``said-all.txt``
   and the clone in ``work/project``.

   **A profile** is a folder whose ``profile.sh`` says how a project is worked
   on; ``run.sh`` names the settings it has to set and those it may. A
   project without a graph sets none of the graph's, and no step is offered
   its tools. ``profiles/agconflo`` is Agconflo's own.

   **Trying a change.** ``sh workflows/agconflo-workflow/scenarios.sh`` runs
   it on its fixtures with a stand-in for the model, once for each scenario
   in about two minutes, and holds what the runs took to the board. ``sh
   workflows/agconflo-workflow/fixtures/try.sh FIXTURE NEW/FOLDER`` runs it
   whole on a fixture with the model ``models.toml`` names.

   ``prepare.sh`` builds the image of its tools for the Docker daemon at
   hand and fetches the crates they build from into
   ``~/.cache/agconflo-workflow``, or ``$AGCONFLO_WORKFLOW_CACHE``;
   ``search/start.sh`` starts its search service where it does not run and
   prints the address its tools reach it at. The service runs until
   ``docker rm -f agconflo-searxng`` takes it away, which a change of its
   settings or its image needs too.

   ``commands/`` holds what its steps do at GitHub and on the web, each a file run in a
   container as ``sh workflow/<name>.sh``, the folder granted as
   ``workflow`` and the clone as ``project``; the head of each file says
   what it takes and gives. ``commands/test.sh`` proves them against stubs
   in about a minute, or those whose name holds a word it is given. It
   needs the image, ``git`` and ``jq``.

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
   :dec_status: accepted
   :decided_on: 2026-12-22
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

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: An arrow carrying several things is one binding for each
   :id: DEC_BOARD_ARROW_IS_ITS_BINDINGS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_154
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall build an arrow of its board as one binding for each thing its label names between the arrow's two ends, each binding labelled with the arrow.

   A label names what an arrow hands on, its things split by commas and
   after the route it is taken on, as "test wrong: why" or "the edit, the
   verdict, the whole history". An arrow leaving a router hands on the
   router's inputs, and a binding reads one input of a router
   (``USE_ROUTED_INPUT``), so "the edit, the verdict, the whole history" is
   three bindings; an arrow that only orders is one. Check 2 holds each to
   the arrow's ends, not to a count the label does not give
   (``DEC_BUILT_ARROW_JOINS_ITS_ENDS``).

   The alternatives lose:

   - **One composition made by the step before.** A router makes no
     output, and an arrow from phase to phase hands on what several steps
     made, so neither could compose them.
   - **One binding for an arrow, whatever it carries.** A step is given
     what it reads by name; a binding carrying three things would make the
     step take them apart again, which the board does not draw.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: An arrow from phase to phase is the bindings between their steps carrying what it names
   :id: DEC_BOARD_PHASE_ARROW_IS_ITS_BINDINGS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_154
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall build an arrow of its board from one phase to another as the bindings from the earlier phase's steps to the later phase's steps carrying what the arrow names, each labelled with the arrow.

   The board draws what a phase hands on to a later one as one dashed arrow
   down its right side ("the issue, facts, what repro showed"), not one
   arrow for each step reading it, so each binding between the two phases
   carries one of those things and each of them is carried at least once;
   check 2 holds each to the arrow's ends (``DEC_BUILT_ARROW_JOINS_ITS_ENDS``).

   The alternatives lose:

   - **An arrow for each step reading it, drawn on the board.** The
     maintainer asked for the board to be "mainly the graph and clear
     things"; the long dashed arrows were drawn to keep it so.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The board's endings are the workflow's, given their status by its launcher
   :id: DEC_BOARD_ENDINGS_GIVEN_STATUS_BY_THE_LAUNCHER
   :dec_status: accepted
   :decided_on: 2026-12-22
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

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The arrows of the board that only order stay arrows
   :id: DEC_BOARD_ORDERING_ARROWS_STAY
   :dec_status: accepted
   :decided_on: 2026-12-22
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

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A loop of the board is an instance invoking a workflow of its contents
   :id: DEC_BOARD_LOOP_IS_AN_INVOKED_WORKFLOW
   :dec_status: superseded
   :decided_on: 2026-12-22
   :decided_in: PR_161
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall build each loop of its board as one instance taking its list part by part and invoking a workflow that holds the loop's contents, the instance labelled with the loop.

   ``PR_154`` planned a loop of one step as that step's instance taking
   the list itself. Then the loop is built by no element of its own,
   where check 2 holds each need to one: 11 of the board's 19 loops hold
   one step, and two of those steps are forks, "the same defect?" and
   "breaks it?", which built as routers run part by part only inside a
   workflow (``USE_EACH``). One form serves all 19.

   The alternatives lose:

   - **A section for a loop whose steps sit in the workflow taking its
     list.** Two forms for one construct, the one taken by whether a fork
     is inside, and the two loops of one fork would invoke all the same.
   - **The step's instance taking the list, as planned.** The loop would
     be built by nothing.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A fork of the board is a router or a step with endings
   :id: DEC_BOARD_FORK_ROUTES_OR_ENDS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_161
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall build each model or code fork of its board as a router whose branches are its routes or as a step whose node type names endings that are its routes.

   A route leaving the loop its fork is in, "code wrong" out of "Each
   failed test", ends the loop's workflow there, and a workflow's ending
   names no router (``USE_ENDINGS``); a route that only orders, "any
   failed?" into the review, is a router's branch an order names
   (``USE_AFTER``), and an order follows no ending. Which a fork is
   follows from where its routes go, and check 2 takes either.

   The alternatives lose:

   - **Routers alone.** A route leaving its workflow could not be built.
   - **Steps with endings alone.** A route that only orders could not be
     built, and an ask is a person's router, whose step names no endings
     (``USE_NODE_ENDINGS``).

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A GitHub step of the board is a tool holding a secret
   :id: DEC_BOARD_GITHUB_STEP_HOLDS_A_SECRET
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_161
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall build each GitHub step of its board as a tool naming a secret and each tool step as a tool naming none.

   The board's legend draws a GitHub step "as the app, in a wired step no
   model can call": the app's key is a granted secret, and no model is
   offered any tool of a container holding one (``USE_MANIFEST_TOOLS``); a
   tool step "runs a command in the sandbox". The structure printed names
   each tool's secrets, so check 2 tells the two apart.

   The alternatives lose:

   - **One kind for both.** A GitHub step built without the key would pass
     check 2 and fail its first run.
   - **A name the node type keeps for GitHub steps.** A name holds nothing
     the engine enforces.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: Every element of the built workflow is labelled with the needs it builds
   :id: DEC_BOARD_ELEMENTS_LABELLED_BY_THEIR_NEEDS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_161
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall label each instance, binding, order, section and ending it is built of with the ids of the needs of its board that the element builds, separated by spaces.

   A label is any text (``DEC_LABEL_ON_INSTANCES_AND_BINDINGS``), so it
   names needs by their ids. A step and a section of the board are one
   element each. An arrow into a loop is a binding of the loop's instance
   and the parameter it fills inside, several elements for one arrow. And
   three pairs of marks name one ending, once as a fork's exit where
   nobody is asked and once as its ask's route: "neither: ends 7" and
   "stop: ends 7", "NONE: ends 8" and "agree: ends 8", "none in 3 tries:
   ends 5" and "stop: ends 5". A run that asks nobody takes the ask's
   default (``USE_DEFAULT``), so both reach one ending, labelled with both.
   A note beside a loop, "**Net:** ...", is built by nothing.

   The alternatives lose:

   - **One need to a label.** The paired marks could not both be built.
   - **A table of the correspondence kept beside the workflow.** One more
     file to keep true, where a label travels with its element into the
     structure printed.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A model step asks its question word for word as the graph holds it
   :id: DEC_BOARD_QUESTION_ASKED_WORD_FOR_WORD
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_162
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall have each model step's script hold the question the graph records for that step word for word.

   The plan the maintainer approved in a chat on 2026-12-19 had check 3
   compare "each model step's question word for word from its need", which
   ``PR_151`` records as "each model step's question, the rules of its
   activity, and each limit against the decision naming its value". The
   question is a need (``DEC_BOARD_QUESTION_IS_A_NEED``) and the script
   holds the same text,
   compared with each run of blanks taken as one, so either may wrap its
   lines as it likes.

   The alternatives lose:

   - **A module generated from the graph, required by every script.** A
     generated file committed, and a generator kept beside the check.
   - **The script reading its question during the run.** A script reads no
     file, and the graph a run reaches is that of the project it works on,
     not Agconflo's.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A model step is given its activity's rules as a global context
   :id: DEC_BOARD_RULES_GIVEN_AS_GLOBALS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_162
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall give each model step the rules of its question's activity as a global context its node type reads, named rules_ and the activity's id without ACT_ in lower case.

   ``RULE_STEP_GIVEN_THE_RULES_OF_ITS_ACTIVITY`` asks it, and the board
   draws no step giving rules. A global context is the engine's way for a
   step to read what is not wired to it (``DEC_DECLARED_PARAMETERS``);
   whoever starts the run gives it as an argument
   (``DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT``). The 16 activities each
   give a step of a workflow between 2 and 35 rules, those whose audience
   is ``all`` or ``workflow``, measured on 2026-12-20.

   The alternatives lose:

   - **A step querying the rules, bound to each model step.** An instance
     and 48 arrows the board does not draw, into every loop's workflow as
     parameters.
   - **The rules written into each question.** Fixed when written,
     Agconflo's own where another project is worked on, and untrue once a
     rule changes.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The issue's text reaches the model steps as a global context
   :id: DEC_BOARD_ISSUE_TEXT_A_GLOBAL
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_162
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall give the issue's text to each model step reading it as a global context its node type reads.

   The board's description says: "The issue's text reaches most model
   steps and is not drawn each time." It is a heading, which check 1
   leaves out (``NOTE_BOARD_CHECK_EXPECTED``), so no need recorded it
   until this one. The global comes from the step reading the issue, named
   for it in the top workflow
   (``DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT``).

   The alternatives lose:

   - **A binding from "Read the issue" to each model step reading it.**
     Arrows the board says it does not draw, each entering a loop's
     workflow as a parameter, and every one refused by check 2.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A block of the board asking several questions is a workflow of model steps asking one each
   :id: DEC_BOARD_BLOCK_OF_SEVERAL_QUESTIONS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :follows: DEC_ONE_QUESTION_PER_MODEL_STEP
   :statement: Agconflo's one development workflow shall build a model block of its board that asks several questions as one instance invoking a workflow in which a model step of its own asks each of them.

   ``STKH_SMALL_STEPS`` asks that each step put one question to a model, and
   the board draws several such steps as one block where nothing else of the
   board lies between them: "3 model steps: subject, problem, change", "2
   model steps: a title, words to search", "model steps: approach, changes,
   tests, pitfalls". So the block is one instance, as every block is, and
   its workflow holds the steps its text counts, each recorded, resumed and
   given its rules by itself. What a block of code runs between two scripts,
   a search or a query, can stand in such a workflow too.

   The alternatives lose:

   - **One script asking all of them.** First decided so in this pull
     request, and against ``DEC_ONE_QUESTION_PER_MODEL_STEP``: the answers
     would be one step's, lost together where one fails.
   - **An instance for each question beside the others of the board.** The
     board draws one block, and a step built twice is refused
     (``DEC_BOARD_ELEMENTS_LABELLED_BY_THEIR_NEEDS``).

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: What is inside a block of the board is labelled by its questions alone
   :id: DEC_BOARD_BLOCK_DRAWN_CLOSED
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall label each model step inside a block of its board with the question it asks there and no other element inside a block with a need of its board.

   The board shows a block closed, so its inside builds nothing the board
   draws, and naming any of it would claim a second element for a need built
   already. The question tells which model step inside asks what, which
   check 3 holds.

   The alternatives lose:

   - **Everything inside labelled with the block.** The workflow of an
     experiment is invoked by five blocks, and each of its elements would
     name all five.
   - **Every element of the workflow labelled, as outside a block.** There
     is no need of the board for it to name.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A question several blocks ask is recorded once and linked to each
   :id: DEC_BOARD_QUESTION_SHARED
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's requirements project shall record a question that several steps of a workflow's board ask as one need asked at each of those steps.

   The five blocks running an experiment, "repro", "Experiment" twice,
   "review-n" and "base-n", ask the same questions of different claims,
   through one workflow.

   The alternatives lose:

   - **The question recorded once for each step.** Five copies of one text
     to keep alike (``RULE_ONE_COPY_LINKED``).

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: What a step needs from further back comes along its board's arrows
   :id: DEC_BOARD_CONTEXT_HANDED_ALONG_ITS_ARROWS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall hand a step what a step further back made or was given only along a path of its board's arrows, the binding labelled with every arrow of the path.

   An arrow's label names what it is for, and a step often needs more of
   what led to it: "Correct the plan" is handed "the results", and needs
   the plan the claims were taken from; "passed?" is handed "BUILD's
   status", and hands on "the edit, its diff, the history so far". A tool
   between two steps gives back only what its command printed. The board
   shows the way such a context takes, arrow after arrow, so the binding
   names that way, and a context that no path of arrows leads to a step
   cannot be given to it. What reaches nearly every step is a global
   context instead (``DEC_BOARD_ISSUE_TEXT_A_GLOBAL``).

   The alternatives lose:

   - **Each step packing what it was given into what it makes.** A tool
     cannot, and what a step reads would then hide in a context named for
     something else.
   - **More arrows on the board.** The maintainer asked for it to be
     "mainly the graph and clear things".
   - **A binding labelled with the last arrow alone.** Nothing would tell a
     context drawn to a step from one wired past the board.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A route only a step's text names is labelled with the step
   :id: DEC_BOARD_ROUTE_IN_A_STEPS_TEXT
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall label a binding taking a fork's route that only the fork's text on its board names, and no arrow draws, with the need of that fork.

   Two forks write a way back that no arrow draws: "passed?", "or again, 3
   tries", back to the edit, and "proves it?", "no: fix it, 2 times", back
   to the test. An ending a step's text names, "fails: ends 6", is labelled
   with the step already (``NOTE_BUILT_CHECK_EXPECTED``).

   The alternatives lose:

   - **Two arrows added to the board.** It says what is meant, and is the
     maintainer's to change.
   - **The binding labelled with an arrow near it.** It would name a way the
     context does not take.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: An edit is tried three times before the caller is asked
   :id: DEC_BOARD_EDIT_TRIES
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: STEP_PASSED
   :value: 3
   :statement: Agconflo's one development workflow shall make an edit at most 3 times where the build refuses it.

   The board's: "or again, 3 tries". The issue workflow's cap was the same.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The gut check refuses an edit twice at most
   :id: DEC_BOARD_GUT_CHECK_REFUSALS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: STEP_APPROVED
   :value: 2
   :statement: Agconflo's one development workflow shall commit an edit its gut check has refused 2 times.

   The board's: "yes, or after 2 no's: a commit". The maintainer, on
   2026-12-18: "This should be able to say "not approved" only twice, after
   that the edit gets automatically accepted."

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A revert-proof test proving nothing is fixed twice at most
   :id: DEC_BOARD_REVERT_PROOF_FIXES
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: STEP_PROVES_IT
   :value: 2
   :statement: Agconflo's one development workflow shall fix a revert-proof test that proves nothing at most 2 times.

   The board's: "no: fix it, 2 times". The maintainer, on 2026-12-18: "if a
   test of those doesn't proof anything it should be able to fix the test up
   to 2 times".

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A wrong test is fixed three times before the code counts as wrong
   :id: DEC_BOARD_TEST_FIXES
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: STEP_FIX_THE_TEST
   :value: 3
   :statement: Agconflo's one development workflow shall fix a failed test judged wrong at most 3 times and then take the code as wrong.

   The board's: "3 times, then as code wrong". The maintainer, on
   2026-12-18: "For the ones where the test was wrong it should correct the
   test up to 3 times."

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A wrong experiment is fixed three times before the code counts as wrong
   :id: DEC_BOARD_EXPERIMENT_FIXES
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: STEP_FIX_THE_EXPERIMENT
   :value: 3
   :statement: Agconflo's one development workflow shall fix a review's experiment judged wrong at most 3 times and then take the code as wrong.

   The board's: "3 times, then as code wrong". The maintainer, on
   2026-12-18, of the hypotheses: "When these fail it should probably be the
   same as with the tests."

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A run files three findings at most
   :id: DEC_BOARD_FINDINGS_FILED
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: PART_FINDINGS
   :value: 3
   :statement: Agconflo's one development workflow shall take at most 3 findings of a run on to its tracker.

   The board's: "3 at most", as the issue workflow's
   (``DEC_ISSUE_WORKFLOW_THREE_ISSUES_A_RUN``).

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The twenty best-scored hypotheses are tested
   :id: DEC_BOARD_HYPOTHESES_TESTED
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: STEP_SORT
   :value: 20
   :statement: Agconflo's one development workflow shall test the 20 hypotheses of a review that score highest.

   The board leaves the number open, "a generous top N", and the maintainer
   said on 2026-12-18: "the first goal is to make the implementation quality
   good, even if it takes hours and hours. later we can optimize and cutt
   things. It probably still makes sense to have the ranker already there."
   The issue workflow's five lists of at most four gave at most 20, each
   tested. No run of this workflow has measured it: it is open to change once
   runs show how low a hypothesis that held had scored
   (``DEC_QUALITY_BEFORE_RUNTIME``).

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: What a change touches is followed for five rounds at most
   :id: DEC_BOARD_ITEM_ROUNDS
   :dec_status: superseded
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall go through the items its understanding turns up in at most 5 rounds.

   The maintainer took the loops that add items on 2026-12-18 as the agent
   proposed them: "Every snowball stops when a round brings nothing new,
   with a cap set for quality first." A fifth round looks at what stands four
   references from what the issue names. No run has measured how many rounds
   end by themselves, so the value is open to change once one has.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: Research follows its queries for five rounds at most
   :id: DEC_BOARD_QUERY_ROUNDS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: PART_RESEARCH_EACH_QUERY
   :value: 5
   :statement: Agconflo's one development workflow shall research one alternative of a decision in at most 5 rounds of queries.

   Capped as the items are (``DEC_BOARD_ITEM_ROUNDS``), and open to change
   the same: "one more query" after each answer, until the facts answer the
   question.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: Test cases noticed on the way are followed for three rounds at most
   :id: DEC_BOARD_CASE_ROUNDS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: PART_TESTS_EACH_POSITIVE_CASE, PART_TESTS_EACH_EDGE_CASE, PART_TESTS_EACH_NEGATIVE_CASE, PART_TESTS_EACH_REVERT_PROOF_CASE
   :value: 3
   :statement: Agconflo's one development workflow shall write the test cases of one kind in at most 3 rounds.

   A case noticed while writing another is written in the next round. Fewer
   than the items' five (``DEC_BOARD_ITEM_ROUNDS``): each case adds a test
   the project keeps and runs from then on. Open to change once a run has
   measured it.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: Named fields and lists are what the workflow's steps hand on
   :id: DEC_BOARD_SHEETS_AND_LISTS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall hand on what a step found out as a composition of named fields, or as a list of such.

   The board's arrows carry several things under one name, "its list", "the
   findings kept", "the edit, its diff, the history so far". A composition
   of ``NAME:`` and what goes under it reads as headed text to a model and a
   person, and field by field to a script, each field still the context it
   was made as (``lib/sheet.lua``). It crosses into an invoked workflow with
   its parts by Felix-Ruh/agconflo-issues#74.

   The alternatives lose:

   - **Text taken apart by its marks**, as the issue workflow's ``KEY:
     value`` lines are: a field holding such a line of its own is read as
     another, and what a field came from is lost.
   - **A context type for each thing handed on.** Some sixty types, and an
     invoked workflow for every place where two steps ask alike of
     different things.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A tool of the workflow runs a file
   :id: DEC_BOARD_COMMANDS_ARE_FILES
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall run each tool as a script of its folder commands, which a run is granted read-only, and take what is the project's own from the settings.

   The issue workflow wrote the commands of ``read``, ``search``, ``list``
   and ``graph`` into four manifests, each a line of up to 900 characters
   and none tested but by a run. Here 37 manifests name them as ``sh
   workflow/look.sh read "$1" "$2"``, and
   ``commands/test/project_cases.sh`` holds each script to what it does on a
   project of its own.

   The alternative loses:

   - **The commands in the image.** Each change of one would need the image
     built again, and a run would not show which it used.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: Every step of the work is a commit saying its kind
   :id: DEC_BOARD_STEP_COMMITTED_BY_ITS_KIND
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall commit each edit of its work by itself in the run's clone, its subject saying which kind of edit it is.

   "Run it twice" takes the change out and leaves its tests in, the count of
   a test's fixes is held against three, "revert-label" proves changes and
   passes over texts, and the review is told what each test is for. All four
   read it from the subjects, ``wip change: ...``, ``wip negative test:
   ...``, ``wip fix: ...``; the last commit replaces them, and they stay at
   ``refs/agconflo/work``.

   The alternative loses:

   - **The kinds handed from step to step.** A tool would be given lists it
     has to match with the commits again, and the board draws no arrow from
     the tests to "revert-label".

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The project's own checks are one of the new tests' results
   :id: DEC_BOARD_GATE_AMONG_THE_RESULTS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall run every new test by its own command and then, where each passed, the project's whole gate, and take the gate as one more result.

   The board says "All new tests run together (GATE)" and hands on "each
   result", while a gate gives one status and one log. A test that stood
   before and fails now is a failed test too, judged as any other: is it the
   test or the code?

   The gate runs the new tests as well, so after one has failed it fails for
   the same reason. It was run beside them at first, and the first whole run
   of the workflow then asked of the gate, too, whether it or the code was
   wrong. Once each new test passes, what fails stood before.

   The alternatives lose:

   - **The gate's log taken apart into tests.** Its form is each project's
     own.
   - **The new tests alone.** A regression an old test shows would first be
     seen by the last gate, which ends the run.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A change the checks do not need is told, and does not end the run
   :id: DEC_BOARD_UNCAUGHT_CHANGE_TOLD
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall say in the message of its work how many of its changes the project's checks did not catch once taken out, or could not be taken out alone.

   The board says of "revert-label" that the gate "must fail", and draws
   nothing for one that passes. Four of six changes could not be taken out
   alone in one run (``EVD_TRY_NODE_ON_A_FIXTURE``), and nothing is left to
   do at that point but to file or to end. A gate that could not run is
   told apart from one that failed.

   The alternative loses:

   - **The run ending there.** Hours of work, reviewed and passing, thrown
     away for a missing test, which the reader of the pull request can
     judge.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: One claim is given three commands to settle it
   :id: DEC_EXPERIMENT_ATTEMPTS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall try at most 3 commands to settle one claim, and one alone where the command is given.

   As the issue workflow does, whose 20 checks of one run took 24 attempts
   and left none unsettled (``EVD_TRY_NODE_ON_A_FIXTURE``). A command given,
   by the step setting an experiment right or for the code before the
   change, would show the same a second time.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A name common to many files is not followed
   :id: DEC_COMMON_NAME_LEFT_OUT
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall leave a name that stands in more than 12 of a project's files out of its search for what a change touches.

   Each file found is an item a model looks at. Of the 1356 names Agconflo's
   own code defines with an underscore or a capital inside, counted on
   2026-12-21 over its 368 files outside the graph, 1347 stand in at most 12
   files; the other nine are words such as ``is_empty``, ``as_str`` and
   ``node_type``, in up to 57. The review looks for a caller no list held
   (``MARK_NET_THE_REVIEW_S_REGRESSIONS_BRANCH_CATCHES``).

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: Three pages of a search are read
   :id: DEC_PAGES_READ_PER_SEARCH
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall read the first 3 pages a search of the web finds that no earlier search of the same round found.

   Each page is a model step of its own, and a search that misses is made
   again by "one more query", up to five rounds
   (``DEC_BOARD_QUERY_ROUNDS``). Open to change once runs show how often the
   page that answers came later.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The Rust tool reads an edit as a model writes it
   :id: DEC_EDIT_BLOCK_READ_BY_THE_RUST_TOOL
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_EDIT_SEPARATOR_IN_A_HEADING
   :statement: Agconflo's workflow-edit shall apply an edit from the one block of text a model step answers with, each mark in it a line of its own, and refuse one whose marks it cannot tell.

   ``workflow-edit edit BLOCK`` beside ``file PATH FIND PUT``: the board
   draws "apply" as one tool given the edit, and a tool is handed its inputs
   as they are (``DEC_ARGUMENTS_NAMED_IN_ORDER``), so nothing stands between
   the answer and the command that could take it apart.

   The alternative loses:

   - **The block taken apart in shell.** Three texts with any content, held
     by quoting and one pattern, tested by no test of the workspace.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: No edit reaches into git's own folder
   :id: DEC_EDIT_LEAVES_GIT_ALONE
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO, WORKFLOW_ISSUE
   :statement: Agconflo's workflow-edit shall refuse an edit of a file that lies in a folder named .git, by its name or through a link.

   A line of ``.git/config`` names a program git runs, ``core.fsmonitor``
   among them, and the commands pushing the work run git beside the app's
   key. A model writes where it is told to, and what tells it may come from
   a page of the web or an issue. The commands holding the key also run git
   on a clone of their own (``DEC_GITHUB_REACHED_FROM_A_CONTAINER``); this
   keeps the clone's git as the launcher made it for every other step.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: What is the project's own lies in a profile folder
   :id: DEC_BOARD_PROFILE_A_FOLDER
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall take all that is a project's own from one folder, its profile, which a run is granted read-only beside the workflow's commands.

   ``profile.sh`` sets what the launcher needs and a command for each thing
   a tool asks of the project: its build, its checks, its graph, the rules
   of an activity, the requirements among some ids. A command longer than a
   line is a script beside it. Agconflo's are tried on its own graph; a
   project without a graph leaves those settings empty, and the tools of a
   graph are then offered to nobody (``DEC_TOOL_PROVIDED_WHEN_ITS_SETTING_IS_SET``).

   The alternative loses:

   - **One file of settings**, as the issue workflow's profile is: Agconflo's
     check of its graph is one line of 526 characters there.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The launcher resumes a run past a step's failure
   :id: DEC_RUN_RESUMED_AFTER_A_FAILURE
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall have its launcher resume a run a step's failure stopped, until the same failure stops it twice in a row.

   A resume performs the failed step again
   (``DEC_RUN_ENDING_FAILURE_UNRECORDED``), and a run of hours holds
   hundreds of model steps, each of which may meet a server that is
   starting. The same failure twice is one that a third try would meet as
   well; a step that found no usable answer in five tries meets it at once,
   being answered from the record (``EVD_RUN_ENDED_OVER_A_LENGTH``), unless it
   is begun anew (``DEC_LAUNCHER_BEGINS_A_FAILED_STEP_ANEW``).

   The alternatives lose:

   - **A number of resumes.** Three passing failures in three places would
     end a run that is getting on.
   - **The run left for a person to resume.** It works overnight, and the
     stages of the issue workflow were each lost for less.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The launcher exits with a status for each ending
   :id: DEC_ENDING_AS_THE_LAUNCHERS_STATUS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall have its launcher exit with the status its board gives the ending a run reached, 9 where the change was found wrong and 10 where the run awaits an answer.

   The board writes "ends 0" and "ends 3" to "ends 8", the issue workflow's
   statuses, and of the other exit only that "the run fails". ``agconflo`` itself
   exits 0 at every ending and names it in the record (``USE_ENDINGS``), and
   its 3 for a run awaiting a person would be the board's 3.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A tool's output is limited where it is made
   :id: DEC_BOARD_OUTPUT_CUT_BY_ITS_COMMAND
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall have each command cut what it prints to what its reader needs, and grant every tool 500000 bytes.

   One limit serves all tools of a run, and an issue with its comments, the
   work's changes and a whole file have to come whole, while a build's log
   of any length says what matters at its start and its end. So a log is cut
   to 12000 or 20000 bytes by its command, and the changes are refused where
   they pass 400000, about a tenth of what the model holds.

   The alternative loses:

   - **The issue workflow's 12000 bytes for all.** It reads its issue on the
     host, uncut; read by a tool, Felix-Ruh/agconflo-issues#4 with its
     comments, 92 kB, would lose its middle, with one line saying so.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: Runs are held to the board by what their records hold
   :id: DEC_RUNS_HELD_TO_THE_BOARD
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's board tool shall name each step, arrow, loop and text of a workflow's board that none of the runs whose records it is given took.

   Check 4 of ``PR_151``: "Model-free runs on a stub model take every arrow
   and reach every ending." ``board-check taken NEEDS STRUCTURE RECORD...``
   reads the records, those of invoked runs among them, against the
   structure they ran. A step is taken once performed, a text once a run
   ended there or its element was used, and an arrow once a step was given,
   by the binding that joins the arrow's two ends, a context its source
   made, at the ending the binding takes; an empty one, a declared first
   text and one handed on from further back do not count. An arrow that
   only orders is taken once its step ran after what it follows.

   The alternatives lose:

   - **A list of the steps each scenario passes, written beside it.** It
     says what its author believes, and has to be changed with every step.
   - **The steps alone.** Two arrows into one step, an edit's first try and
     its return, would both count as taken by either.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: What went wrong is written without the app's key, and pushed as it was written
   :id: DEC_WRONG_TURN_WRITTEN_WITHOUT_THE_KEY
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall write why a change was wrong into a commit of its own on the code the run started from, in a container without the app's key, and push that commit with another tool.

   A ``wrong_turn`` (``DEC_WRONG_TURN_IS_A_NEED_TYPE``) is written by the
   project's own script, which runs the programs the clone holds to check
   the graph, and a model's edits may have changed those. So the step calls
   two tools. ``write_wrong_turn`` lays the code the run started from out in
   a copy, has the profile's ``RECORD_WRONG_TURN`` write there and keeps the
   result as ``refs/agconflo/wrong``, with none of the run's work in it. The
   other, holding the key, pushes that commit to a branch named by the run's
   and the commit's time and opens its pull request, naming the run's draft.
   Each finds what it did when it is called again, as the launcher resumes a
   failed step (``DEC_RUN_RESUMED_AFTER_A_FAILURE``).

   The pull request names the issue without closing it, so a later run on
   the issue is not held back by it. A project whose script cannot write it
   fails the step: the run ends as failed and says why, for a record lost
   without a word is what this step is there against.

   The alternatives lose:

   - **One command doing both.** The clone's programs would run beside the
     key.
   - **Written on the run's own branch.** The board has it "in its own PR":
     merging it must not bring the wrong change with it.
   - **One branch for each issue.** A second run's record would replace the
     first's where that is not merged yet.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The launcher prints the structure the build is held to the board by
   :id: DEC_STRUCTURE_PRINTED_BY_THE_LAUNCHER
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall have its launcher print the structure a run would follow under the grants it writes for one, for the check holding the build to its board to read.

   ``agconflo check`` prints a structure only where nothing would refuse a
   run (``DEC_STRUCTURE_PRINTED_BY_CHECK``), and a workflow with tools is
   refused without grants. The launcher writes a run's, so ``run.sh
   --structure`` with the rotate fixture's profile lets the check of the
   build see also a setting, a folder or a secret that a tool names and no
   run is given. It needs no project, no key, for which it writes a line
   saying there is none, and no tool image: the grants name the small one
   the tool tests pin, which is looked for and never run.

   The alternatives lose:

   - **Grants of the check's own.** A second list of the settings, and a
     tool naming one the launcher does not give would pass the check and be
     refused at the first run.
   - **The structure printed without grants.** The engine would print a
     structure no run could follow, for one caller.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The workflow reaches GitHub from commands in a container holding its app's key
   :id: DEC_GITHUB_REACHED_FROM_A_CONTAINER
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_170
   :concerns: WORKFLOW_AGCONFLO, TOOL_GH
   :statement: Agconflo's one development workflow shall reach GitHub only by commands of its own, run by wired steps in a container that is given its app's key as a file and offers no tool to a model.

   ``DEC_ISSUE_WORKFLOW_LOGINS_WIRED`` keeps the issue workflow's pushes on
   the host, because no container could be given a login that a model's
   call did not reach as well. Since then a secret belongs to the tools
   naming it, a container holding one is closed to every model
   (``DEC_TOOL_SECRET_AS_A_MOUNTED_FILE``, ``DEC_SECRET_CONTAINER_NEVER_CALLED``),
   and the board draws six GitHub steps in the run
   (``DEC_BOARD_GITHUB_STEP_HOLDS_A_SECRET``). For this workflow this
   decision takes that one's place; the issue workflow keeps its own.

   Each step is one file of ``commands/``, by GitHub's REST API with
   ``curl``, ``openssl`` and ``jq``, and by GraphQL for marking a pull
   request ready, which REST does not offer. ``openssl`` alone reads the
   key; the token goes from a variable of the shell to ``curl``'s standard
   input, so neither stands on a command line, in a file or in what is
   printed. Commits are made as
   ``DEC_WORKFLOW_RUN_COMMITS_AS_ITS_ACCOUNT`` says, and nothing merges.

   The alternatives lose:

   - **``gh`` in the image.** It takes its token from its environment, and
     its answer to a lost connection does not tell whether GitHub took the
     call (``DEC_GITHUB_CALL_MADE_AGAIN``).
   - **Staying on the host.** The six steps would be no steps of the run:
     neither recorded, nor resumed, nor held to the board.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: No program the clone names runs beside the app's key
   :id: DEC_NO_PROGRAM_OF_THE_CLONE_BESIDE_THE_KEY
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_170
   :concerns: WORKFLOW_AGCONFLO, TOOL_GIT
   :supported_by: EVD_CLONE_SETTING_READ_THE_KEY
   :statement: Agconflo's one development workflow shall run git beside its app's key only in a clone whose own git settings are those a plain clone has, without the clone's hooks and without looking into its submodules.

   The commands that push run ``git`` in the container holding the key, on
   a clone other steps have written to, a model's edits among them, and
   ``git`` runs programs its settings name. So the names of the clone's
   settings are read first, which runs nothing, and any beyond the core
   ones ``git init`` writes, the remotes', the branches' and the user's
   ends the command before it asks GitHub for anything.

   The alternatives lose:

   - **Each dangerous setting overridden.** ``git`` has dozens that name a
     program and gains more; the list would be right on the day it is
     written.
   - **Nothing but a refusal to edit ``.git``.** The need for the key to be
     safe would rest on every tool that writes the clone.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: Each GitHub command's token is good for what that command does alone
   :id: DEC_APP_TOKEN_NARROWED_TO_ITS_COMMAND
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_170
   :concerns: WORKFLOW_AGCONFLO, TOOL_GH
   :statement: Agconflo's one development workflow shall make a new installation token of its GitHub App for each command that reaches GitHub, asked for with the one repository and the permissions that command needs.

   A command ends within minutes and a token holds an hour, so one token a
   command does what ``DEC_WORKFLOW_APP_TOKEN_FOR_EACH_CALL`` gets from one
   for each call; the app's own token is dated as there. GitHub gives a
   token less than the app may do where the request, made anyway, asks for
   less: reading an issue then cannot push, and pushing cannot touch the
   tracker.

   The alternatives lose:

   - **The app's whole reach for each command.** A mistake in one command
     could write where that command never has to.
   - **An app for each repository.** Two keys to keep where one is kept.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: What the branch holds is asked of GitHub before each push
   :id: DEC_BRANCH_STATE_ASKED_OF_GITHUB
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_170
   :concerns: WORKFLOW_AGCONFLO, TOOL_GH
   :statement: Agconflo's one development workflow shall make each commit it pushes on the commit GitHub says its branch is at, and push nothing where the clone does not hold that commit's tree.

   ``run.sh`` kept the last pushed commit and tree in its variables. A
   step of a run keeps none, and a run may be resumed in another process.
   A commit made through the API has another id than the clone's, so the
   tree is what the two share: the changes sent are those between the
   branch's tree and the clone's ``HEAD``. A tree the clone does not hold
   means that somebody else pushed. A push whose answer was lost is found
   done when it is made again, by the tree and the message.

   The alternatives lose:

   - **The state in a file beside the clone.** It says what a step
     believes, not what the branch holds, and a step that dies between the
     push and the file leaves it wrong.
   - **The state handed from step to step.** Arrows the board does not
     draw.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The plan's commit is marked in the clone
   :id: DEC_PLAN_COMMIT_MARKED_IN_THE_CLONE
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_170
   :concerns: WORKFLOW_AGCONFLO, TOOL_GIT
   :statement: Agconflo's one development workflow shall set the ref refs/agconflo/plan in its clone to the plan's commit each time it pushes a plan.

   The work's changes are those since the plan: the review reads them as a
   diff, and the work is one commit on the plan's
   (``DEC_ISSUE_WORKFLOW_PUSHES_THREE_TIMES`` for the issue workflow, whose
   script kept the commit in a variable). A plan written anew, on what a
   person wants kept, is pushed again and moves the ref on. The ref is set
   before the push, so a push made again finds it, and is never pushed.

   The alternatives lose:

   - **The commit's id handed from step to step.** Arrows the board does
     not draw.
   - **The commit found by its message.** A second plan has the same one.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A failed call to GitHub is made again only where that cannot do a thing twice
   :id: DEC_GITHUB_CALL_MADE_AGAIN
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_170
   :concerns: WORKFLOW_AGCONFLO, TOOL_GH
   :statement: Agconflo's one development workflow shall make a call to GitHub that failed for the moment again at most twice, and one that opens, files or comments only where GitHub did not take it.

   A run takes hours, and one answer of 502 would lose it. Reading a
   thing, sending a blob, a tree or a commit, and moving a branch to a
   commit come out the same when done twice. Opening a pull request,
   filing an issue, commenting and making a branch do not: after a lost
   answer the thing may be there, so the command says so and stops. Made
   again are a lost or refused connection and the statuses 429, 500, 502,
   503 and 504, and 403 where GitHub says it is a rate limit; the wait is
   what ``Retry-After`` asks, up to 60 s, else 2 s and then 4 s. A call is
   given up after 10 s without a connection, 20 s without a byte, or
   300 s; GitHub ends a request itself after 10 s of work. A search GitHub
   says it did not finish is asked again alike.

   The alternatives lose:

   - **``curl --retry``.** It files again after a timeout, as it cannot
     tell a filing from a read.
   - **No second try.** A step that failed is run again only when a person
     resumes the run.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The commands are proved against a stub answering at GitHub's own name
   :id: DEC_COMMANDS_PROVED_AT_GITHUBS_NAME
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_170
   :concerns: WORKFLOW_AGCONFLO, TOOL_GH
   :supported_by: EVD_GITHUB_COMMANDS_RUN_BY_THE_ENGINE, EVD_ISSUE_READ_FROM_A_CONTAINER
   :statement: Agconflo's one development workflow shall prove its GitHub commands unchanged against a stub that its test makes answer as api.github.com, and give the commands no setting that names another address.

   The test's containers resolve the name to the stub and trust the
   authority that signed its certificate, as the grants' ``hosts`` and
   ``trust`` let a run do. So what is tested is what runs, the checking of
   the certificate included, and a wrong setting can send the token
   nowhere else. The stub is ``crates/workflow-stub``, built in the tools'
   image; it keeps the repository with git and refuses what GitHub refuses
   (``NOTE_STUB_OF_GITHUB``), so a push is proved by the clone's own tree
   id.

   The alternatives lose:

   - **An address as a setting.** One more place the token could be sent.
   - **The real GitHub.** Each test would leave branches, issues and pull
     requests, and no failure could be asked for.
   - **A curl put before the real one, sending plain HTTP to a stub.** A
     failure before GitHub took a call and one after are told apart by
     whether TLS was reached, so the calls never made twice could not be
     tried.
   - **A stub in Python**, whose library serves TLS. The repository holds
     none (``DEC_NO_PYTHON_IN_THE_REPOSITORY``).

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A command's list is split by the record separator
   :id: DEC_LIST_SPLIT_BY_RECORD_SEPARATOR
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_170
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall have each command that prints a list put the character U+001E between two items, take it out of every item's text, and print nothing where there is no item.

   Unicode calls it the record separator. An issue or a page may hold any
   character, this one too, so what makes the split certain is that the
   command takes it out of each text it prints. The engine takes such a
   list apart item by item (Felix-Ruh/agconflo-issues#72).

   The alternatives lose:

   - **An empty line, or a line of dashes.** Issues are full of both, and
     taking those out would change what a model is given.
   - **NUL.** No shell variable holds it.
   - **JSON.** Its reader would be a step the board does not draw.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The tracker is searched for any of a finding's first six words
   :id: DEC_TRACKER_SEARCHED_FOR_ANY_WORD
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_170
   :concerns: WORKFLOW_AGCONFLO, TOOL_GH
   :supported_by: EVD_TRACKER_SEARCH_ANY_WORD
   :statement: Agconflo's one development workflow shall search its tracker for issues, open or closed, holding any of the first six words given, and hand on the first eight that GitHub answers with.

   A known issue missed is filed twice. Asked for every word, GitHub
   missed 3 of 10; asked for any of six, none. It costs the model more
   issues to look at, eight where often one came back, and quality comes
   first (``DEC_QUALITY_BEFORE_RUNTIME``). Six words are what five ``OR``
   join, the most GitHub takes. Marks GitHub reads as commands are taken
   out of the words, so none can leave the repository or exclude an issue.
   Eight issues are what the issue workflow asks for; each comes with up
   to 4000 characters of its text where that gave 500, since each is now
   judged on its own.

   The alternatives lose:

   - **Every word, as the issue workflow asks.** The three misses.
   - **GitHub's hybrid search.** It missed two, answers ten searches a
     minute, and was tried with a person's login only.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The search service is published at the address of Docker's default bridge
   :id: DEC_SEARCH_AT_THE_BRIDGES_GATEWAY
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_170
   :concerns: WORKFLOW_AGCONFLO, TOOL_DOCKER
   :supported_by: EVD_SEARCH_REACHED_FROM_A_TOOL
   :statement: Agconflo's one development workflow shall publish its search service at the gateway address of Docker's default bridge alone, at a port of its own, and hand its tools that address as a setting.

   The engine puts a container whose tool asks for the network on that
   bridge. ``DEC_OWN_SEARCH_INSTANCE`` left open how such a container
   reaches the service, and two ways worked. The gateway's address stays
   the same when the service is made again, so the grants of a run that is
   resumed still hold. Only this machine and its containers reach it.

   ``search/start.sh`` starts the image dsh uses, by its digest of today,
   with dsh's settings but for the name and a ``secret_key`` of its own
   made at each start, with no capabilities and a read-only root; it
   leaves alone one that runs, and prints the address. The port, 18888, is
   SearXNG's own 8888 and 10000.

   The alternatives lose:

   - **The service's own address on the bridge.** It changed from one start
     to the next.
   - **A port on 127.0.0.1**, as other services of this machine have: no
     container reaches it.
   - **The host's network for the tool.** The engine gives none, and it
     would reach every service of the machine.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A page is fetched only from a public address the command checked itself
   :id: DEC_PAGE_FROM_A_CHECKED_ADDRESS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_170
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_PAGE_COMMAND_REFUSED_THIS_MACHINE
   :statement: Agconflo's one development workflow shall connect for a web page, and for each page it is sent on to, only to a public IPv4 address that its command looked up and checked before connecting.

   A page's address may come from a model, which read it on a stranger's
   page, and a tool's container reaches this machine and its networks. The
   host is taken out of the address by ``trurl``, which reads one as
   ``curl`` does; its addresses are looked up, and one that is private,
   the machine's own, link-local, shared or reserved refuses the page.
   ``curl`` is then told to connect to the address checked whatever the
   page's address says, so neither a second answer of the name's server
   nor a host the two read differently leads elsewhere. Each redirect goes
   the same way, five at most. IPv6 is left out: Docker's bridge has none
   here, and a machine's public IPv6 address is its own.

   Two limits: a machine that has a public IPv4 address of its own is not
   told from any other, and where the only way out is a proxy, as in dsh,
   no page is read, since the proxy would do the looking up.

   The alternatives lose:

   - **Refusing addresses by how they are written.** ``0x7f.1``, a name
     that answers 127.0.0.1 and a redirect all pass.
   - **``curl -L`` with the first address checked.** The redirect is where
     a stranger chooses the address.
   - **A network without the private ranges.** Docker offers none, and the
     engine gives the bridge.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A page is given as w3m prints its main part, at most 100000 bytes of it
   :id: DEC_PAGE_AS_W3M_PRINTS_IT
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_170
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_PAGE_TEXT_COMPARED
   :statement: Agconflo's one development workflow shall give a web page as the text w3m prints of its main part, without running its scripts, cut at a line's end within 100000 bytes with a line saying how much is left out.

   ``w3m`` runs no script and is handed the page rather than its address.
   The main part is what stands in the page's ``main`` element, or the
   whole where it has none. The longest page of documentation measured
   gave 86161 bytes, so 100000 cuts few, and a step reads one page. At most
   10000000 bytes of a page are read, unpacked, and a site that sends
   nothing for 15 s, or is not done after 60 s, is given up. What is no
   text is said to be none by its type or its bytes. All of these end with
   status 3, apart from the page (0) and a wrong call (2), so a workflow
   can go on without the page.

   The alternatives lose:

   - **lynx.** The same text with a mark for each button and frame.
   - **A browser.** It would show pages that are nothing without their
     scripts, three of the 50 measured, by running a stranger's code
     beside the network.
   - **The whole page.** A third of what a model reads of GitHub's pages
     would be menus.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A search gives ten results, each with its excerpt
   :id: DEC_SEARCH_GIVES_TEN_RESULTS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_170
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_OWN_SEARCH_ANSWERS, EVD_OWN_SEARCH_LEFT_WITH_ONE_ENGINE
   :statement: Agconflo's one development workflow shall hand on the first ten results of a web search, each with its title, its address and at most 600 characters of its excerpt, and fail a search that no engine answered.

   Five results held the answer to 8 of 10 questions, and the tenth held
   one more; the page after it is a second search. Excerpts matter where
   the page itself refuses a program, as Stack Overflow's do. A search
   without a result prints nothing; one where every engine asked was
   silent is asked again after 5 s and then fails, since "nothing found"
   would be untrue. That may come: two engines are all the settings the
   maintainer chose turn on (``DEC_OWN_SEARCH_INSTANCE``), and one of them
   stopped answering within the hour it was tried in.

   The alternatives lose:

   - **Every result.** Up to 30 came back, for the model to weigh each.
   - **An empty list where the engines are silent.** A decision would then
     rest on a search that never happened.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The workflow's tools run in one image
   :id: DEC_ONE_IMAGE_FOR_THE_TOOLS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_170
   :concerns: WORKFLOW_AGCONFLO, TOOL_DOCKER
   :supported_by: EVD_COMMANDS_IMAGE_COST
   :statement: Agconflo's one development workflow shall run its project's checks, its GitHub commands and its web commands in containers of one image, which its prepare script builds.

   It is the issue workflow's image with ``curl``, ``openssl``, ``trurl``
   and ``w3m``. The steps are kept apart by their containers, which hold no
   more than their tools name, not by their images. Built on the machine,
   an image has another id each time, and a manifest names an image by its
   id or not at all (``DEC_TOOL_NAMES_ITS_ENVIRONMENT``), so the tools take
   the grants' one image.

   The alternatives lose:

   - **A small image for GitHub and the web.** 384 MB and a second build
     beside an image that is needed anyway, and an id that would have to be
     written into a manifest at every build.
   - **A published image for each.** One more publisher would be trusted
     beside the app's key.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The tool image is tagged by what it is built from
   :id: DEC_TOOL_IMAGE_TAGGED_BY_ITS_SOURCES
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_170
   :concerns: WORKFLOW_AGCONFLO, TOOL_DOCKER
   :supported_by: EVD_IMAGE_GONE_WITH_ITS_TAG
   :statement: Agconflo's one development workflow shall tag its tool image with a digest of the files it is built from and build it only where no image has that tag.

   A run names its image by id for all its hours, and other checkouts of
   the repository are prepared meanwhile. With one tag for all, the last
   one prepared takes the others' image away. Now checkouts that agree
   share one image, those that differ each keep theirs, and preparing again
   costs half a second. An image with newer packages of the same sources is
   built once the old one is removed by hand; images no checkout names any
   more stay until then too.

   The alternatives lose:

   - **A tag for each checkout.** The same image built again for each, and
     none of them known when a checkout is gone.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: An item that begins with a name is read into one layout, whatever stands between
   :id: DEC_NAMED_ITEMS_READ_INTO_ONE_LAYOUT
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_NAMED_ITEMS_ON_THE_LOCAL_MODEL
   :statement: Agconflo's one development workflow shall ask for items about a file or a need in the layout NAME: TEXT and read what a model answers into it, asking again only where no name begins an item.

   Code sorts these items by their name: what was looked at already, which
   file to edit, which requirement to analyse. The model puts a dash where
   a colon was asked for, quotes, a line number or bold around the name,
   and each says the same. ``lib/forms.lua`` takes the marks off and moves
   the line into the text, where it is still of use. An item naming nothing
   cannot be sorted and is asked for again, with the reason.

   What several items say of one file is joined to one, as each file is
   looked at once and all that was said of it has to reach that step.

   The alternatives lose:

   - **Refusing every other mark.** A second answer, 5 to 30 s of the
     model, for a dash.
   - **The name found by each step that sorts.** Seven steps read such
     items, and one that forgets takes a whole sentence for a path.
   - **Two questions, one for the names and one for each text.** It would
     double the steps for what one line holds.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The runs without a model are answered question by question, as a scenario says
   :id: DEC_SCENARIOS_ANSWER_BY_QUESTION
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall be run on its fixture with a stand-in for the model that knows each question by its text and answers what a scenario says for it.

   The runs of ``DEC_RUNS_HELD_TO_THE_BOARD`` have to take the ways a model
   takes seldom: a test judged wrong three times, an experiment to be
   fixed, a finding found filed already. ``scenarios.sh`` runs each scenario
   of a fixture through the launcher, so the grants, the tools in
   their containers, the project's checks and git are the real ones; GitHub
   and the web are stand-ins among the profile's commands, and
   ``workflow-stub model`` answers. A scenario gives answers to a question's
   id, in order, each where the prompt holds a text or always; what it does
   not give comes from ``base.json``, which works the issue straight
   through. It says the status and the ending its run reaches, and an
   answer of its own that was never asked for fails it, as the run then went
   another way than was meant.

   A question the scenario has no answer for fails the call and with it the
   run, naming the question. So a step asking something new, or asking once
   too often, is seen.

   The alternatives lose:

   - **Answers in the order they are asked for.** Every step added shifts
     all after it, and a scenario says nothing to whoever reads it.
   - **The local model.** It takes hours for one run, takes the straight way
     most times, and gives another answer the next time; that is stage 6's.
   - **Each loop run by itself with inputs made by hand.** What the arrows
     between the phases hand on is what the board draws and what would go
     unproved.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A fixture is laid out alike for a stand-in model and a real one
   :id: DEC_FIXTURE_LAID_OUT_FOR_BOTH_RUNS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall be tried on a fixture through its launcher, the fixture's GitHub always a stand-in, and the web one only where the model is.

   A fixture is a small project and its profile. ``fixtures/lay-out.sh``
   makes the project a repository and puts the stand-ins of
   ``fixtures/stand-ins`` among the profile's commands, which take the place
   of the workflow's of the same name; ``scenarios.sh`` and
   ``fixtures/try.sh`` both start from there. A trial has no issue to read, no
   pull request to open and nothing to file on GitHub. The web is another
   matter: a real model asks for what a stand-in cannot know, and an answer
   about file names given to a question about Rust would be worse than none.

   ``rotate`` is a shell script with a small graph, ``wrap`` a Rust library
   without one. Both come from ``WORKFLOW_ISSUE``, whose runs on them are
   recorded, so a run's time and result have something to stand beside.

   The alternatives lose:

   - **A repository on GitHub for trials.** Each run would open pull requests
     and file issues there, to be taken away again.
   - **The stand-ins in each fixture.** Two copies of eleven commands, to be
     kept alike.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: What is built from a copy is built from its files, not from an older copy's
   :id: DEC_COPY_BUILT_ANEW
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_STALE_BUILD_OF_A_COPY
   :statement: Agconflo's one development workflow shall give each file of the project a new time of change before it builds or runs anything from a copy or the clone.

   A gate, a revert proof, an experiment and an edit's build each see the
   project in another state at the same path, and share one cache, without
   which each would build its dependencies again. Cargo takes a file for
   built where the build is newer than the file, so a copy made with its
   times kept was taken for the state built there last. The review would
   have judged code that was not there.

   The alternatives lose:

   - **A cache for each kind of copy.** Two proofs after one another are one
     kind, and are two states.
   - **The files that differ from the last build alone.** What was built last
     is not known: a model's own command may change a file and build it.
   - **No cache.** 35 s more for each build of Agconflo.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: An issue has one run at a time, and a run speaks only on its own pull request
   :id: DEC_ISSUE_HAS_ONE_RUN
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall refuse, before its first step, an issue that has a branch or an open pull request of a run, and tell only a pull request it opened itself why it ended early.

   The branch is named by the issue, so a second run cannot open one. That
   was found when the pull request was to be opened, after the issue had been
   understood and reproduced, which takes the local model a quarter of an
   hour on the smallest project. The launcher then looked the draft up by the
   branch's name to say why the run had ended, and so wrote on the draft of
   the run before it: seen on Felix-Ruh/agconflo#145, where a trial of this
   launcher left a comment about itself, since deleted.

   The step opening the pull request asks again, as a run takes hours and
   another may have begun meanwhile.

   The alternatives lose:

   - **A branch named by the run.** Two pull requests would close one issue,
     and nobody would have asked for the second.
   - **The older draft closed by the new run.** It may hold work somebody
     wants to look at.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: An edit of Agconflo meets the hook's quick checks before it is committed
   :id: DEC_EDIT_HELD_TO_THE_CHEAP_CHECKS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_175
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_RUN_ON_AGCONFLO_WITH_A_STAND_IN
   :statement: Agconflo's one development workflow shall hold each edit of Agconflo to rustfmt, laying it out, and to its lints and the checks of its comments and Markdown files, before the edit is committed.

   The gate refuses what is not laid out by ``rustfmt``, a lint, a comment
   too long. It runs once the tests are written, and what fails there is
   asked about as a test is: is the test or the code wrong? A line broken in
   the wrong place would have ended a run as a change found wrong. Beside
   the edit, the layout is simply made, and a lint reaches the step that
   wrote the line, which has tries left. The layout is made in the edit's
   own commit, so that a change can still be taken out alone.

   Clippy compiles what ``cargo build`` did and says the same errors, so an
   edit takes no longer.

   The alternatives lose:

   - **The layout made once, before the gate**, with what the project writes
     anew. It would touch the lines of earlier commits, and a revert proof of
     those would be a conflict.
   - **The whole hook after each edit.** A minute of tests for each of
     twenty edits, that the next edit may break again.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A case whose test stands already gets no second one
   :id: DEC_STANDING_TEST_TAKEN
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_175
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_REVERT_PROOFS_REPEATED_TESTS
   :statement: Agconflo's one development workflow shall show each step that lists or writes tests the cases the run has tested so far, and take a test that stands already for a case in place of writing another.

   The four kinds of test are branches that hand each other nothing, and the
   case a positive test shows is most often the one whose test fails without
   the change. The step writing a revert proof looked at the project, found
   the test there, and weighed at length how to write it again. It may
   answer that the test stands; then the command running that test is asked
   for, and it is run with the change and without it as any other.

   The cases come from the run's own commits, read by code. The step listing
   the cases of a revert proof is not shown them, since it would leave out
   what has a test, and that is what is to be proven.

   The alternatives lose:

   - **Arrows from each branch to the next.** The board draws four branches,
     each with its own instructions.
   - **A revert proof only of tests that stand.** What the change put right
     may have no test yet.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A defect a test meets that is older than the change goes to the review
   :id: DEC_OLDER_DEFECT_A_TEST_MET
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_175
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_FIRST_LIVE_RUN
   :statement: Agconflo's one development workflow shall run a failed test without the change as well, and take one that shows an older defect the issue does not ask about out of the work and into the review as a hypothesis.

   The board asks of a failed test which fits the intent, the test or the
   code. A test of what was wrong before and is not asked for fits neither:
   the code is wrong by the project's requirements, and the change is not at
   fault. The review has the way for such a defect: tried again on the code
   before the change, searched for in the tracker, filed. The maintainer's
   words of 2026-12-18 on findings: "that's more thought as when other steps
   before it find issues somewhere, that those can file a finding and these
   just get collected and validated etc in that last step."

   So the step is told how the test comes out without the change, and may
   say that it shows an older defect where it fails there too. The defect is
   noted in a commit that changes nothing, the test taken out, and the step
   gathering the hypotheses adds what was noted. No arrow is added to the
   board: the test still goes the way of one to be set right.

   The alternatives lose:

   - **Tests only of what the change alters.** Which case that is shows when
     it is run, and a defect met on the way would be passed over.
   - **The defect put right in the same work.** Three of the four fixes of
     the issue workflow's first review changed what nobody had asked for
     (``EVD_FIRST_FULL_RUN``).
   - **Decided by code**, whatever fails without the change being older. A
     test that is broken itself fails there too, and so does one of what the
     issue asks for and the change does not reach.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A commit is taken out of the work also where others stand right beside it
   :id: DEC_TAKEN_OUT_WITHOUT_ITS_NEIGHBOURS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_175
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall take a commit's change out by git's revert and, where that conflicts, by its reversed patch without the lines around it, and leave all as it was where later work changed the same lines.

   Tests are written one below the other. Git's revert takes the lines around
   a change as part of it, so a test could not be taken out once another
   stood beside it, and neither could one of two changes to neighbouring
   lines, whose revert proof then showed nothing. What such a patch takes out
   has to stand in the file word for word, so a later change of it still
   refuses.

   The alternative loses:

   - **A model removing it.** It is asked where even the patch does not fit;
     asked each time, it would rewrite by hand what is known exactly.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A NONE after other words is one in place of an edit, and asked again in place of a list
   :id: DEC_NONE_AFTER_OTHER_WORDS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_175
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_NONE_AFTER_OTHER_WORDS
   :statement: Agconflo's one development workflow shall take an answer that ends in a line of NONE after other words as NONE where an edit was asked for and it holds no mark of one, and ask again where a list or a paragraph was.

   An edit is told by its marks, so words without them can only be reasons
   for the NONE they end in. A list has no marks: each line may be an item or
   a reason, and only the model can say which.

   The alternatives lose:

   - **NONE taken in place of a list as well.** Where the lines before it are
     items after all, they would be lost without a word.
   - **The lines before it taken as items**, as it was.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A hypothesis that is true and intended is let go, without another experiment
   :id: DEC_TRUE_AND_INTENDED_IS_NO_DEFECT
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_175
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_INTENDED_CALLED_A_WRONG_EXPERIMENT
   :statement: Agconflo's one development workflow shall have the step judging a hypothesis that held say whether what was seen is intended, and let such a hypothesis go as one that did not hold, without making its experiment again.

   The board asks "experiment or code?" of a hypothesis that held, and has a
   wrong experiment set right and run again. What is so and should be so is
   neither: a right experiment shows it again each time. No arrow is added.
   The judgement goes the way of an experiment to be set right, whose steps
   hand it on, and the hypothesis leaves the loop by "no: next".

   The list of regressions is asked for without what the issue wants to be
   otherwise.

   The alternatives lose:

   - **The step setting the experiment right says so.** It would judge a
     second time what the step before it has judged.
   - **Taken as wrong after the third time**, as it was. A right change would
     end as a wrong one for doing what the issue asks.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A part of a plan that needs no correction is answered with one word
   :id: DEC_UNCHANGED_PART_SAID_IN_ONE_WORD
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_175
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_CLAIMS_ON_THE_TEXT_TESTED_BY_RUNNING
   :statement: Agconflo's one development workflow shall let the step correcting a part of a plan answer that nothing in it has to change, and keep that part as it was, whatever reasons stand before the answer.

   A result seldom touches more than one part, and each part is asked for.
   Writing a long part out again word for word is what a model does worst.

   What a claim says of a file's text is settled by printing the text, and
   what a look at the file shows is no longer listed as a claim to test, as
   the plan's writer had the file before it.

   The alternatives lose:

   - **Asking only for the parts a result touches.** Which these are is a
     judgement too, a question more for each part.
   - **Comparing the answer with the part**, to see whether it is one. Where a
     part changes rightly, how much it may change cannot be told by code.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The texts a run leaves are as short as those the project has
   :id: DEC_TEXTS_AS_SHORT_AS_THE_PROJECTS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_175
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_THIRD_LIVE_RUN, EVD_LENGTH_OF_THE_PROJECTS_TEXTS
   :statement: Agconflo's one development workflow shall take at most 600 characters for each paragraph of its commit's message and 900 for each part of an issue it files, and ask for each thing said once.

   A model fills the room it is given. The rooms were 1,200 and 2,500
   characters, numbers nobody had measured; nine of ten of the project's own
   texts fit into the new ones.

   The alternative loses:

   - **A step shortening the text.** A step more that can lose what matters,
     where asking for less gives less.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: What was decided of the issue workflow holds for the one that took its place
   :id: DEC_ISSUE_WORKFLOW_DECISIONS_KEPT
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_176
   :supersedes: DEC_DRIVER_STATUS_LEFT_TO_ONE_RUN, DEC_FIRST_TARGET_OF_THE_ISSUE_WORKFLOW, DEC_ISSUE_WORKFLOW_LOGINS_WIRED, DEC_ISSUE_WORKFLOW_REASON_AS_LAST_WORD, DEC_ISSUE_WORKFLOW_EXPERIMENT_TRIES, DEC_WORKFLOW_APP_TOKEN_FOR_EACH_CALL
   :concerns: WORKFLOW_AGCONFLO, WORKFLOW_ISSUE
   :statement: Agconflo's one development workflow shall hold to every decision of the issue workflow that stands accepted, as that workflow's successor.

   Forty decisions say what "the issue workflow" does: how often a question
   is asked, what a looking step may call, whose name a push has, when an
   issue is filed. They were made of the work and not of its seven stages,
   the new workflow was built to them, and its scripts name them. Six do not
   hold for it, and are followed so:

   - What the driver read out of printed text comes as a step's status, since
     the checks are steps of the run.
   - The review's habit of putting right what the change did not break is met
     by the board: what stood before the change is filed, not fixed.
   - GitHub is reached from a container (``DEC_GITHUB_REACHED_FROM_A_CONTAINER``),
     with a token for each command (``DEC_APP_TOKEN_NARROWED_TO_ITS_COMMAND``).
   - By what right a requirement changes is a step of its own, for each
     requirement, as that decision left to this workflow to settle.
   - Trying a command out is offered to both steps that write an
     experiment's command, the one finding it and the one setting it right,
     and to no other.

   The alternatives lose:

   - **Each decision written again under the new name.** Forty texts would
     change and none of what they decide.
   - **All of them superseded.** What the new workflow keeps to would be
     recorded nowhere.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A workflow another took the place of stays as a need
   :id: DEC_REPLACED_WORKFLOW_KEPT_AS_A_NEED
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_176
   :concerns: WORKFLOW_AGCONFLO, WORKFLOW_ISSUE, WORKFLOW_RECORD_GOALS
   :statement: Agconflo's requirements metamodel shall keep the need of a workflow that another took the place of, linked from that one by replaces, and tell the flaws still open in it as gone.

   The evidence of its runs names it, and is what its successor's runs are
   measured against. Which workflow to run is then a question of the link:
   the one that nothing replaces. A flaw left open would be picked by a
   learning round of a workflow that is no more; called fixed, it would say
   that somebody fixed it.

   The alternatives lose:

   - **The need deleted.** Forty pieces of evidence would name nothing, or
     name a workflow that never ran them.
   - **A status field on the workflow.** It says that one is gone and not
     what to use in its place.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A length is asked for and held to with a quarter's room, and ends no run
   :id: DEC_LENGTH_ASKED_FOR_WITH_ROOM
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_177
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_RUN_ENDED_OVER_A_LENGTH
   :statement: Agconflo's one development workflow shall ask again for an answer longer than a quarter over the characters asked for, except where a length is exact, and take the last try's answer whatever its length.

   A length is asked for so that a step says what matters and the next ones
   are not shown too much. An answer somewhat over it serves both, and one
   far over it still serves better than a run of hours ended. Only a commit's
   subject is exact, since every reader of a history cuts it at 72.

   The alternatives lose:

   - **Characters counted rightly, and nothing else.** It would have saved
     this run, and not the answers asked for again over a few words.
   - **An answer cut to its length.** What stands at its end is lost without
     a word, and an edit or a command cut is another one.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The command a model tried last is the experiment, word for word
   :id: DEC_COMMAND_TAKEN_AS_TRIED
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_179
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_PROVEN_COMMAND_BROKEN_TO_FIT, EVD_COMMAND_TYPED_AGAIN_WENT_WRONG
   :statement: Agconflo's one development workflow shall take as the experiment the command its model tried last, word for word, each command tried beginning on the project as the run found it.

   An experiment has shown what it can before it is run, or it has not been
   tried. What was tried is run once more by itself, so its output comes from
   the project alone. As each try begins there as well, a command leaning on
   what an earlier one left fails while its model can still mend it. A model
   that ran none is asked again.

   The alternatives lose:

   - **The command as the answer, in more room.** 8000 characters were too few
     for the first test of a change to Agconflo's runner, and writing thousands
     of characters again takes minutes and lets one of them slip.
   - **The answer held to the commands tried.** It finds the slip and has it
     written a third time.
   - **What was tried taken without a clean copy.** The experiment runs on one,
     where a file written by an earlier try is missing.

   Accepted on 2026-12-23 with ``PR_179``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: An item is handed over with the names of all that are listed
   :id: DEC_ITEM_HANDED_WITH_THE_NAMES_LISTED
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_177
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_ITEMS_NAMED_AGAIN
   :statement: Agconflo's one development workflow shall hand each item its understanding goes through over with the names of every item listed so far, and show them to the step asking what else the item leads to.

   The names go along the board's arrow from the candidates to the item, and
   only that one question reads them: what an item came to is kept without
   them. A test or a marker of a file listed is no item of its own, as the
   file is looked at with them.

   The alternatives lose:

   - **A round fewer.** It would cut what is found late with what is named
     twice.
   - **Names dropped by code alone**, as it was: right for the list, and the
     time was already spent on giving the reason for each.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: What an item leads to is told by the look at it
   :id: DEC_LEADS_TOLD_BY_THE_LOOK
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_177
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_LED_ON_BY_LOOKING_AGAIN
   :statement: Agconflo's one development workflow shall have the step looking at an item name the files and needs it leads to, and the step listing what else is to be looked at answer from that, without tools of its own.

   The board draws one step, "what matters here?", which two questions make
   up (``DEC_BOARD_BLOCK_OF_SEVERAL_QUESTIONS``). The first has the item open
   before it. The second, given the same tools, opened everything once more,
   and a question on one item became one on the repository.

   The alternatives lose:

   - **Both in one question.** A prose answer and a list to be read by code
     are two forms (``DEC_ONE_QUESTION_PER_MODEL_STEP``).
   - **The names taken from the text by code.** It names what does not bear on
     the issue as well, often to say so.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A change found wrong is set right once
   :id: DEC_BOARD_ONE_CORRECTION
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_178
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_SECOND_LIVE_RUN, EVD_FOURTH_LIVE_RUN
   :bounds: STEP_CORRECTED_ALREADY
   :value: 1
   :statement: Agconflo's one development workflow shall set a change that a test or its review shows to be wrong right 1 time, by its plan with what was found, before it takes the change as wrong.

   A run is hours of work, and what it finds wrong at its end is most often
   one thing: the next run on ``wrap`` differed from the one thrown away by
   one term. Without a way back the review bends as well, and excuses what it
   should not end a good run for.

   It goes back to the plan, since the plan was wrong on ``wrap`` and not the
   edit, and a plan written anew has its claims measured before it is built.
   A test showing the change wrong goes the same way as the review: "When
   these fail it should probably be the same as with the tests", the
   maintainer's words of 2026-12-18.

   The alternatives lose:

   - **Back to the edit alone.** Every later step holds the change to its
     plan, which would still say what was found wrong.
   - **As often as it takes.** Each attempt is tested and reviewed whole, so
     a run could go on for days on a change it cannot make.
   - **The run ends, and the next one reads why.** It did, and it works
     (``EVD_FOURTH_LIVE_RUN``), at the price of understanding and planning
     everything once more.

   Approved by the maintainer on 2026-12-22 with the plan of ``PR_178``: "yes
   that looks right and good".

.. dec:: What a first attempt made stands, and is tested and reviewed with the second
   :id: DEC_MADE_CHANGE_STANDS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_178
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall keep what a first attempt committed, make only what the corrected plan adds to it, and test, review and prove both attempts' changes as one.

   A change made stays in the plan with its commit, and the steps making,
   reading and committing an edit pass it on without asking a model. So it is
   taken out at the end as every other to prove that a check needs it. A text
   is looked at again, since another change may make it untrue once more.

   The alternatives lose:

   - **The work undone and made anew.** What was found right is asked for
     again, and may come out otherwise.
   - **Only the correction reviewed.** What it breaks lies in what was there.

   Approved by the maintainer on 2026-12-22 with the plan of ``PR_178``: "yes
   that looks right and good".

.. dec:: What the run planned is no reason why a flaw is intended
   :id: DEC_OWN_PLAN_IS_NO_INTENT
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_178
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_FOURTH_LIVE_RUN
   :statement: Agconflo's one development workflow shall have the step judging a hypothesis that held go by what the issue asks for and the project says, and not by the change having been planned so.

   ``DEC_TRUE_AND_INTENDED_IS_NO_DEFECT`` gave the step a word for what is so
   and should be so, and it was once given for a loop of quadratic time as
   "the plan mandates exactly the expression". With a way back from the
   review, saying otherwise costs a round and not the run.

   Approved by the maintainer on 2026-12-22 with the plan of ``PR_178``: "yes
   that looks right and good".

.. dec:: A loop of the board is an instance invoking its contents, going through a list or round by its own ending
   :id: DEC_BOARD_LOOP_BY_A_LIST_OR_AN_ENDING
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_178
   :concerns: WORKFLOW_AGCONFLO
   :supersedes: DEC_BOARD_LOOP_IS_AN_INVOKED_WORKFLOW
   :supported_by: EVD_ROUND_AROUND_LOOPS_PROBED
   :statement: Agconflo's one development workflow shall build each loop of its board as one instance, labelled with the loop, invoking a workflow of its contents, which takes one list part by part or goes round by one of its own endings.

   What ``DEC_BOARD_LOOP_IS_AN_INVOKED_WORKFLOW`` said of a loop through a
   list stands. "For each attempt" has no list: whether there is another shows
   at the end of one. The engine refuses a loop around loops in one document
   and takes it around an invoked workflow, whose ending hands back the one
   thing the next attempt needs.

   So the frame reaches from "Write the plan" to the end. An invoked workflow
   gives one output, and what the findings and the proof read, the kept
   hypotheses, the commits, the plan, is made inside.

   The alternatives lose:

   - **The frame up to the review only**, as first shown to the maintainer.
     The later phases would read four things out of it, composed into one
     that the check cannot follow to where each was made.
   - **A list of attempts, each step of it saying whether there is one
     more.** Two steps on the board where it draws one fork.
   - **Loops around loops in the engine.** Its passes are those of one loop
     (``DEC_PASSES_ARE_A_LOOPS_ROUTES``), and nothing on the board needs it.

   Accepted by the maintainer on 2026-12-22 with ``PR_178``, asked
   whether it may go into ``main``: "yes, that can go in".

.. dec:: A plan made after work is committed beside that work
   :id: DEC_SECOND_PLAN_BESIDE_THE_WORK
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_178
   :concerns: WORKFLOW_AGCONFLO, TOOL_GIT
   :statement: Agconflo's one development workflow shall commit a plan made after work in its clone onto the plan before and beside that work, and have refs/agconflo/plan name that commit.

   What the work is, its diff, its commits, the one commit it becomes, is
   what comes after the plan (``DEC_PLAN_COMMIT_MARKED_IN_THE_CLONE``). A plan
   on top of the work would leave nothing after it. Beside it the plan is
   pushed without a line of the work, and each commit of the first attempt
   keeps its id, by which its proof is made.

   The alternatives lose:

   - **The work moved onto the new plan.** Its commits get new ids, and a
     conflict in a document would end the run.
   - **The plan not pushed a second time.** The draft would show the plan
     that was found wrong until the run ends.

   Accepted by the maintainer on 2026-12-22 with ``PR_178``, asked
   whether it may go into ``main``: "yes, that can go in".

.. dec:: Every result of an experiment carried out is evidence and goes on, whatever its claim came out as
   :id: DEC_EVERY_RESULT_IS_EVIDENCE
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_179
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_PLANNED_PAST_ITS_OWN_RESULT
   :statement: Agconflo's one development workflow shall record the result of every experiment on a claim of its plan as evidence, and hand each result to the correcting of the plan, the tests and the review.

   Whether a result speaks for or against a plan depends on how its claim was
   worded, which code cannot tell. So the approach is held to all results
   first, and the other parts to the results and to the approach as they left
   it. A part nothing speaks against stays by one word
   (``DEC_UNCHANGED_PART_SAID_IN_ONE_WORD``).

   An experiment that broke down or settled nothing is no evidence and is not
   recorded as any; that a claim is not settled is still told. A hypothesis
   that is so and no defect is written down as so.

   The alternatives lose:

   - **Only the results against the plan**, as it was, a claim that came out
     false. The one that mattered came out true.
   - **Claims asked for so that true speaks for the plan.** The question asked
     for what the plan rests on already, and one claim worded as a doubt is
     enough.
   - **A question to each result**, whether it speaks against the plan. That is
     ten questions for what the approach's correction reads at once.

   Approved by the maintainer on 2026-12-22 with the plan of ``PR_179``: "yes
   of course. as long as the experiment was made correctly it's evidence, why
   would you then discard some of that?"; and of recording it already on
   2026-12-18: "these should get recorded as evidence already in that step".

.. dec:: What comes out otherwise with the planned change is tried on a copy before it is built
   :id: DEC_PLANNED_CHANGE_TRIED_FIRST
   :dec_status: superseded
   :decided_on: 2026-12-22
   :decided_in: PR_179
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_PLANNED_PAST_ITS_OWN_RESULT
   :statement: Agconflo's one development workflow shall ask of a plan for which inputs something else comes out with its change than today, and try each on a copy with the change made, before it is built.

   The plan's claims were asked for of the project as it stands, so what the
   change itself does was first tried in the review, after the build and its
   tests. The cases are claims like the others: each goes to an experiment,
   whose command makes the change on its copy.

   The alternatives lose:

   - **The change made once on a copy all the cases share.** An edit to share
     would be the build, made before its plan is settled.
   - **One question for both kinds of claim.** What a plan takes for granted
     and what it alters are looked for differently, and a list asked for both
     holds the easier one.
   - **What the change could break asked for**, as it was at first. The answer
     judged first and found nothing (``EVD_FOUND_AND_ARGUED_AWAY``).

   Approved by the maintainer on 2026-12-22 with the plan of ``PR_179``: "yes,
   implement your 2 improvements", set right at once to three.

.. dec:: What a run thought of itself is told as an idea, not as decided
   :id: DEC_OWN_IDEA_IS_NOT_DECIDED
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_179
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_PLANNED_PAST_ITS_OWN_RESULT
   :statement: Agconflo's one development workflow shall tell the steps deciding that a way to make the change named by an earlier step is that step's idea, and have them decide wherever the code a change touches and the project's texts differ.

   ``DEC_OWN_PLAN_IS_NO_INTENT`` says it of the judge of a hypothesis. The
   step listing the decisions met the same: a sentence of the run's own read
   as the issue's. The step before it, which says why something has to change,
   is asked to leave out how.

   The alternative loses:

   - **Leaving out what earlier steps found.** Their facts, with the lines they
     stand in, are what the decisions are found from.

   Approved by the maintainer on 2026-12-22 with the plan of ``PR_179``: "yes,
   implement your 2 improvements", set right at once to three.

.. dec:: A failed test is judged by the issue and the project's texts before the plan
   :id: DEC_PLAN_JUDGES_NO_TEST_ALONE
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_179
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_PLANNED_PAST_ITS_OWN_RESULT
   :statement: Agconflo's one development workflow shall judge a failed test by what the issue asks for and the project's texts say, and by what the change was planned to do only where both are silent.

   Judged by the plan, a test that is right against a plan that is wrong would
   be set to agree with the code. The plan still settles what nothing else
   does, such as the name of something new.

   The alternative loses:

   - **The plan left out altogether**, as for a hypothesis. A test of what the
     issue leaves open has nothing else to go by.

   Accepted on 2026-12-23 with ``PR_179``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A doubt a reader is left with is tested by the review
   :id: DEC_LEFT_DOUBT_IS_A_HYPOTHESIS
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_179
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_PLANNED_PAST_ITS_OWN_RESULT
   :statement: Agconflo's one development workflow shall hand what a reader of an edit still doubted when the edit went in to the review as one of its hypotheses.

   After its refusals are used up a doubted edit is taken
   (``DEC_BOARD_GUT_CHECK_REFUSALS``). The doubt was kept with the commit, and
   the review was not told of it.

   The alternative loses:

   - **Told to the steps listing hypotheses alone.** Each could leave it out,
     and no experiment would settle it.

   Accepted on 2026-12-23 with ``PR_179``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: What may be argued away is found by one question and judged by another
   :id: DEC_FOUND_BY_ONE_JUDGED_BY_ANOTHER
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_179
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_FOUND_AND_ARGUED_AWAY, EVD_DECIDED_OUTCOME_MARKED_UNASKED
   :statement: Agconflo's one development workflow shall have the differences between text and code, and those between what comes out today and with a planned change, listed by a question that judges none, and judge each by a question of its own.

   Finding and judging were one question, and the judging ate the finding. The
   question that finds is told not to judge. The one that judges is shown one
   finding and asks only what the issue's own words say of it, a yes with the
   words quoted. What follows is code: a difference between text and code that
   the issue does not settle is a decision, with its alternatives, their
   experiments and their evidence, where the change alters its code anyway
   (``DEC_DIFFERENCE_LEFT_AS_IT_IS_IS_FILED``); an outcome that changes and that
   neither the issue nor a decision the run has made asks for is tried, goes back
   to the plan marked so, and is a hypothesis of the review if it is still so.
   Held to the issue alone, what the run had decided from its experiments was
   marked unasked and to be undone (``EVD_DECIDED_OUTCOME_MARKED_UNASKED``). Leaving something for an issue of
   its own is an alternative like any other.

   The alternatives lose:

   - **A stronger wording of the one question.** It had said "whether the issue
     speaks of it or not", and was read, quoted and argued away.
   - **Every finding taken without a judgement**, what the issue asks for among
     them. Trying the alternatives of what is decided takes minutes for nothing.
   - **The differences looked for with each item the issue touches.** On Agconflo
     these are 80, a question more for each.

   Approved by the maintainer on 2026-12-22 with the plan of ``PR_179``, whose
   second and third improvement it carries out: "yes, implement your 2
   improvements", set right at once to three.

.. dec:: A marker is looked at with the file it stands in
   :id: DEC_MARKER_LOOKED_AT_WITH_ITS_FILE
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_179
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_MARKERS_LOOKED_AT_AS_ITEMS, EVD_ITEMS_NAMED_OTHERWISE, EVD_DOCUMENT_OF_THE_GRAPH_AS_AN_ITEM
   :statement: Agconflo's one development workflow shall list the file a marker or a test stands in, in place of the marker or the test, among what an issue touches, where the project's profile can tell that file.

   The profile knows how the project marks its code; the workflow does not. A
   file on the list already is not looked at again, and one that is not comes
   onto it, so nothing a step was led to is lost. In the same way a file named
   without its folder, or in a wrong one, is the one file of the project of that
   name, and a superseded decision the one that took its place. A document of
   the graph is no item, as no step may read one: its needs are, each by its id.

   The alternatives lose:

   - **Leaving such names out.** One in a file not listed yet would be lost with
     its file.
   - **Asking for it in the question**, which it does. Code settles it.

   Accepted on 2026-12-23 with ``PR_179``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A run builds in a cache of its own, made from the shared one
   :id: DEC_RUN_BUILDS_IN_A_CACHE_OF_ITS_OWN
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_179
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_RUNS_SHARED_A_BUILD
   :statement: Agconflo's one development workflow shall give each run a folder of its own for what its tools keep, made at its start from the profile's cache and removed at its end, and let no run write the profile's cache.

   Where the file system copies without writing, the folder is the profile's
   whole; elsewhere what was built, which is large, is left out and built again.
   A run stopped by a failure keeps its folder, as it may be resumed.

   The alternatives lose:

   - **One run on a project at a time.** Several issues worked on at once is
     what the workflow is for.
   - **A lock held from the new times to the end of a build.** A build tool
     locks its own folder already; what is taken as built is decided before.
   - **The project at another path in each run.** The path stands in every
     command, prompt and record.

   Accepted on 2026-12-23 with ``PR_179``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: Two searches are made before their pages are read
   :id: DEC_TWO_SEARCHES_BEFORE_THEIR_PAGES_ARE_READ
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_179
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_THIRTY_PAGES_FOR_ONE_LINE
   :statement: Agconflo's one development workflow shall name at most 2 searches of the web before what their pages say is read, and try what a tool or library of the project does instead of reading about it.

   Each page is a model step of its own. The step that reads what the pages say
   may ask for one more search, up to five rounds
   (``DEC_BOARD_QUERY_ROUNDS``), so what two searches miss is still found, and
   what they settle ends the search.

   The alternatives lose:

   - **As many searches as the step names**, as it was: it names whatever might
     help, before it knows what the first gives.
   - **Fewer pages of each search.** The first is often about the thing and not
     from it (``DEC_PAGES_READ_PER_SEARCH``).

   Accepted on 2026-12-23 with ``PR_179``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A difference whose code the change leaves as it is goes to the review and is filed
   :id: DEC_DIFFERENCE_LEFT_AS_IT_IS_IS_FILED
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_179
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_WHERE_A_DIFFERENCE_STANDS
   :statement: Agconflo's one development workflow shall decide a difference between text and code with the change where the change has to alter that code, and else hand it to the review as a hypothesis.

   The maintainer on 2026-12-18 of what earlier steps come across: "those can
   file a finding and these just get collected and validated etc in that last
   step". The review tries it on the code before the change too, finds it older
   and not asked for, and has it filed.

   The question goes by where the code stands and not by whether the difference
   matters, which a model answers with what would be a small change
   (``EVD_FOUND_AND_ARGUED_AWAY``).

   The alternatives lose:

   - **Each a decision of this change.** Its alternatives are tried and its
     outcome is work nobody asked for.
   - **Those the change leaves alone dropped.** They were found, and are lost.

   Accepted on 2026-12-23 with ``PR_179``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: The ways to decide a question are named without a rating and each is carried out to be tried
   :id: DEC_WAYS_CARRIED_OUT_AND_NOT_RATED
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_179
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_WAYS_TRIED_AS_THE_CODE_STANDS, EVD_WHOLE_CHANGE_IN_ONE_EXPERIMENT
   :statement: Agconflo's one development workflow shall name the alternatives of a decision without rating them, and try each by an experiment that carries it out on a copy of the project.

   The step that decides goes by the evidence, and "where the evidence is even"
   takes the simpler. Experiments that all show what the project does today are
   even whatever is asked, so the smallest change won by them, not by what it
   brings.

   An alternative that alters a text alone is tried by whether the text is true
   as it would read then. Of any other the one thing is carried out that would
   sink it if it were false, in some twenty lines at one place, as an experiment
   is one command.

   The alternatives lose:

   - **A remark told from an alternative by code.** Each came in other words,
     and an alternative may begin with any.
   - **One experiment for a decision, all its alternatives in it.** The
     maintainer on 2026-12-18: "for each alternative per decision there should
     probably be a branch".

   Accepted on 2026-12-23 with ``PR_179``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: The clean way is built and not the small one, and nothing beyond what is asked
   :id: DEC_CLEAN_WAY_NOT_THE_SMALL_ONE
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_179
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_EVEN_EVIDENCE_TOOK_THE_FAULTY_WAY
   :statement: Agconflo's one development workflow shall take the alternative that leaves nothing of what is asked or promised wrong, worked around or for later, however much work it is, and of several such the one that builds nothing unasked.

   The maintainer on 2026-12-22, of the rule before, "where the evidence is
   even, choose the simpler": it "has the risk of the small model overvaluing
   the meaning of 'even'", with "quick and dirty, when clean is really what
   we're after" and "cutting corners because it thinks its 'even enough'". No
   requirement and no decision had asked for that rule.

   Each alternative is held to the issue and to the project's texts,
   requirements and decisions, also for the cases nobody tried, and each that
   loses is given the one concrete thing that is wrong with it. The step is
   handed what the first phase read of them; it had been handed the evidence
   alone, by which no promise of the project can be kept.

   The alternatives lose:

   - **The simpler one where the evidence is even.** Whether it is even is a
     judgement, and alike experiments say that they did not tell the ways
     apart, not that the ways are alike.
   - **Only what a way leaves wrong**, without what it builds unasked. The most
     thorough way then has nothing against it.
   - **A step of its own that lists what each alternative leaves wrong**, before
     the one that decides. Not needed while the one question names it each time.

   Accepted on 2026-12-23 with ``PR_179``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A step is handed everything its question tells it to go by
   :id: DEC_STEP_HANDED_WHAT_ITS_QUESTION_NAMES
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_179
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_QUESTIONS_NAME_WHAT_IS_NOT_HANDED
   :statement: Agconflo's one development workflow shall hand each step that asks a model every fact its question tells it to go by, where an earlier step of the run has found that fact.

   The maintainer on 2026-12-22 of the first run on Agconflo itself: to be
   analysed is "which inputs you'd expect and which ones it actually got in
   reality".

   What is alike for all items of a list stands before what differs, so the
   model reads it once for all of them.

   The alternatives lose:

   - **The step's tools find it.** It takes minutes for each item, two steps may
     find different things, and a judge without tools has none.
   - **Everything handed to every step.** What a question does not name draws an
     answer to something else: the step told what comes out otherwise is left
     without the issue on purpose (``DEC_FOUND_BY_ONE_JUDGED_BY_ANOTHER``).

   Accepted on 2026-12-23 with ``PR_179``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A fact a step was to be shown and that is not there fails the step
   :id: DEC_FACT_NOT_THERE_FAILS_THE_STEP
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_179
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_FACT_MISSING_AND_GUESSED
   :statement: Agconflo's one development workflow shall fail a step that asks a model where a fact it is to be shown does not exist, naming that fact.

   A fact that is there and empty is shown as "(none)", which tells the model as
   much. One that is not there is a field nobody wrote or one read by another
   name: no model can put that right, and none says so.

   The alternatives lose:

   - **Left out of what is asked, as it was.** The question then speaks of
     something the model does not see, and it answers all the same.
   - **Shown as "(none)" too.** It would tell the model that there is nothing of
     the kind, which is false.

   Accepted on 2026-12-23 with ``PR_179``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: The launcher asks a run to pause and tells one that did by a status of its own
   :id: DEC_LAUNCHER_PAUSES_A_RUN
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_180
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall have its launcher ask a run to pause where it is given the run's folder with --pause, and exit with status 11 where the run it drives has paused.

   A run takes hours on the computer its maintainer works on, who asked on
   2026-12-22 that it be "easily pausable". The folder is all a person has at
   hand of a run; its engine and its record are in it.

   11 is no ending of the board (``DEC_ENDING_AS_THE_LAUNCHERS_STATUS``): like
   10, a step awaiting an answer, it says that the run goes on once it is asked
   to. The run's cache is kept for that, as for a run that is stopped.

   Where a step fails while a pause is asked for, the launcher stops there as
   well and resumes nothing. The resume that follows a failure
   (``DEC_RUN_RESUMED_AFTER_A_FAILURE``) takes an old request back, as every
   start does, and the run went on to its end though it had said that it stops.

   Accepted by the maintainer on 2026-12-22 with ``PR_180``, asked for an ok
   for ``main``: "you got my ok".

.. dec:: The launcher has a failed step begun anew
   :id: DEC_LAUNCHER_BEGINS_A_FAILED_STEP_ANEW
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_182
   :concerns: WORKFLOW_AGCONFLO
   :follows: DEC_RUN_RESUMED_AFTER_A_FAILURE
   :supported_by: EVD_RUN_ENDED_OVER_A_LENGTH, EVD_LAUNCHER_ASKED_TWO_STEPS_ANEW
   :statement: Agconflo's one development workflow shall have its launcher resume a run a step's failure stopped with that step begun anew.

   A step that found no usable answer in five tries is asked five times more,
   and then ends the run where it fails the same way. The launcher need not know
   what failed: a step that met a server that was starting keeps its answers
   under the same flag (``DEC_ANEW_TOLD_BY_THE_REPLAY``).

   Failures are the same where what they say is. Asked anew a step may fail for
   another reason, and is then tried again, as a run getting on past two
   failures is.

   A step begun anew finds the project as its first attempt left it
   (``DEC_ANEW_IS_THE_WHOLE_STEP``). A step that writes a test says why none was
   written where no answer was usable, rather than failing. A model asked for an
   edit may have changed the requirements graph with its tools before it
   answered; it is asked to read the project as it stands, and to answer that
   nothing is left to do where that is so.

   The alternatives lose:

   - **Anew only where the failure's text says that no answer was usable.** The
     launcher would have to know the words of the workflow's scripts.
   - **Resumed as recorded first, and anew after the same failure twice.** The
     first of the two asks nothing and changes nothing.

   Accepted by the maintainer on 2026-12-22 with ``PR_182``, asked for an ok
   for ``main``: "you got my ok".

.. dec:: A question asked twice is decided once, in both its wordings
   :id: DEC_QUESTION_ASKED_TWICE_DECIDED_ONCE
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_189
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_ONE_QUESTION_DECIDED_TWICE, EVD_REPEATED_QUESTIONS_TOLD
   :statement: Agconflo's one development workflow shall hold each question a change leaves to decide against those listed before it, and have the ways of one asked again sought and decided together with the first.

   Asked for by the maintainer on 2026-12-23, "do 1-3 how you recommend", of
   the box "Is it on the list already?".

   A step told to leave out what is listed finds and judges at once, which does
   not work (``DEC_FOUND_BY_ONE_JUDGED_BY_ANOTHER``), so another judges each
   question by itself. It is shown those before it alone: shown all, two alike
   would each be left out for the other.

   What makes a question the same is that whoever answers the one has answered
   the other. The second wording is kept beside the first, as it may name a way
   that one does not, and the ways are sought after that by a step of its own.

   The alternatives lose:

   - **The ways sought first, as they were, and the repeats taken out after.**
     A way only the repeat names would go with it, or a further step would have
     to tell the ways of both apart.
   - **Told by code, by the words two questions share.** Three questions of one
     run share their first sentence and ask of three things, and the one asked
     again shared none.
   - **Each pair asked by itself.** Fifteen questions for six, for what the one
     answers.

   Accepted on 2026-12-23 with ``PR_189``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: The review asks what a change did the quick way
   :id: DEC_REVIEW_ASKS_WHAT_WAS_DONE_QUICKLY
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_189
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_QUICK_WAYS_NAMED
   :statement: Agconflo's one development workflow shall have its review state what its change did the quick way and left to be put right later, each a hypothesis its experiment settles.

   Asked for by the maintainer on 2026-12-23, "do 1-3 how you recommend", of a
   box "What was done quickly instead of cleanly?". The plan takes the clean way
   (``DEC_CLEAN_WAY_NOT_THE_SMALL_ONE``), and nothing held what was built from it
   to that.

   Asked for is where the change gets past what was to be done, so that it still
   comes out wrong or will once the code is changed again, by the four ways that
   is done, and not what could be shorter or nicer. A hypothesis that holds and is the change's own sends the run back to
   its plan, and ends it the second time (``DEC_OWN_PLAN_IS_NO_INTENT`` tells
   what is meant from what is wrong), so a matter of taste has no place here.

   The alternatives lose:

   - **More words for the kind** "new defects". One question for two things
     brings what is nearest of either.
   - **What has to be put right later**, as it was asked first. It found every
     quick way too, and in three of four answers matters of taste in a change
     that was right.
   - **The reader of each edit.** It sees one edit, and what is written twice or
     left out shows in the whole.

   Accepted on 2026-12-23 with ``PR_189``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A step is handed the graph's rows without padding
   :id: DEC_GRAPH_ROWS_WITHOUT_PADDING
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_190
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_GRAPH_ANSWERS_PADDED
   :statement: Agconflo's one development workflow shall hand a step the rows of its query of Agconflo's graph without padding, a value of several lines as it stands under the name of its field.

   Rows of one line each stand under one line of the fields' names, which costs
   the least. Where a value has several lines, as a need's content does, each
   field stands by its name, as a row is no line then. The fields a whole need
   does not have are left out of it.

   The alternatives lose:

   - **The table with runs of spaces taken out.** It cannot tell a column's
     padding from the indentation of a command an evidence holds, and a content
     of several lines runs into the next field in it.
   - **The JSON as it is printed.** A content is one line full of escapes there,
     which a model has to undo before it can use a command again.
   - **A longer answer let through.** The spaces take the model's context as
     well as the tool's limit.

   Accepted on 2026-12-23 with ``PR_190``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: What a change touches is followed for two rounds at most
   :id: DEC_ITEMS_FOLLOWED_FOR_TWO_ROUNDS
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_192
   :concerns: WORKFLOW_AGCONFLO
   :supersedes: DEC_BOARD_ITEM_ROUNDS
   :supported_by: EVD_TWO_ROUNDS_OF_ITEMS_SUFFICED
   :bounds: PART_UNDERSTAND_EACH_ITEM
   :value: 2
   :statement: Agconflo's one development workflow shall go through the items its understanding turns up in at most 2 rounds.

   Asked whether the limit goes from 5 to 2 for good, with the agent's word to
   wait until the first run's plan shows whether anything was missing, the
   maintainer said on 2026-12-23: "do 1-3 how you recommend". Nothing was.

   The first round looks at what the issue touches and the second at what that
   leads to. From there on it is kin of kin, and each step of the plan has the
   same tools to look up what it misses.

   The alternatives lose:

   - **Five, as before.** A third round alone is 3 hours for two needs the plan
     had found.
   - **Three.** It is the third that brings nothing.
   - **A short question before each item, whether the change touches it.** Tried
     on 41 items of the same run it left out three needs that were wanted and
     let 6 of 10 through that were not.

   Accepted on 2026-12-23 with ``PR_192``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: What the plan does not depend on is not tried
   :id: DEC_TRIED_WHERE_THE_PLAN_DEPENDS_ON_IT
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_193
   :concerns: WORKFLOW_AGCONFLO
   :supersedes: DEC_PLANNED_CHANGE_TRIED_FIRST
   :supported_by: EVD_PLANNED_PAST_ITS_OWN_RESULT, EVD_CLAIM_TRIED_FOR_NOTHING, EVD_PLANS_DEPENDENCE_TOLD
   :statement: Agconflo's one development workflow shall ask of a plan what it takes for granted and what comes out otherwise with its change, and try before it is built each of these that the plan depends on and each outcome nobody asks for.

   Asked for by the maintainer on 2026-12-23, told what the box sees, asks and
   answers, what it saves and what it risks: "yes, pls do".

   What ``DEC_PLANNED_CHANGE_TRIED_FIRST`` says of asking for the outcomes stands:
   by a question of their own, and each tried by a command that makes the change on
   its copy. It had every one of them tried. Most are what the issue asks for and
   the plan has a test for, which shows the same once the change is there.

   Each claim is judged by itself, shown the whole plan
   (``DEC_FOUND_BY_ONE_JUDGED_BY_ANOTHER``), by whether something in it would read
   otherwise in one of the two cases. "Were it false" is not enough: of a claim
   worded as a doubt the bad news is that it is true.

   What nobody asks for is tried without that question. It is what the change
   could break, and a model that finds it could be lived with has been wrong
   before (``EVD_FOUND_AND_ARGUED_AWAY``).

   What is not tried stands in the plan with the reason, where the next attempt and
   a person find it, and is no evidence. A wrong no is caught by the tests or the
   review, and sends the run back to its plan once (``DEC_BOARD_ONE_CORRECTION``).

   The alternatives lose:

   - **Every claim tried, as before.** Hours on Agconflo for what the plan does not
     need.
   - **Only a stricter question where the claims are listed.** It was strict, and
     finding took the judging along.
   - **The outcomes the issue asks for left out by code.** One the plan has no test
     for would go untried and unseen; the question tells these apart.
   - **A number of claims at most.** Which of them matter is not told by their
     order.

   Accepted on 2026-12-23 with ``PR_193``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A plan is corrected by the passages that change
   :id: DEC_PLAN_CORRECTED_BY_ITS_PASSAGES
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_195
   :concerns: WORKFLOW_AGCONFLO
   :refines: DEC_UNCHANGED_PART_SAID_IN_ONE_WORD
   :supported_by: EVD_APPROACH_REPLACED_BY_A_REMARK, EVD_PASSAGE_OF_ANOTHER_PART, EVD_COMMAND_TYPED_AGAIN_WENT_WRONG
   :statement: Agconflo's one development workflow shall take a correction of a plan's approach or of another of its parts as the passages that change, put in by code, each found once in the text as it stands.

   What a part says already is not written again, as a command that was tried is
   not (``EVD_COMMAND_TYPED_AGAIN_WENT_WRONG``): it could be lost on the way, and
   nothing would say so. A remark in the place of a correction is told by its
   form and asked for again, and no length has to be kept, so none is counted.

   The layout is that of an edit to a file, which the same model writes for every
   change of code. A passage that is not there, or there twice, is refused with
   its words; one that stands in another part of the plan is told as that, and
   another answer asked for (``EVD_PASSAGE_OF_ANOTHER_PART``). A part of items is
   held to being one after the passages are in it.

   The alternatives lose:

   - **The whole text again, and a check of how much of it is the same.** Where a
     part changes rightly, how much it may change cannot be told by code
     (``DEC_UNCHANGED_PART_SAID_IN_ONE_WORD``).
   - **The question worded more sharply.** It said "leave everything else word for
     word as it is", which is what the remark said back.
   - **Changes listed and an own step writing the text with them.** Written again
     all the same.

   Accepted on 2026-12-23 with ``PR_195``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: What the project has decided is asked for
   :id: DEC_PROJECTS_DECISIONS_ASK_TOO
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_196
   :concerns: WORKFLOW_AGCONFLO
   :refines: DEC_FOUND_BY_ONE_JUDGED_BY_ANOTHER
   :supported_by: EVD_PROJECTS_DECISION_LEFT_TO_CHANCE, EVD_OUTCOMES_JUDGED_WITH_A_LOOK, EVD_DECIDED_OUTCOME_MARKED_UNASKED
   :statement: Agconflo's one development workflow shall take an outcome that a decision the project holds already asks for as asked for, and look such decisions up where the issue and those made for the change do not speak of it.

   A project decides a kind of outcome once, and an issue does not say it again.
   What is marked as asked for by nobody is tried, goes back to the plan to be
   undone and is a hypothesis of the review, so a decision missed there is turned
   round by the very steps that guard what nobody asked for.

   The judge looks for itself, with the tools of the steps beside it, and only
   where the words it is shown do not settle it. Correcting the plan is asked in
   the same words, as a judge can miss a decision.

   The alternatives lose:

   - **The project's decisions handed to the judge.** Agconflo holds hundreds, and
     which of them speak of an outcome is what is to be found.
   - **A step of its own that looks for them**, for each outcome. Eight of the nine
     of the first run are settled by the words shown, in seconds.
   - **Left to the review.** By then the change is built the other way.

   Accepted on 2026-12-23 with ``PR_196``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A change is made by every edit it takes, all applied or none
   :id: DEC_CHANGE_MADE_BY_THE_EDITS_IT_TAKES
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_197
   :concerns: WORKFLOW_AGCONFLO
   :refines: DEC_EDIT_BLOCK_READ_BY_THE_RUST_TOOL
   :supported_by: EVD_ONE_CHANGE_BREAKS_MANY_PLACES
   :statement: Agconflo's one development workflow shall take a change of its work list as every edit it takes for the project to build again, in as many places and files as that is, and apply all of them or none.

   A change is one thing to do and seldom one place: whatever declares something
   changes with whatever uses it. Held to one place, a change of a type cannot be
   made at all, as nothing builds between its first edit and its last.

   The edits come in one answer, each in the layout an edit had. ``workflow-edit``
   applies each on what those before it left and writes the files once all of them
   can be, so a refused one leaves nothing half made and says which it was. The
   tries stay three, each going on from what the one before it left.

   Writing a test stays one edit to one file: what a test needs beside it is a
   change.

   The alternatives lose:

   - **More tries of one edit each.** Twenty of them, each with a build that is
     known to fail.
   - **The build held only once every change is made.** The step that wrote a line
     would not see its error, and no change could be taken out alone.
   - **The plan cut into changes that build one by one.** Not every change can be,
     and a plan would be written for the build and not for its reader.
   - **A shell for the step that edits.** What it did would have to be read out of
     the project afterwards, and it could change what no edit may.

   Accepted by the maintainer on 2026-12-23 with ``PR_197``, asked whether the
   board's box may say so, the run going on use it and it be merged: "yes, you
   can".

.. dec:: A change's next try is shown all the build said
   :id: DEC_BUILD_SHOWN_WHOLE_TO_THE_NEXT_TRY
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_197
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_ONE_CHANGE_BREAKS_MANY_PLACES
   :statement: Agconflo's one development workflow shall show the next try of a change up to 30000 characters of what the build said, its start and its end where that is longer.

   Each error names a place that has to change as well. What the first change on
   Agconflo left, 20245 characters, fits in, with room for half as much again.
   Three tries of it are some 25000 tokens, of the million the model has.

   Lost: 4000, as it was, which names 4 places of 22; and no end to it, where a
   broken macro repeats itself.

   Accepted by the maintainer on 2026-12-23 with ``PR_197``, asked whether the
   board's box may say so, the run going on use it and it be merged: "yes, you
   can".

.. dec:: A mark is read whatever the number of its signs, and none is passed over
   :id: DEC_MARK_READ_BY_ITS_WORD
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_197
   :concerns: WORKFLOW_AGCONFLO
   :refines: DEC_PLAN_CORRECTED_BY_ITS_PASSAGES
   :supported_by: EVD_PASSAGE_LOST_BY_ITS_MARK
   :statement: Agconflo's one development workflow shall read a line of three or more angle signs and FIND or END as that mark of an edit or a passage, and ask again for an answer with a mark that belongs to none.

   A model counts signs no better than characters, and the word beside them says
   which mark it is. What is still no whole edit is told and asked for again, as
   half an answer applied looks like all of it.

   The alternatives lose:

   - **Refusing every mark that is not exact.** One more answer for two signs.
   - **Marks of one sign or none.** A line of code can read so.

   Accepted by the maintainer on 2026-12-23 with ``PR_197``, asked whether the
   board's box may say so, the run going on use it and it be merged: "yes, you
   can".

.. dec:: A decision a run records is as short as the project's own
   :id: DEC_RUNS_DECISIONS_AS_SHORT_AS_THE_PROJECTS
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_198
   :concerns: WORKFLOW_AGCONFLO
   :refines: DEC_TEXTS_AS_SHORT_AS_THE_PROJECTS
   :supported_by: EVD_RUNS_DECISIONS_LONG
   :statement: Agconflo's profile for its one development workflow shall ask for a recorded decision's body in at most 1800 characters, each thing once and nothing of what is still to be done.

   Nine of ten of the project's own decisions fit, and what is left to do stands
   in the plan.

   The alternatives lose:

   - **The length held by code.** The body is set by a tool any need is set with,
     which knows no project's lengths, and the gut check reads the text that asks.
   - **The texts shortened at the merge.** By a person, for every run.

   Accepted on 2026-12-23 with ``PR_198``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A need a run writes names code by its marker
   :id: DEC_CODE_NAMED_BY_ITS_MARKER
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_198
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_RUNS_DECISIONS_LONG
   :statement: Agconflo's profile for its one development workflow shall refuse a need that names a line of a file by its number, outside evidence and plans, and name the marker that stands there.

   Proposed by the maintainer on 2026-12-23, told of the lines' numbers in a run's
   decisions: "they can link to codelinks though; maybe that should be added as
   capability?" Each marker is a need the graph links to its file and line, made
   anew from the source (``DEC_IMPL_FROM_MARKERS``), so its id stays right where a
   number is wrong with the next change above it. 82 of the project's decisions
   name one, and none a line.

   The check runs with the others after each change of a need, so the step that
   wrote it is told while it can still set it right, the marker's id with it.
   Evidence and a plan speak of the project at one commit and may name a line.

   The alternatives lose:

   - **Asked for in words alone.** They are asked for as well, and are read or not.
   - **The number put right by code.** What a sentence says of the code need not
     hold of all its marker stands for.
   - **A rule of the project's gates.** None of its decisions names a line, and the
     gate could not name the marker.

   Accepted on 2026-12-23 with ``PR_198``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: What a change decided is shown to its coding until a marker names it
   :id: DEC_DECIDED_IS_SHOWN_UNTIL_MARKED
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_199
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_CODE_WITHOUT_A_MARKER_PASSES
   :statement: Agconflo's one development workflow shall show each change of code the decisions and requirements written for it that no marker of the code names, and hand those still left to the review.

   Asked for by the maintainer on 2026-12-23: "it also when coding needs to be able
   to create codelinks and also have the checks that it can't put long
   descriptions in code, just like you". The checks were there: an edit is held to
   the comment rules an agent in a chat is held to, and a marker to the graph.
   What was missing is what to mark.

   Which code follows a decision is a judgement, and whether any marker names it is
   not. So code lists what is left, the step that writes the code marks it, and the
   review asks of each that is left whether the change keeps to it.

   The alternatives lose:

   - **Code without a marker refused.** Most functions rightly have none.
   - **A decision without a marker refused at the gate.** Some are about no code.
   - **An item of the work list for the markers alone.** By then the step that knew
     which line follows what is over.

   Accepted on 2026-12-23 with ``PR_199``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: After each change of a plan the project passes its own checks
   :id: DEC_PLANNED_CHANGE_PASSES_THE_CHECKS
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_200
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_PLAN_CUT_BY_FILES_REFUSED
   :statement: Agconflo's one development workflow shall cut a plan into changes after each of which the project builds and passes its own checks of the code, each in as many files as that takes.

   A change is tried against the project's checks before the next one is made, and
   those know more than whether it builds: a field nothing reads yet is refused.
   The question asked for one change to one file that leaves the project building,
   from when an edit was one place in one file. Since
   ``DEC_CHANGE_MADE_BY_THE_EDITS_IT_TAKES`` it is every edit the change takes, so
   a change can hold what it adds and what first uses it.

   The alternatives lose:

   - **A change a file, as before.** The step that edits has to find out that the
     next change's code is needed, and spends one of its three tries on it.
   - **The checks held only after the last change.** The step that wrote a line
     would not see its fault, and no change could be taken out alone.
   - **Unused code let through until the last change.** The project's own check
     would have to be altered for the workflow.

   Accepted on 2026-12-23 with ``PR_200``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: The gut check of a change is shown what the changes before it made
   :id: DEC_GUT_CHECK_SHOWN_EARLIER_CHANGES
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_201
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_GUT_CHECK_MISSED_WHAT_STOOD
   :statement: Agconflo's one development workflow shall show the gut check of a change of the code what the changes of the code before it made.

   The gut check looks for what was left half done, and it can only tell from what
   it is shown. A change may do a part of the next one, where the project does not
   build without it, and the next one's check then finds that part missing. The
   board gives this box "the whole history", and what was made before belongs to it.

   The alternatives lose:

   - **The gut check looks into the project itself.** The board has it without
     tools, as a look at the edit and no second review.
   - **It is told that something may stand already.** Then it lets by what is
     really half done.
   - **The step that edits says it again on the next try.** That is a try of three,
     and in the run it cost nine minutes.

   Accepted on 2026-12-23 with ``PR_201``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: What follows from a plan's approach is corrected from what is shown
   :id: DEC_PLAN_PARTS_CORRECTED_FROM_WHAT_IS_SHOWN
   :dec_status: accepted
   :decided_on: 2026-12-28
   :decided_in: PR_202
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_PLAN_CORRECTED_BY_LOOKING, EVD_PLAN_PARTS_CORRECTED_WITHOUT_LOOKING
   :statement: Agconflo's one development workflow shall correct the changes, the requirements, the tests and the pitfalls of a plan from its approach and the results of its experiments alone, with no tool to look at the project.

   The steps that wrote these parts looked at the project for them, and the
   experiments tried what they rest on. What is asked afterwards is whether the
   results and the approach speak against them, and both are shown. What a look at
   the project would tell the step beyond that, it is told: that each experiment ran
   in a copy that is gone, that tests and documents are no changes of the plan's, and
   that the approach, held to the same results already, is settled where it keeps to
   something.

   The approach keeps its tools: what the project has decided before counts for it,
   and is looked up (``EVD_PROJECTS_DECISION_LEFT_TO_CHANCE``).

   The alternatives lose:

   - **The tools kept and the question worded more narrowly.** It asks already to
     change "what either speaks against and what follows from that, and nothing
     else"; a step with tools uses them all the same.
   - **All four parts in one question.** One answer would have to change several
     texts, and a passage of the wrong one is a refusal
     (``EVD_PASSAGE_OF_ANOTHER_PART``).

   Accepted on 2026-12-28 with ``PR_202``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A passage that is not there as it was copied is answered with what is
   :id: DEC_REFUSED_PASSAGE_TOLD_WHAT_STANDS
   :dec_status: accepted
   :decided_on: 2026-12-28
   :decided_in: PR_202
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_PASSAGE_MISCOPIED_FIVE_TIMES
   :statement: Agconflo's one development workflow shall tell a step whose passage does not stand in the text as it was copied what stands there from where the copy begins right.

   The words beside a text pull at the copy: what was wrong stood so in the plan's
   approach, shown above it. A model that is told only that its copy is wrong has
   nothing to tell it where.

   The alternatives lose:

   - **The nearest words taken for the ones that were meant.** What is replaced then
     would be a guess of the code, and a wrong one goes unseen.
   - **The passage named by its number.** The model would have to count.

   Accepted on 2026-12-28 with ``PR_202``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: The needs a plan would have read otherwise are held to the graph
   :id: DEC_PLANNED_NEEDS_HELD_TO_THE_GRAPH
   :dec_status: accepted
   :decided_on: 2026-12-28
   :decided_in: PR_202
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_PLAN_NAMED_A_NEED_THAT_IS_NOT
   :statement: Agconflo's one development workflow shall refuse, by code, a plan's part on the requirements that names a need the project's graph does not hold, saying which.

   What a requirement is to say is copied into the graph later, and a need it
   leans on that is none would go with it. Whether a need is there is a lookup, and
   no question to a model.

   The profile tells a need's name by how the graph's own begin, so a constant of
   the code in capitals is none. Every name of the part is held to it and not the
   first of each item alone: the one that was wrong stood within a sentence.

   The alternatives lose:

   - **The other parts as well.** A change or a test may rightly name a marker or a
     test that is still to be written.
   - **The name taken out by code.** The sentence around it leans on it, and its
     writer knows which need was meant.
   - **Left to the correcting of the plan**, which found it by looking at each need
     again for nine minutes, unasked.

   Accepted on 2026-12-28 with ``PR_202``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A text of the graph is held to the change before a step edits it
   :id: DEC_TEXT_HELD_TO_THE_CHANGE_FIRST
   :dec_status: accepted
   :decided_on: 2026-12-28
   :decided_in: PR_203
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_TEXTS_EDITED_THAT_STAY, EVD_TEXTS_TOUCHED_TOLD
   :statement: Agconflo's one development workflow shall ask of each need listed as a text whether the change makes it untrue or leaves it short of what was added, and edit it only where it does.

   The list of texts is made by names, so most of them stay as they are, and to
   find that out the step that edits holds the whole change against the project
   once more. The question is asked with the changes of the code and the text in
   sight and no tools, once the code is made. What it finds is handed to the step
   that edits.

   A text the plan itself has read otherwise is not asked about: it goes to be
   edited with how it is to read. Nor is a text in a file of the code, as what it
   says stands beside what it is about, nor one whose wording was changed as a
   requirement already.

   The alternatives lose:

   - **Asked whether the text is untrue alone.** An account that leaves out what the
     change added is true in every sentence, and was let by.
   - **One question for all texts.** An answer on 27 texts at once is what a small
     model does worst.
   - **Fewer texts listed.** A name in common is all that code can go by, and what
     is not listed is never looked at.

   Approved by the maintainer on 2026-12-28, who had asked why it is wanted and what
   it brings, and was told what was measured and what can go wrong: "ok, yes pls
   add".

.. dec:: What says what a test shows is never short of a change
   :id: DEC_TEST_TEXT_IS_NEVER_SHORT
   :dec_status: accepted
   :decided_on: 2026-12-29
   :decided_in: PR_206
   :refines: DEC_TEXT_HELD_TO_THE_CHANGE_FIRST
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_TESTS_CALLED_TOO_SHORT, EVD_TESTS_ASKED_FOR_UNTRUE_ALONE
   :statement: Agconflo's one development workflow shall take of a listed need that says what a test shows only the answers that the change makes it untrue and that it holds.

   Such a text says what one test does. What a change adds elsewhere is shown by
   tests of its own, and a step told that the text is short of it writes into it
   what the test does not do. The question said already that such a text still
   holds, so the answer is taken away rather than argued against. Which needs
   these are the profile says, by their type.

   The alternatives lose:

   - **Such needs off the list altogether.** A change of the code alters tests that
     stand, and nothing else on the list would see that what is said of them is no
     longer so.
   - **Only those of tests that were altered.** What is said of a test turns untrue
     as well where what it runs through does something else now.
   - **A question of its own for them.** It did as well, 33 answers of 33, but one box
     asks one question (``NOTE_BUILT_CHECK_EXPECTED``), and two boxes would hold the
     same change to the same kind of text.

   Accepted on 2026-12-29 with ``PR_206``, by the maintainer's word for the
   chat it was made in: "You are again allowed to push and merge in this chat"
   and, of the work it belongs to, "Go ahead in the recommended order".

.. dec:: A need whose words a run leaves as they are is no text to go through
   :id: DEC_KEPT_NEED_IS_NO_TEXT
   :dec_status: accepted
   :decided_on: 2026-12-29
   :decided_in: PR_206
   :refines: DEC_TEXT_HELD_TO_THE_CHANGE_FIRST
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_RUN_ACCEPTED_ITS_OWN_DECISION
   :statement: Agconflo's one development workflow shall leave off its list of texts every need of a type its steps may not reword.

   The tools refuse to reword a decision, an evidence or a rule that stood before
   the run (``DEC_NEED_NODES_GUARD_WHAT_STOOD``). A step sent to put one right can
   only leave it or go round the refusal, and one went round it.

   One the plan itself has read otherwise stays on the list with the plan's words:
   how such a decision gets its successor is open (Felix-Ruh/agconflo-issues#87).

   The alternatives lose:

   - **Asked about all the same, and told of in the pull request.** What a decision
     says is what was decided on its day; a change that makes it wrong needs a
     decision of its own, which the plan is asked for.
   - **Left out where the list is made by names.** What the issue's understanding
     named as a document comes to the list beside that.

   Accepted on 2026-12-29 with ``PR_206``, by the maintainer's word for the
   chat it was made in: "You are again allowed to push and merge in this chat"
   and, of the work it belongs to, "Go ahead in the recommended order".

.. dec:: A run gives a need's status only the one value that is its to give
   :id: DEC_STATUS_A_RUN_MAY_GIVE
   :dec_status: accepted
   :decided_on: 2026-12-29
   :decided_in: PR_206
   :refines: DEC_NEED_NODES_GUARD_WHAT_STOOD
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_RUN_ACCEPTED_ITS_OWN_DECISION
   :statement: The need tools of Agconflo's one development workflow shall refuse every status of a need but the one value its profile lets a run give, one for a need the run inserted and one for a need that stood.

   Whether a decision stands is the maintainer's word. ``GRAPH_STATUS`` names each
   such field with both values, ``FIELD:OWN:STOOD``: of Agconflo's decisions a run
   proposes its own and sets one that stood to superseded, nothing else. The tool
   that adds a link refuses the same fields, as a word added to an empty one would
   be a status, and an option that holds something else than ids already.

   The alternatives lose:

   - **Told to the step alone.** It was told to propose, and accepted.
   - **Held by the graph's check after the edit.** The need would stand accepted
     until then, and the check cannot tell a run's need from the maintainer's
     without knowing where the run began.
   - **No status of what stood at all.** A plan may have one superseded, and a
     superseded decision without a successor fails the graph's check already.

   Accepted on 2026-12-29 with ``PR_206``, by the maintainer's word for the
   chat it was made in: "You are again allowed to push and merge in this chat"
   and, of the work it belongs to, "Go ahead in the recommended order".

.. dec:: What takes the place of a decision is written in one answer, and code puts it there
   :id: DEC_SUCCESSOR_WRITTEN_IN_ONE_ANSWER
   :dec_status: accepted
   :decided_on: 2026-12-29
   :decided_in: PR_207
   :refines: DEC_KEPT_NEED_IS_NO_TEXT
   :concerns: WORKFLOW_AGCONFLO
   :supported_by: EVD_STANDING_DECISION_NOT_REWORDED, EVD_SUCCESSOR_BY_THE_GRAPHS_TOOLS, EVD_SUCCESSOR_IN_ONE_ANSWER
   :statement: Agconflo's one development workflow shall have a step write the decision that takes the place of a standing one its plan has read otherwise in one answer of named parts, and put it into the graph by code.

   The step has a box of its own before "edit" and no tools. It is shown the old
   decision and what this work recorded so far, and writes what needs a judgement:
   the id, the title, the statement, the body, and which evidence speaks for it.
   Where a decision this work recorded says so already, it names that one alone, whose
   words stay, as a second would say the same twice. Who follows the new one reads it
   alone, so it gives again each reason of the old one that still holds and each
   alternative set aside. What is the same each time code does: it inserts the new
   decision after the old one, dates it, links it as the old one is, sets the old one
   to superseded and has what followed it follow the new. Where the graph's check
   refuses the outcome, everything is taken back and the step told why.

   It is an item of the work list, after the changes of the code, as their markers
   may follow the old decision. What it left goes the way of an edit from there, through
   the check to the gut check, and one the reader refuses to the step that edits. The
   gut check is told what was done, and shown the words of one named alone, as the edit
   is then of links only.

   Only a decision that is accepted comes to it; one this work proposed is edited.
   Another need that keeps its words and that the plan has read otherwise, such as a
   rule, gets no item: a run cannot change it, and the plan in the pull request says how
   it is to read.

   The alternatives lose:

   - **The graph's tools, and a text saying what a successor has to be.** Some twenty
     calls, each answered by a check that fails until the last of them.
   - **A tool that does it in one call.** The step would offer it for every item, the
     texts among them, where a decision was superseded unasked.
   - **Left to whoever merges the work.** The plan knows how the decision is to read,
     and whoever merges has to find that out again.
   - **The same answer asked for by the step that edits.** It holds the graph's tools,
     and after one refusal it went back to them.
   - **The old one's ground left to the old one**, which stays to be read. Two of three
     new ones then left out why the thing is decided at all.
   - **A second loop with a gut check of its own.** Two boxes more, for what the loop of
     an edit does.

   Accepted on 2026-12-29 with ``PR_207``: the maintainer had the box explained
   once more, with its main risk, was asked whether it may go on the board, into the
   running task and into ``main``, and said "ok yes".

.. dec:: A test expects what should happen, and the run's own tests do not rule on that
   :id: DEC_OWN_TESTS_DO_NOT_RULE
   :dec_status: accepted
   :decided_on: 2026-12-29
   :decided_in: PR_209
   :supported_by: EVD_TEST_HELD_THE_DEFECT
   :refines: DEC_STANDING_TEST_TAKEN
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall tell the steps that list, notice and write test cases that the outcome is what the issue and the project's texts say, though the test may then fail, and that this work's own tests do not rule on it.

   The steps before a test read the code, and what it does is the nearest answer to what
   should happen. One case written down that way becomes a test that passes, and the next
   step takes that test for the project's word. A test that fails has its way on the
   board: whether the test or the code is wrong is asked there, with what the test says.

   The alternatives lose:

   - **Left to the review.** It meets a test that passes, and has the same test to go by.
   - **Every expected outcome looked at by a box of its own.** It would be asked of each
     of some thirty tests, for what the words of the questions set right already.
   - **The tests of this work not shown to the next one.** Then the same test is written
     twice, which ``DEC_STANDING_TEST_TAKEN`` keeps from happening.

   Accepted on 2026-12-29 with ``PR_209``, by the maintainer's word for the
   chat it was made in: "You are again allowed to push and merge in this chat"
   and, of the work it belongs to, "Go ahead in the recommended order".

.. dec:: The work's other tests are taken out with the change
   :id: DEC_OTHER_TESTS_OUT_WITH_THE_CHANGE
   :dec_status: accepted
   :decided_on: 2026-12-29
   :decided_in: PR_210
   :supported_by: EVD_PROOF_BY_A_FAILED_BUILD
   :follows: DEC_TAKEN_OUT_WITHOUT_ITS_NEIGHBOURS
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall run a test without the change on a copy from which the work's other tests are taken out as well, where it is known which commits made that test.

   Tests are built together. One that calls what the change altered keeps every other
   from being built without it.

   Which commits made a test is told by code: the one its sheet names, the first to add a
   name that the command holds and the project did not have before the work, and those
   that changed the lines of such a commit since. Where none is known, all stay, as
   then the test itself might go. What cannot be taken out alone stays as well.

   The alternatives lose:

   - **A model writing the old behaviour back**, with what the change altered left so that
     all of it builds. One more box, whose outcome would have to be proven itself.
   - **The test alone put on the project as it was.** The needs and helpers it came with
     are in its commit, and the ones it changed in others.
   - **The files that do not build left out.** Agconflo's tests stand in the file they test.

   Accepted on 2026-12-29 with ``PR_210``, by the maintainer's word for the
   chat it was made in: "You are again allowed to push and merge in this chat"
   and, of the work it belongs to, "Go ahead in the recommended order".

.. dec:: What does not build without the change proves nothing
   :id: DEC_NOT_BUILT_PROVES_NOTHING
   :dec_status: accepted
   :decided_on: 2026-12-29
   :decided_in: PR_210
   :supported_by: EVD_PROOF_BY_A_FAILED_BUILD
   :refines: DEC_BOARD_REVERT_PROOF_FIXES
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall take a test as proof of a change only where what it runs still builds without that change, as the profile says how to build it, and the test is still there.

   A test program fails the same way for an assertion and for a build, by its exit
   status, and what it prints is each tool's own. So the profile gives a command,
   ``TEST_BUILDS``, handed the test's own; without one the status counts as before. A test
   that proves nothing for this is written again, told what did not build, so that it goes
   by what the project had before as well.

   A failed test run without the change to tell an older defect is held to the same: where
   it does not build there, it is said that it could not be run.

   The alternatives lose:

   - **Told by the exit status**, 101 for a build and 100 for a test. That is one test
     runner's, and the other one of the same language has 101 for both.
   - **The build the profile has already**, for each edit. It holds an edit to its lints too,
     and code without the change has what nothing uses.

   Taking out one change of several and running every check, at the end of a run, stays as
   it is: that the project no longer builds shows there that the change is needed.

   Accepted on 2026-12-29 with ``PR_210``, by the maintainer's word for the
   chat it was made in: "You are again allowed to push and merge in this chat"
   and, of the work it belongs to, "Go ahead in the recommended order".

.. dec:: What the program did before is written back once, and every test is run against that
   :id: DEC_OLD_BEHAVIOUR_WRITTEN_BACK
   :dec_status: accepted
   :decided_on: 2026-12-29
   :decided_in: PR_211
   :supported_by: EVD_PROOFS_AGAINST_THE_OLD_BEHAVIOUR
   :refines: DEC_OTHER_TESTS_OUT_WITH_THE_CHANGE
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall have a step write back, once for all revert proofs, what the work changed in what the program does, with every name left, and prove each test against that copy.

   A test that calls what the change altered builds against such a copy as it is. So no
   test is written again for the sake of its proof, none loses what it asserts, and what
   several share is there for each. ``RULE_REVERT_PROOF`` asks the same of whoever works
   by hand: a helper stays, and what it does goes.

   Whether it is right is told by code, before it is kept. It changes no line but those
   that the work's changes wrote, so no test that stood before is bent to it; one that
   the changes made say something else, for a requirement that reads otherwise now, is
   among those lines and goes back with the rest. All of the project builds with it,
   every test among it, and the tests from before the work pass: were too much written
   back, one of them would fail. Were it too little, a test passes on it, which
   counts as no proof and is tried with the change taken out
   (``DEC_OTHER_TESTS_OUT_WITH_THE_CHANGE``). The same way is gone where the step finds
   nothing that holds, and where a later change of the code or of a test no longer fits.
   A failed test that may show an older defect is run on it as well.

   It is kept in the clone beside the work and not among its commits, for the changes as
   they stand: a second attempt that changes the code writes it anew.

   The alternatives lose:

   - **The change taken out alone**, as before. Eight of sixteen tests did not build then,
     and were written again, weaker, in ten minutes each.
   - **The old behaviour written back for each case.** The same answer fifteen times.
   - **Kept only when every new test fails on it.** Some hold what was so before the work,
     and no code can tell these from what was forgotten.

   Accepted on 2026-12-29 with ``PR_211``: the maintainer had the box, its main risk
   and the first trial explained, was asked whether it may go on the board and into
   ``main``, provided two more trials pass, and said "ok, yea add taht".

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
   proof. It is being built in ``PR_151`` and cannot be run yet: its folder
   holds no manifest. Until it replaces them, ``WORKFLOW_ISSUE`` and
   ``WORKFLOW_RECORD_GOALS`` are the workflows to run.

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

.. dec:: An arrow from phase to phase is the bindings between their steps carrying what it names
   :id: DEC_BOARD_PHASE_ARROW_IS_ITS_BINDINGS
   :dec_status: proposed
   :decided_on: 2026-12-20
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

.. dec:: A loop of the board is an instance invoking a workflow of its contents
   :id: DEC_BOARD_LOOP_IS_AN_INVOKED_WORKFLOW
   :dec_status: proposed
   :decided_on: 2026-12-20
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

.. dec:: A fork of the board is a router or a step with endings
   :id: DEC_BOARD_FORK_ROUTES_OR_ENDS
   :dec_status: proposed
   :decided_on: 2026-12-20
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

.. dec:: A GitHub step of the board is a tool holding a secret
   :id: DEC_BOARD_GITHUB_STEP_HOLDS_A_SECRET
   :dec_status: proposed
   :decided_on: 2026-12-20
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

.. dec:: Every element of the built workflow is labelled with the needs it builds
   :id: DEC_BOARD_ELEMENTS_LABELLED_BY_THEIR_NEEDS
   :dec_status: proposed
   :decided_on: 2026-12-20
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

.. dec:: A model step asks its question word for word as the graph holds it
   :id: DEC_BOARD_QUESTION_ASKED_WORD_FOR_WORD
   :dec_status: proposed
   :decided_on: 2026-12-20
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

.. dec:: A model step is given its activity's rules as a global context
   :id: DEC_BOARD_RULES_GIVEN_AS_GLOBALS
   :dec_status: proposed
   :decided_on: 2026-12-20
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

.. dec:: The issue's text reaches the model steps as a global context
   :id: DEC_BOARD_ISSUE_TEXT_A_GLOBAL
   :dec_status: proposed
   :decided_on: 2026-12-20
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

.. dec:: A block of the board asking several questions is a workflow of model steps asking one each
   :id: DEC_BOARD_BLOCK_OF_SEVERAL_QUESTIONS
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: What is inside a block of the board is labelled by its questions alone
   :id: DEC_BOARD_BLOCK_DRAWN_CLOSED
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: A question several blocks ask is recorded once and linked to each
   :id: DEC_BOARD_QUESTION_SHARED
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's requirements project shall record a question that several steps of a workflow's board ask as one need asked at each of those steps.

   The five blocks running an experiment, "repro", "Experiment" twice,
   "review-n" and "base-n", ask the same questions of different claims,
   through one workflow.

   The alternatives lose:

   - **The question recorded once for each step.** Five copies of one text
     to keep alike (``RULE_ONE_COPY_LINKED``).

.. dec:: What a step needs from further back comes along its board's arrows
   :id: DEC_BOARD_CONTEXT_HANDED_ALONG_ITS_ARROWS
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: A route only a step's text names is labelled with the step
   :id: DEC_BOARD_ROUTE_IN_A_STEPS_TEXT
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: An edit is tried three times before the caller is asked
   :id: DEC_BOARD_EDIT_TRIES
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: STEP_PASSED
   :value: 3
   :statement: Agconflo's one development workflow shall make an edit at most 3 times where the build refuses it.

   The board's: "or again, 3 tries". The issue workflow's cap was the same.

.. dec:: The gut check refuses an edit twice at most
   :id: DEC_BOARD_GUT_CHECK_REFUSALS
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: STEP_APPROVED
   :value: 2
   :statement: Agconflo's one development workflow shall commit an edit its gut check has refused 2 times.

   The board's: "yes, or after 2 no's: a commit". The maintainer, on
   2026-12-18: "This should be able to say "not approved" only twice, after
   that the edit gets automatically accepted."

.. dec:: A revert-proof test proving nothing is fixed twice at most
   :id: DEC_BOARD_REVERT_PROOF_FIXES
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: STEP_PROVES_IT
   :value: 2
   :statement: Agconflo's one development workflow shall fix a revert-proof test that proves nothing at most 2 times.

   The board's: "no: fix it, 2 times". The maintainer, on 2026-12-18: "if a
   test of those doesn't proof anything it should be able to fix the test up
   to 2 times".

.. dec:: A wrong test is fixed three times before the code counts as wrong
   :id: DEC_BOARD_TEST_FIXES
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: STEP_FIX_THE_TEST
   :value: 3
   :statement: Agconflo's one development workflow shall fix a failed test judged wrong at most 3 times and then take the code as wrong.

   The board's: "3 times, then as code wrong". The maintainer, on
   2026-12-18: "For the ones where the test was wrong it should correct the
   test up to 3 times."

.. dec:: A wrong experiment is fixed three times before the code counts as wrong
   :id: DEC_BOARD_EXPERIMENT_FIXES
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: STEP_FIX_THE_EXPERIMENT
   :value: 3
   :statement: Agconflo's one development workflow shall fix a review's experiment judged wrong at most 3 times and then take the code as wrong.

   The board's: "3 times, then as code wrong". The maintainer, on
   2026-12-18, of the hypotheses: "When these fail it should probably be the
   same as with the tests."

.. dec:: A run files three findings at most
   :id: DEC_BOARD_FINDINGS_FILED
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: PART_FINDINGS
   :value: 3
   :statement: Agconflo's one development workflow shall take at most 3 findings of a run on to its tracker.

   The board's: "3 at most", as the issue workflow's
   (``DEC_ISSUE_WORKFLOW_THREE_ISSUES_A_RUN``).

.. dec:: The twenty best-scored hypotheses are tested
   :id: DEC_BOARD_HYPOTHESES_TESTED
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: What a change touches is followed for five rounds at most
   :id: DEC_BOARD_ITEM_ROUNDS
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: PART_UNDERSTAND_EACH_ITEM
   :value: 5
   :statement: Agconflo's one development workflow shall go through the items its understanding turns up in at most 5 rounds.

   The maintainer took the loops that add items on 2026-12-18 as the agent
   proposed them: "Every snowball stops when a round brings nothing new,
   with a cap set for quality first." A fifth round looks at what stands four
   references from what the issue names. No run has measured how many rounds
   end by themselves, so the value is open to change once one has.

.. dec:: Research follows its queries for five rounds at most
   :id: DEC_BOARD_QUERY_ROUNDS
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: PART_RESEARCH_EACH_QUERY
   :value: 5
   :statement: Agconflo's one development workflow shall research one alternative of a decision in at most 5 rounds of queries.

   Capped as the items are (``DEC_BOARD_ITEM_ROUNDS``), and open to change
   the same: "one more query" after each answer, until the facts answer the
   question.

.. dec:: Test cases noticed on the way are followed for three rounds at most
   :id: DEC_BOARD_CASE_ROUNDS
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :bounds: PART_TESTS_EACH_POSITIVE_CASE, PART_TESTS_EACH_EDGE_CASE, PART_TESTS_EACH_NEGATIVE_CASE, PART_TESTS_EACH_REVERT_PROOF_CASE
   :value: 3
   :statement: Agconflo's one development workflow shall write the test cases of one kind in at most 3 rounds.

   A case noticed while writing another is written in the next round. Fewer
   than the items' five (``DEC_BOARD_ITEM_ROUNDS``): each case adds a test
   the project keeps and runs from then on. Open to change once a run has
   measured it.

.. dec:: The workflow reaches GitHub from commands in a container holding its app's key
   :id: DEC_GITHUB_REACHED_FROM_A_CONTAINER
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: No program the clone names runs beside the app's key
   :id: DEC_NO_PROGRAM_OF_THE_CLONE_BESIDE_THE_KEY
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: Each GitHub command's token is good for what that command does alone
   :id: DEC_APP_TOKEN_NARROWED_TO_ITS_COMMAND
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: What the branch holds is asked of GitHub before each push
   :id: DEC_BRANCH_STATE_ASKED_OF_GITHUB
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: The plan's commit is marked in the clone
   :id: DEC_PLAN_COMMIT_MARKED_IN_THE_CLONE
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: A failed call to GitHub is made again only where that cannot do a thing twice
   :id: DEC_GITHUB_CALL_MADE_AGAIN
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: The commands are proved against a stub answering at GitHub's own name
   :id: DEC_COMMANDS_PROVED_AT_GITHUBS_NAME
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: A command's list is split by the record separator
   :id: DEC_LIST_SPLIT_BY_RECORD_SEPARATOR
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: The tracker is searched for any of a finding's first six words
   :id: DEC_TRACKER_SEARCHED_FOR_ANY_WORD
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: The search service is published at the address of Docker's default bridge
   :id: DEC_SEARCH_AT_THE_BRIDGES_GATEWAY
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: A page is fetched only from a public address the command checked itself
   :id: DEC_PAGE_FROM_A_CHECKED_ADDRESS
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: A page is given as w3m prints its main part, at most 100000 bytes of it
   :id: DEC_PAGE_AS_W3M_PRINTS_IT
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: A search gives ten results, each with its excerpt
   :id: DEC_SEARCH_GIVES_TEN_RESULTS
   :dec_status: proposed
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

.. dec:: The workflow's tools run in one image
   :id: DEC_ONE_IMAGE_FOR_THE_TOOLS
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: The tool image is tagged by what it is built from
   :id: DEC_TOOL_IMAGE_TAGGED_BY_ITS_SOURCES
   :dec_status: proposed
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

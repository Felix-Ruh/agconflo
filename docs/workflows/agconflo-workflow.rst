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

.. dec:: Named fields and lists are what the workflow's steps hand on
   :id: DEC_BOARD_SHEETS_AND_LISTS
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: A tool of the workflow runs a file
   :id: DEC_BOARD_COMMANDS_ARE_FILES
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: Every step of the work is a commit saying its kind
   :id: DEC_BOARD_STEP_COMMITTED_BY_ITS_KIND
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: The project's own checks are one of the new tests' results
   :id: DEC_BOARD_GATE_AMONG_THE_RESULTS
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall run every new test by its own command and then the project's whole gate, and take the gate as one more result.

   The board says "All new tests run together (GATE)" and hands on "each
   result", while a gate gives one status and one log. A test that stood
   before and fails now is a failed test too, judged as any other: is it the
   test or the code?

   The alternatives lose:

   - **The gate's log taken apart into tests.** Its form is each project's
     own.
   - **The new tests alone.** A regression an old test shows would first be
     seen by the last gate, which ends the run.

.. dec:: A change the checks do not need is told, and does not end the run
   :id: DEC_BOARD_UNCAUGHT_CHANGE_TOLD
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: One claim is given three commands to settle it
   :id: DEC_EXPERIMENT_ATTEMPTS
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall try at most 3 commands to settle one claim, and one alone where the command is given.

   As the issue workflow does, whose 20 checks of one run took 24 attempts
   and left none unsettled (``EVD_TRY_NODE_ON_A_FIXTURE``). A command given,
   by the step setting an experiment right or for the code before the
   change, would show the same a second time.

.. dec:: A name common to many files is not followed
   :id: DEC_COMMON_NAME_LEFT_OUT
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall leave a name that stands in more than 12 of a project's files out of its search for what a change touches.

   Each file found is an item a model looks at. Of the 1356 names Agconflo's
   own code defines with an underscore or a capital inside, counted on
   2026-12-21 over its 368 files outside the graph, 1347 stand in at most 12
   files; the other nine are words such as ``is_empty``, ``as_str`` and
   ``node_type``, in up to 57. The review looks for a caller no list held
   (``MARK_NET_THE_REVIEW_S_REGRESSIONS_BRANCH_CATCHES``).

.. dec:: Three pages of a search are read
   :id: DEC_PAGES_READ_PER_SEARCH
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall read the first 3 pages a search of the web finds that no earlier search of the same round found.

   Each page is a model step of its own, and a search that misses is made
   again by "one more query", up to five rounds
   (``DEC_BOARD_QUERY_ROUNDS``). Open to change once runs show how often the
   page that answers came later.

.. dec:: The Rust tool reads an edit as a model writes it
   :id: DEC_EDIT_BLOCK_READ_BY_THE_RUST_TOOL
   :dec_status: proposed
   :decided_on: 2026-12-21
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

.. dec:: No edit reaches into git's own folder
   :id: DEC_EDIT_LEAVES_GIT_ALONE
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO, WORKFLOW_ISSUE
   :statement: Agconflo's workflow-edit shall refuse an edit of a file that lies in a folder named .git, by its name or through a link.

   A line of ``.git/config`` names a program git runs, ``core.fsmonitor``
   among them, and the commands pushing the work run git beside the app's
   key. A model writes where it is told to, and what tells it may come from
   a page of the web or an issue. The commands holding the key also run git
   on a clone of their own (``DEC_GITHUB_REACHED_FROM_A_CONTAINER``); this
   keeps the clone's git as the launcher made it for every other step.

.. dec:: What is the project's own lies in a profile folder
   :id: DEC_BOARD_PROFILE_A_FOLDER
   :dec_status: proposed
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

.. dec:: The launcher resumes a run past a step's failure
   :id: DEC_RUN_RESUMED_AFTER_A_FAILURE
   :dec_status: proposed
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall have its launcher resume a run a step's failure stopped, until the same failure stops it twice in a row.

   A resume performs the failed step again
   (``DEC_RUN_ENDING_FAILURE_UNRECORDED``), and a run of hours holds
   hundreds of model steps, each of which may find no usable answer in five
   tries or meet a server that is starting. The same failure twice is one
   that a third try would meet as well.

   The alternatives lose:

   - **A number of resumes.** Three passing failures in three places would
     end a run that is getting on.
   - **The run left for a person to resume.** It works overnight, and the
     stages of the issue workflow were each lost for less.

.. dec:: The launcher exits with a status for each ending
   :id: DEC_ENDING_AS_THE_LAUNCHERS_STATUS
   :dec_status: proposed
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall have its launcher exit with the status its board gives the ending a run reached, 9 where the change was found wrong and 10 where the run awaits an answer.

   The board writes "ends 0" and "ends 3" to "ends 8", the issue workflow's
   statuses, and of the other exit only that "the run fails". ``agconflo`` itself
   exits 0 at every ending and names it in the record (``USE_ENDINGS``), and
   its 3 for a run awaiting a person would be the board's 3.

.. dec:: A tool's output is limited where it is made
   :id: DEC_BOARD_OUTPUT_CUT_BY_ITS_COMMAND
   :dec_status: proposed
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

.. dec:: Runs are held to the board by what their records hold
   :id: DEC_RUNS_HELD_TO_THE_BOARD
   :dec_status: proposed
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

.. dec:: What went wrong is written without the app's key, and pushed as it was written
   :id: DEC_WRONG_TURN_WRITTEN_WITHOUT_THE_KEY
   :dec_status: proposed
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

.. dec:: The launcher prints the structure the build is held to the board by
   :id: DEC_STRUCTURE_PRINTED_BY_THE_LAUNCHER
   :dec_status: proposed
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

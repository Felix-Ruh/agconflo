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
   supplying it is Felix-Ruh/agconflo-issues#69. The 16 activities each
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
   until this one. Where the global comes from is
   Felix-Ruh/agconflo-issues#69's to settle.

   The alternatives lose:

   - **A binding from "Read the issue" to each model step reading it.**
     Arrows the board says it does not draw, each entering a loop's
     workflow as a parameter, and every one refused by check 2.

.. dec:: A model step asks every question the graph records for it
   :id: DEC_BOARD_STEP_ASKS_EVERY_QUESTION
   :dec_status: proposed
   :decided_on: 2026-12-21
   :decided_in: PR_166
   :concerns: WORKFLOW_AGCONFLO
   :statement: Agconflo's one development workflow shall have a model step ask every question the graph records for it, as many as its board's text counts, a question several steps ask recorded once and linked to each.

   The board draws one block where several model calls are meant: "3 model
   steps: subject, problem, change", "2 model steps: a title, words to
   search", "model steps: approach, changes, tests, pitfalls". Each is one
   instance whose script asks a model several times, every call given what
   its question needs and nothing of the others' talk, as separate steps
   would. The five blocks running an experiment, "repro", "Experiment"
   twice, "review-n" and "base-n", ask the same questions of different
   claims.

   The alternatives lose:

   - **One question to a step.** The parts of a message would be asked in
     one breath, which the issue workflow split for quality, and the board
     says "3 model steps".
   - **An instance for each question.** The board draws one block, and a
     step built twice is refused (``DEC_BOARD_ELEMENTS_LABELLED_BY_THEIR_NEEDS``).
   - **The same question recorded once for each step.** Five copies of one
     text to keep alike.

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

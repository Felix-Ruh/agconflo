=====================================
Decisions about how knowledge is kept
=====================================

How the knowledge an agent working on Agconflo works from is held in the
graph (``STKH_KNOWLEDGE_IN_THE_GRAPH``) so that one step of work can be given
what it needs and nothing else (``STKH_ONLY_WHAT_A_STEP_NEEDS``). The types,
fields and links below were designed from the questions that knowledge has
to answer, and an existing one was taken only where it answered as well
(``STKH_METAMODEL_FROM_NEEDS``).

.. dec:: A rule of work is a need of its own type
   :id: DEC_RULE_IS_A_NEED_TYPE
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_91
   :supported_by: EVD_KNOWLEDGE_INVENTORIED
   :statement: Agconflo's requirements metamodel shall hold each rule of work as a need of a type of its own.

   A rule of work obliges an agent working on Agconflo - to plan before
   implementing, to pass ``--strict`` to a query, never to commit a secret. It
   is a ``rule``: one obligation in its ``statement``, held to the EARS
   grammar its ``ears_pattern`` names with an agent as its subject, and the
   reason for it in its body.

   Every question the inventory found is asked of rules
   (``EVD_KNOWLEDGE_INVENTORIED``), so a query has to be able to say "the
   rules" and mean nothing else. The types that exist each answer something
   else:

   - A decision, ``dec``, is a choice of Agconflo's design among
     alternatives, found by what it shaped - the code that follows it. About
     170 rules among the 263 decisions of the day would answer every query
     about the design with working mode, and a rule has no alternatives it was
     chosen over, no status of being superseded by evidence.
   - A stakeholder requirement is a goal. A rule serves one: "pass
     ``--strict``" is a means to ``STKH_GRAPH_QUERIED_FIRST``, and is not a
     goal anyone holds for its own sake.
   - A feature requirement is a behaviour of the product, verified by its
     tests through the V. A rule is an agent's conduct, checked by a gate, a
     report or a reviewer.

   The subject is an agent because a rule obliging Agconflo is a requirement
   of the product filed in the wrong place.

.. dec:: An activity of work is a need a rule applies during
   :id: DEC_ACTIVITY_IS_A_NEED_TYPE
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_91
   :supported_by: EVD_KNOWLEDGE_INVENTORIED, EVD_NEW_TYPES_QUERYABLE
   :statement: Agconflo's requirements metamodel shall hold each activity of work as a need that a rule names with a during link.

   An activity is what an agent is doing - gathering facts, planning,
   committing, recording what it learned. "Which rules apply to what I am
   doing" is the first question of every step, and the one
   ``STKH_ONLY_WHAT_A_STEP_NEEDS`` turns on: a step that commits is given the
   rules of committing.

   A field naming the activity was the alternative, and it loses three ways.
   A rule often applies during several activities, where a field holds one
   value. The activities have an order of their own - planning after
   gathering, committing after reviewing - which belongs between them and has
   no place on a field of each rule. And adding an activity would change an
   enum, re-approving the expected output of the metamodel's checks; as a
   need it is one more need. A node type of a workflow can also come to name
   the activity it performs, by a link, and be handed exactly its rules.

.. dec:: A tool the project uses is a need its knowledge concerns
   :id: DEC_TOOL_IS_A_NEED_TYPE
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_91
   :supported_by: EVD_KNOWLEDGE_INVENTORIED, EVD_NEW_TYPES_QUERYABLE
   :statement: Agconflo's requirements metamodel shall hold each tool its development uses from outside as a need that a rule, a decision or evidence names with a concerns link.

   ubc, git, cargo, nextest, docker, the local model server: much of what an
   agent has to know is what one of them does wrong, and an agent about to use
   one asks for everything concerning it. A ``tool`` need is what that
   question selects on, and ``concerns`` joins a rule, a decision or a
   measurement to the tools it is about.

   A component was the alternative, and is not one: a component is part of
   Agconflo, has requirements allocated to it and names its crate, so "the
   components of the engine" would return git. A field naming the tool fails
   where one trap concerns two tools at once - ubc run inside docker - and a
   tool has facts of its own, such as the file pinning its version.

   ``concerns`` may also point at a component, so a rule about working on one
   part of the engine says which.

.. dec:: A rule says who it is for, what it allows and what checks it
   :id: DEC_RULE_FIELDS
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_91
   :supported_by: EVD_KNOWLEDGE_INVENTORIED
   :statement: Agconflo's requirements metamodel shall give a rule fields with fixed values for its audience, its authority and what checks it, and take when it applies from its EARS pattern.

   - ``audience``: ``all``, ``chat`` or ``workflow``. An agent in a chat beside
     the maintainer can ask; a step of a workflow has nobody to ask and must
     never push. 25 of the facts the inventory moved apply to a chat agent
     alone.
   - ``authority``: ``do``, ``ask`` or ``never`` - an obligation the agent
     carries out, a point where it stops and asks the maintainer, a
     prohibition. A step of a workflow reads ``ask`` by the rule that makes
     it decide alone, which narrows every ``ask`` rule at once.
   - ``checked``: ``gate``, ``report`` or ``review`` - whether a machine
     refuses a breach, prints it for a reader, or only a reviewer can see it.
     What only review catches is where a reviewer has to look.

   Each is a small closed set with no relations of its own, which is what a
   field with an enum is for; a need per value would carry nothing a link
   could follow. When a rule applies - always, on an event, while a state
   holds, if something unwanted happens - is exactly what ``ears_pattern``
   already says, and taking it from there holds the rule's statement to the
   grammar of that pattern with no rule of its own.

.. dec:: A rule is linked by what it is to other needs
   :id: DEC_RULE_LINKS
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_91
   :supported_by: EVD_KNOWLEDGE_INVENTORIED, EVD_NEW_TYPES_QUERYABLE
   :statement: Agconflo's requirements metamodel shall link a rule to its goal by derived_from, to its evidence by supported_by, to its decision by follows, and to other rules by refines, excepts and after.

   A link says how two needs relate, so a query can follow one relation and
   not another; a tree of one parent and bare children says only that they
   are related.

   Taken as they are, because each means here what it means elsewhere:
   ``derived_from`` to the stakeholder requirement a rule serves, the goal one
   level up, as a feature requirement's does; ``supported_by`` to the
   measurement a rule rests on, as a decision's does - and a tool's known
   trap is the measurement that the rule guarding against it rests on, so no
   separate link for a trap; ``follows`` to the decision a rule acts on, as
   code's marker does.

   New, because none of those means it: ``refines`` to a rule this one is a
   narrower case of; ``excepts`` to a rule this one overrides for its
   audience or case; ``after`` to the rule or activity this one comes after,
   which is how a procedure's order and the cycle of work are kept;
   ``during`` and ``concerns`` as the decisions above give them. Reusing
   ``derived_from`` for ``refines`` would turn every query walking up from a
   requirement to its goals sideways into rules.

   Each link is written on the need written second, so none dangles when it
   is written.

.. dec:: An agent is pointed at the graph by one line
   :id: DEC_ONE_LINE_ENTRY
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_91
   :supported_by: EVD_AGENT_FILES_MEASURED, EVD_FRESH_SESSION_RECORDED_A_RULING, EVD_DSH_RUNS_THE_REPOSITORYS_HOOKS, EVD_DSH_AGENT_EXPLORED_BEFORE_THE_GRAPH, EVD_START_PAGE_FOLLOWED
   :concerns: TOOL_CLAUDE_CODE, TOOL_DSH, TOOL_GH
   :statement: Agconflo shall point an agent at its knowledge with one line naming the graph, the repository of its issues and the query for the rules of starting a task.

   The maintainer's words of 2026-12-12: "ok then have a single hint to where
   the entry to the docs is". An agent starts with nothing but where it is
   started, so something outside the graph has to say the graph is there;
   whatever says it holds no knowledge of its own but where the issues are,
   so it has nothing that can grow.

   It names one query, for the rules of starting a task (``ACT_START``): the
   first page an agent reads, each rule showing with an example query or
   command how to find one thing a task needs - the rules of an activity, what
   the graph says about a thing, a development workflow, how to record what
   is learned. The examples are needs, each asked for and changed on its own,
   and the line stays one line. And it names the repository of the issues,
   since a task names an issue by its number and the code's repository
   numbers its pull requests the same way. The maintainer's words of
   2026-12-13, asked whether the line should name the issues repository:
   "yes, also make sure that that first page queried makes it clear to first
   look at the graph with a few examples, depending on what's necessary".
   Until then it named the rules of recording and the list of activities,
   and an agent given an issue explored the files for 18 calls, ran those two
   queries, and looked for the issue in the code's repository
   (``EVD_DSH_AGENT_EXPLORED_BEFORE_THE_GRAPH``); given the new line, an agent
   read the issue from the issues repository first and asked for the start
   rules fifth (``EVD_START_PAGE_FOLLOWED``).

   The same line reaches every agent: printed at the start of a Claude Code
   session by the repository's session-start hook, at the start of a dsh
   session by the same hook, which dsh's hook bridge runs
   (``EVD_DSH_RUNS_THE_REPOSITORYS_HOOKS``), first in the README for
   anyone who opens the repository, and given to a step of a workflow by its
   workflow. A short instruction file was the alternative: Claude Code loads
   such a file whole into every session, and AGENTS.md and CLAUDE.md both
   grew by being appended to (``EVD_AGENT_FILES_MEASURED``). A need in the graph acting
   as an entry document was the other, and it is one document again, read
   whole by every step.

   What the README keeps beside the line is the setup of a clone, which
   installs ``ubc``, the tool that asks the graph, and so has to be readable
   before the graph can be. A second line points a person who only wants to
   run a workflow at the usage needs (``DEC_USAGE_IS_A_NEED_TYPE``).

.. dec:: A workflow, its flaws and its stopgaps are needs
   :id: DEC_WORKFLOW_KNOWLEDGE_IN_THE_GRAPH
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_95
   :supported_by: EVD_FIRST_FULL_RUN
   :statement: Agconflo's requirements metamodel shall hold each development workflow, each flaw seen in its runs and each stopgap it carries as needs of types of their own.

   The learning loop asks of a workflow: which flaws are open, how often each
   was seen and in which runs, which one a round picked as the worst, which
   flaw is part of another, which stopgaps it carries and what removes each.
   A tally sheet in a file answered them as prose, appended to; the graph
   answers each with a query.

   A ``flaw`` is seen in runs, so ``seen_in`` links it to the evidence of
   each, and the tally is a count; a round's ``dec`` ``picks`` the one it
   fixes, resting on its run's evidence. Evidence alone was the alternative
   for a flaw, and loses: evidence is one sighting on one date, where a flaw
   spans runs and has a status. A ``stopgap`` is not a flaw: no run found it,
   the engine's limit made it, and the issue that removes it is a field of
   its own. A ``workflow`` is a need so that all of these name it in
   ``concerns`` and a query starts from it; its folder is its ``path``.

.. dec:: How a workflow is written is a need of its own type
   :id: DEC_USAGE_IS_A_NEED_TYPE
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_96
   :supported_by: EVD_README_USAGE_MEASURED
   :statement: Agconflo's requirements metamodel shall hold how each thing an author writes or types to run a workflow is written as a need of a type of its own, linked to the requirements saying what the engine does with it.

   An agent writing a workflow asks: how is this written, in which file, and
   what does the engine do with it? A ``usage`` answers the first with an
   example in a code block in its body, which a gate requires; the second
   with ``written_in``, one of the manifest, the model mapping, the grants
   file, the workflow document, the node type documents, a script or the
   command line; the third by ``specified_by`` links to the component or
   feature requirements that say it, whose tests check it. What the engine
   does stays in those requirements, said once (``EVD_README_USAGE_MEASURED``
   found it there already), and the usage shows only the writing.

   The alternatives lose:

   - **An example in a requirement's body.** The manifest alone is read by
     eleven component requirements in five feature documents; an example in
     each would say the manifest eleven times, and an example in one would be
     found from none of the others.
   - **A rule.** A usage obliges nobody; it shows. What an author has to do
     beside writing - grant a copy, pull an image - is a rule, and is one.
   - **A section of the README.** It was one, read whole by whoever wanted
     one key of it, and nothing linked it to the requirements it showed.

   ``written_in`` is a field with fixed values, as ``DEC_RULE_FIELDS`` gives
   a rule's: seven places with no relations of their own. ``concerns`` may
   name a tool a usage needs, as Docker for a grants file.

.. dec:: No agent instruction file is kept, and Claude Code's memory is off
   :id: DEC_NO_AGENT_FILES
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_97
   :supported_by: EVD_AGENT_FILES_MEASURED, EVD_CLAUDE_CODE_MEMORY_AND_HOOK
   :concerns: TOOL_CLAUDE_CODE
   :statement: Agconflo's repository shall hold no agent instruction file and switch Claude Code's memory off for the project.

   The maintainer's words of 2026-12-12, of the project's memory, AGENTS.md
   and CLAUDE.md: "in the end I don't want these files (aka they should get
   "deleted" (but really just moved to a backup location and never be used
   again unless to check if this migration missed anything)) and also a
   fixed rule that they should never be created again in the future, once
   everything is migrated (that one also in the docs)".

   Removed once what they held was in the graph, and copied with the
   project's memory to a folder outside every place an agent loads from, to
   check the migration against and for nothing else. ``RULE_NO_NOTES_FILE``
   is the rule, and the gate of ``RULE_NO_MARKDOWN_DOCUMENT`` refuses an
   AGENTS.md or a CLAUDE.md anywhere in the tree as it refuses any Markdown
   file; ``"autoMemoryEnabled": false`` in ``.claude/settings.json``
   keeps Claude Code from writing a memory again
   (``EVD_CLAUDE_CODE_MEMORY_AND_HOOK``), which no check in the repository
   could see, since the memory lives outside it. A rule alone was the
   alternative, and a rule stops nobody who was not told it: these files
   grew by agents appending to them (``EVD_AGENT_FILES_MEASURED``).

.. dec:: A pull request is a need, and each decision names the one it was made in
   :id: DEC_PULL_REQUEST_IS_A_NEED_TYPE
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_132
   :statement: Agconflo's requirements metamodel shall hold each pull request as a need of its own, which each decision made in it names by a link.

   The maintainer's words of 2026-12-18, after a plan's decisions had been
   written as a table on its issue: "also, you shouldn't document stuff in
   text files; so your decisions should be documented in the graph. not the
   issue or pr you can make a pr node in the graph and then link decisions,
   so you can query them"; then "if the existing structure doesn't fit it
   should be change to fit it instead of working around it"
   (``RULE_EXTEND_THE_METAMODEL``); and "so you can also add a proposed one
   or literally anything you think ist good for whats needed".

   A ``pull_request`` is ``PR_`` and the pull request's number, titled as the
   pull request is, with ``issues`` naming the issues it works on. Its body
   holds the plan of the work - its scope, build order, pitfalls, tests and
   what in it is most likely wrong - and a decision names the pull request it
   was made in by ``decided_in``, at most one. A plan's decisions are written
   as decisions before the maintainer approves them, ``proposed`` until then
   (``DEC_DECISIONS_PROPOSED_UNTIL_APPROVED``), so what a piece of work
   decided and why is one query, during the work and after it.

   The alternatives lose:

   - **An issue as the need.** An issue is worked on by several pull
     requests - Felix-Ruh/agconflo-issues#12 by eight - and lives in the
     maintainer's private repository, while a decision is made, reviewed and
     merged in one pull request.
   - **A field on the decision naming the pull request.** No need would hold
     the plan, and finding a piece of work's decisions would match text.
   - **The issue's and the pull request's own text,** where plans were kept
     until this ruling, and where no query reaches.

.. dec:: A decision recorded before pull requests were needs names the one that first put it on main
   :id: DEC_DECISIONS_LINKED_BY_FIRST_MERGE
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_132
   :supported_by: EVD_DECISIONS_TRACED_TO_PULL_REQUESTS
   :statement: Agconflo's requirements project shall link each decision recorded before 2026-12-18 to the merged pull request whose merge first put its id on main.

   So that every decision names its pull request
   (``DEC_PULL_REQUEST_IS_A_NEED_TYPE``) and a schema rule can require the
   link of each. All 385 were traced, and the 128 pull requests merged by
   then are needs, titled as they were, with the issues their descriptions
   close or are part of; they hold no plan, which their issues and
   descriptions kept.

   For 47 decisions, most of them moved into the graph from memory, the
   README or comments, the pull request recorded the decision rather than
   made it, and ``decided_on`` keeps the earlier day
   (``EVD_DECISIONS_TRACED_TO_PULL_REQUESTS``).

   The alternatives lose:

   - **The pull request merged on the decision's day.** Several merge on one
     day, and a moved decision's day comes before every pull request that
     could hold it.
   - **The last pull request that changed the decision.** Marking a decision
     superseded changes it without deciding it again.
   - **No link for the decisions of before.** No rule could then require
     the link, and a query by pull request would miss most of the graph.

.. dec:: Each element of a workflow's planning board is a need of its own
   :id: DEC_BOARD_ELEMENTS_AS_NEEDS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_153
   :statement: Agconflo's requirements metamodel shall hold each block, section, arrow and text of a workflow's planning board as a need of its own, naming its element on the board.

   The planning board of the one workflow is its requirement
   (``DEC_PLANNING_BOARD_IS_THE_REQUIREMENT``), and the maintainer asked for
   a script that "for each arrow in the graph and for each node, proves
   there is a 1:1 mapping and everything really got into the
   requirements". So each element is one need, found by the element's id
   in its ``board`` field: a block is a ``step``, its kind in
   ``step_kind``; a section a ``part``, its kind in ``part_kind``; an arrow
   a ``flow``, its kind in ``flow_kind``, the block, section or text it
   starts and ends at by ``leaves`` and ``enters``, since two arrows of the
   board end at a text; a text beside them a ``mark``. Each names the
   section holding it by ``within``.

   The alternatives lose:

   - **An arrow as a link between two steps.** A link carries no label, and
     an arrow's label is what it hands on; nor could a check name an arrow
     that has no counterpart.
   - **The board's export kept as a file alone.** The requirement would
     stand outside the graph, which no query reaches
     (``DEC_WORKFLOW_KNOWLEDGE_IN_THE_GRAPH``).
   - **An existing type.** A ``usage`` shows how a document is written, a
     ``workflow`` a whole workflow; neither is one step of it.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A normalized snapshot of a planning board is kept beside its needs
   :id: DEC_BOARD_SNAPSHOT_KEPT
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_153
   :statement: Agconflo's requirements project shall keep a normalized snapshot of each workflow's planning board beside its needs, checked against them at every commit.

   The board lives in an artifact a chat reaches and the commit hook and CI
   do not. The snapshot holds what the check compares - each element's id,
   kind, colour, text, place and size, and an arrow's ends, label and dash
   - and none of the artifact's notices. A chat agent exports the board,
   normalizes it and commits the snapshot after every change of the board,
   and runs the check on the fresh export at the end of every stage, so a
   change the maintainer made between two commits is found.

   The alternatives lose:

   - **The check run from a chat alone.** Nothing would hold the needs to
     the board between two such runs, and a commit could drift from it
     unseen.
   - **No snapshot, the needs alone.** Nothing would show what the board
     drew when a need was written.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A planning board is checked against its needs by a tool of the workspace
   :id: DEC_BOARD_CHECKED_BY_A_WORKSPACE_TOOL
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_153
   :statement: Agconflo shall check a planning board's snapshot against its needs with a tool of its own workspace.

   ``board-check``, beside ``junit-to-needs`` and ``workflow-edit``: it
   normalizes an export into the snapshot, and compares a snapshot with
   the needs ``ubc query cypher --format json`` gives, both ways, naming
   every difference.

   The alternatives lose:

   - **A shell script with jq.** Which section an element lies in is
     geometry, and a difference is worth naming with both sides; both are
     long in jq and short in Rust, where they are tested like the rest.
   - **Python.** None is in the repository (``DEC_NO_PYTHON_IN_THE_REPOSITORY``).
   - **ubc's schema rules alone.** They read needs, never the board.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A planning board is recorded as it stands
   :id: DEC_BOARD_RECORDED_AS_IT_STANDS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_153
   :statement: Agconflo's requirements project shall record a planning board as it stands and leave what the engine needs to run it to features of the engine.

   Where a block, an arrow or a text does not say enough for the engine to
   run it, the engine gains what reads it as drawn; the board is not
   redrawn for the engine, as the maintainer ruled
   (``DEC_PLANNING_BOARD_IS_THE_REQUIREMENT``). What the board draws only as
   a text beside a fork - "no: next", "stop: ends 3" - is recorded as the
   text it is, a ``mark``, and read as the fork's route.

   The alternatives lose:

   - **The board completed for the engine first.** A router for every
     snowball, a step for every item's result: the requirement would be
     changed to fit the engine, the one thing ruled out.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The built workflow is checked against its board's needs by the board's tool
   :id: DEC_BUILT_CHECKED_BY_THE_BOARD_TOOL
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_161
   :statement: Agconflo shall check the structure agconflo check prints of its one development workflow against the needs of its planning board with the workspace tool that checks the board.

   ``board-check built NEEDS STRUCTURE`` reads the needs as the board check
   does and the structure ``check --structure`` prints, which is what the
   engine read as a run would (``DEC_STRUCTURE_PRINTED_BY_CHECK``), and
   names every difference both ways. What it holds each need to is
   ``NOTE_BUILT_CHECK_EXPECTED``.

   The alternatives lose:

   - **A crate of its own.** The needs would be read by two programs.
   - **Cypher gates.** They read the graph and no structure.
   - **The workflow's documents read by the check.** A second reading
     beside the engine's, which could differ from it.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: The built workflow is held to its board phase by phase until complete
   :id: DEC_BUILT_CHECKED_PHASE_BY_PHASE
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_161
   :statement: Agconflo's check of its one development workflow shall hold every need within a phase whose section the workflow declares, and with --complete every need, and name each other need not built.

   The workflow is built a phase in each pull request, so until a phase's
   section is declared its needs are named, not refused: the hook and CI
   hold every phase built so far and none not yet begun. An element no
   need names, or one built otherwise than its need says, is refused from
   the start. The hook and CI give ``--complete`` since ``PR_172``, which put
   in the last phase.

   The alternatives lose:

   - **Every need held from the start.** Every commit would be refused
     until the last phase.
   - **A need not built only reported.** A step taken out of a built
     phase would pass.
   - **The phases built listed by hand.** One more value to keep true,
     where the section is the build's own.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: An arrow is checked as built where each element labelled with it joins its ends
   :id: DEC_BUILT_ARROW_JOINS_ITS_ENDS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_161
   :statement: Agconflo's check of its one development workflow shall hold each arrow of its board built by an element joining the arrow's two ends, and every other element labelled with it joining the ends of a path of arrows its label names.

   ``DEC_BOARD_ARROW_IS_ITS_BINDINGS`` built an arrow as one binding for
   each thing its label names, and had check 2 count them; the labels do
   not say how many. Of the 27 arrows leaving a fork, 16 write no "route:
   things" but a route alone, "CHANGE" or "a hint", or things alone; and
   "obvious errors, if any" is one thing with a comma in it. An element
   joins an end where it is the end's element or, for a part, one within
   it; through an instance invoking a workflow, also the instance inside
   whose output or ending it gives, or whose parameter it fills. Leaving a
   fork, a router's branch names the instance the arrow goes on to, or the
   binding takes one of the fork's endings. A binding handing on what was
   made further back names every arrow on the way
   (``DEC_BOARD_CONTEXT_HANDED_ALONG_ITS_ARROWS``): it starts at the first
   one's start and ends at the last one's end, each arrow starting where the
   one before it ends or within it, and none of them only orders. How many
   elements build an arrow is left to the build.

   The alternatives lose:

   - **The things counted, split at commas.** It miscounts as measured.
   - **A number on each arrow's need.** Check 1 holds a need to the
     board's text, which gives no number.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A model step's question is a need of its own
   :id: DEC_BOARD_QUESTION_IS_A_NEED
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_162
   :statement: Agconflo's requirements metamodel shall hold the question a model step of a workflow's board asks as a need of its own, linked to its step and to the activity whose rules the step is given.

   A block of the board says what its step does, "model: one edit to one
   file", and check 1 holds the step's need to that text; the question
   the model is asked is longer, and written when the step is built. A
   ``question`` names its step by ``asked_at`` and its activity by
   ``during``, as a rule names one.

   The alternatives lose:

   - **A field on the step's need.** A field holds one line, and the need's
     body is check 1's.
   - **The question in the workflow alone.** No query would reach it, and
     check 3 would hold the script to nothing.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: Each model step's script and node type are checked with the structure
   :id: DEC_BUILT_CONTENT_CHECKED_WITH_THE_STRUCTURE
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_162
   :statement: Agconflo's check of its one development workflow shall hold each model step's script to its question and its node type to the global of its activity's rules, phase by phase with the rest of the check.

   ``board-check built`` reads each script the structure names, from the
   top manifest's folder it is given, and holds a step only once its
   phase is built (``DEC_BUILT_CHECKED_PHASE_BY_PHASE``). A model step's
   script asks a model and a code step's does not, which tells the two
   apart where the structure prints both as scripts.

   The alternatives lose:

   - **A command of its own.** The phases' gating would be written twice.
   - **Cypher gates.** They read no script.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A limit is a decision holding its value and bounding an element of the board
   :id: DEC_LIMIT_VALUE_ON_ITS_DECISION
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :statement: Agconflo's requirements metamodel shall hold the number a limit of a workflow's board is set to as the value of the decision setting it, linked to each element of the board it bounds.

   ``RULE_VALUE_RECORDED_AS_A_DECISION`` asks a decision for every limit,
   and check 3 has to find its number: ``value`` holds it, ``bounds`` names
   the step or the part it limits. The statement writes the same number, so
   that it reads by itself, and the check holds the two to each other.

   The alternatives lose:

   - **The number read out of the statement.** "2 times" and "at most 2 of
     the 3" read alike to a program.
   - **A field on the step's or the part's need.** Check 1 holds that need
     to the board, which leaves several numbers open.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A built limit is held to the value its decision sets
   :id: DEC_BUILT_LIMIT_HELD_TO_ITS_DECISION
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :statement: Agconflo's check of its one development workflow shall hold a limit bounding a part to the rounds or the most its loops take and one bounding a step to the one line of a script that names its decision.

   The engine counts a loop's rounds and the items it takes, and the
   structure prints both. What a fork counts, three tries or two refusals,
   its script counts, so the line setting the number names the decision:
   ``local tries = 3 -- DEC_BOARD_EDIT_TRIES``. Both ways: a cap built that
   no decision sets is refused, and so is a step or a part whose text on the
   board writes a limit no decision sets.

   The alternatives lose:

   - **Each limit handed to the workflow as an input.** The board draws no
     arrow for it, and a run could be started with another.
   - **A module of limits generated from the graph.** A generated file
     committed, as for the questions
     (``DEC_BOARD_QUESTION_ASKED_WORD_FOR_WORD``).
   - **Runs alone, check 4's.** A stub run shows that a fork gives up, and
     would show the number only by a run made for each.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A step's script is checked together with the modules it requires
   :id: DEC_BUILT_SCRIPT_READ_WITH_ITS_MODULES
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_166
   :statement: Agconflo's check of its one development workflow shall read a step's script together with every module that it requires, directly or through another.

   A step may ask its questions through a module it shares with others: the
   issue workflow's steps all did, and the experiment is one machinery five
   steps use. ``PR_162`` named the script read alone as its check's weakest
   point. The structure printed names each workflow's modules and their
   files.

   The alternatives lose:

   - **Every question and every call written into the step's own script.**
     The experiment's would stand five times.
   - **The scripts run by the check.** That is check 4's.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: Why a run's change was found wrong is a need of its own
   :id: DEC_WRONG_TURN_IS_A_NEED_TYPE
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :statement: Agconflo's requirements metamodel shall hold why a development workflow's change was found wrong as a need of type wrong_turn naming the change's issue, which a decision or a rule may rest on as on evidence.

   Where a test or the review shows the change itself to be wrong, the
   run ends, and the board has it write down why first. The maintainer, on
   2026-12-18: "it'd make more sense to then document what exactly went
   wrong somewhere (probably in it's own pr as a new type of evidence
   node), so that the next implementation can avoid the same error"; and,
   of the need type being the agent's to design, "yes, you design this
   pls."

   A ``wrong_turn`` says in its ``observation`` what was wrong with the
   change, on what day it was seen, and whose issue it was for, in the
   field a pull request names its issues by. Its body holds the causes the
   run named, those its own records support each with the place that shows
   it, and the others. Whoever plans the next change of the issue finds it
   by that issue (``RULE_PLAN_PAST_THE_WRONG_TURNS``), and a decision taken
   because of it names it in ``supported_by``.

   The alternatives lose:

   - **An evidence with a fifth kind.** The kind of an evidence says how to
     obtain it again (``DEC_EVIDENCE_SAYS_HOW_OBTAINED``); this was measured
     as any evidence is, and what sets it apart is what it is about. An
     evidence names no issue, so nobody would find it by the one they work
     on.
   - **A flaw.** A ``flaw`` is a defect of a workflow, open until it is
     fixed; this is a defect of one change that was never merged, and
     nothing closes it.
   - **A comment on the issue.** No query reaches it, and no decision can
     rest on it.
   - **A field saying where it went wrong**: in the reading, the plan, an
     edit. The causes say so in words, there may be several, and nothing
     yet reads them by place.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

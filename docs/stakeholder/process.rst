==================
Agconflo on itself
==================

Goals about Agconflo's relationship with its own development. The first two
pull against each other on purpose: the first is what makes the second worth
stating. The third is about where the reasons for its code are kept, the
fourth about where an agent working on it looks first, and the fifth about
what decides what its engine is given next. The rest are about the knowledge
an agent working on Agconflo works from: where it is kept, how one step of
work finds what it needs and nothing else, what decides the shape of the
metamodel it is recorded in, how small a step of a development workflow is,
and that nothing about Agconflo is documented anywhere else.

.. stkh_req:: The process that builds Agconflo runs on Agconflo
   :id: STKH_SELF_HOSTING
   :stakeholder: maintainer
   :statement: Agconflo shall run the development workflows derived from its own process description.

   Derived from, and that is the whole of it. "Use Agconflo to build Agconflo"
   would be satisfied by workflows written out by hand beside the process
   description, and would prove far less: the two would drift, and the
   description would go back to being decoration. The target is that the
   description is the source, which is what makes a process executable rather
   than aspirational.

   The shapes line up for it. A work product is a context, a role is a node type,
   a workflow is a graph, and the role answerable for an output is the node that
   produces it. A role definition naming its exact inputs and outputs is a
   context-wiring specification - this project's core thesis stated in process
   vocabulary rather than in engine vocabulary.

   One constraint follows and is not negotiable: v1 has to be usable before it can
   build itself, so the first pipeline runs from hand-written workflow data over a
   small set of nodes.

.. stkh_req:: Nothing Agconflo ships is privileged
   :id: STKH_NO_PRIVILEGED_TYPES
   :stakeholder: user
   :statement: Agconflo shall give a node type it ships no capability that a user-defined node type lacks.

   Agconflo is a general engine, so other people have to be able to model their
   own domains in it as well as this project models its own. Whatever it ships is
   a default or an example, never a vocabulary the engine knows about.

   The requirement above is exactly what makes this one worth writing down. The
   role, workflow and work-product shapes this project will ship for its own
   pipeline are precisely the ones it would be convenient to teach the engine
   about, and doing so would quietly turn a general engine into one that runs this
   project's process and approximates everyone else's. Self-hosting creates the
   pressure; this refuses it.

.. stkh_req:: The reasons for the code are kept in the graph
   :id: STKH_REASONS_IN_THE_GRAPH
   :stakeholder: maintainer
   :statement: Agconflo shall keep the reasons for its source code, and the relations between that code and its needs, in its requirements graph rather than in the code's comments.

   A reason written in a comment is invisible to every query this project can
   ask. Analysing a decision or a requirement should find all the code shaped by
   it, and a comment naming the decision in prose is found by nobody. The same
   comment also restates what the decision's own body says, so the two drift
   apart the first time either changes.

   What a comment or a docstring says is left to it: what the code does, what
   an item takes and gives back, how it fails. That is the split this goal
   draws - what the code is, in the code; why it is so and what it answers to,
   in the graph - and it is judged case by case rather than by a length.

   When it was written, 3,552 of the source's 19,371 lines were comments, and
   187 of the comments longer than a line named a need in prose
   (``EVD_SOURCE_COMMENTS_COUNTED``).

.. stkh_req:: An agent asks the requirements graph before the files
   :id: STKH_GRAPH_QUERIED_FIRST
   :stakeholder: maintainer
   :statement: Agconflo shall have an agent working on it answer a question its requirements graph can answer by querying that graph before searching the files the graph is built from.

   The graph is where what Agconflo holds about itself meets: every
   requirement, decision and measurement, the links between them, where the
   code meets each requirement, and how each test last ran. A question about
   any of it has one exact answer there, reached by following links. The files
   the graph is built from give the same answer only as text, where a link and
   a mention of an id in prose look alike, and a question across levels is
   joined by hand (``EVD_GRAPH_TELLS_LINK_FROM_MENTION``).

   A question is any about what the graph holds: reading a need, finding the
   needs that say something, and following what joins them.

   An agent working on Agconflo is any of them: one in a chat session beside
   the maintainer, and one that is a node of the development workflows
   Agconflo runs on itself once ``STKH_SELF_HOSTING`` holds. The goal is the
   same for both, so the self-hosted workflows give their agents the graph to
   ask, and not only the files to read.

   Before, and not instead of. What the graph does not hold - the body of a
   function, a file that is not a need - is the files' to answer, and a query
   answering nothing may be wrong rather than right, which the files can show.
   The goal names no tool: which query language and which command are a
   decision's to say, and may change.

   It is separate from ``STKH_REASONS_IN_THE_GRAPH`` because either can hold
   without the other. The reasons for the code can be kept in the graph and
   still be found by searching its files, and an agent can ask a graph that
   holds no reasons.

.. stkh_req:: The engine is given what its own workflows need
   :id: STKH_ENGINE_FROM_WORKFLOW_NEEDS
   :stakeholder: maintainer
   :statement: Agconflo shall give its engine each capability that a development workflow run on it has been shown to need.

   This is what the repository is for, in the maintainer's words of
   2026-12-12: "the whole point is that the engine get built to serve the
   needs of the workflows", and "the point of the bootstrap is to get these
   requirements and to see which features it actually needs and to then
   implement them; and iterate that process until it's as good as it gets.
   That's what this repo is supposed to do and nothing else."

   A development workflow is written the way its work wants to be done. Where
   the engine cannot express that or cannot run it, the gap is a need of the
   workflow, and a need so shown is a requirement of the engine: it is written
   down in terms that hold for any workflow, built, and the workflow is
   rewritten to use it and run again. The maintainer has given his word for
   these requirements once, for all of them: a need a workflow has been shown
   to have does not wait to be asked about.

   What it rules out is designing a workflow around the engine. A script
   beside a workflow doing what its graph should say, a step hiding a choice
   in its code where a branch belongs, a run cut into several where one cannot
   hold it: each stands where a requirement has not been written yet. Such a
   stopgap may keep a workflow running until the engine can do the thing, and
   says of itself that it is one.

   Shown, not supposed. The need is measured on a workflow that was written
   and run - what it could not say, what refused it, what had to be done
   outside the engine - and a capability nobody's workflow has needed is not
   asked for by this goal. A decision resting on no workflow needing something
   is, by the same measure, open to the evidence of one that does.

   Each capability is the engine's, and general. The workflow that showed the
   need is its evidence and its first user; nothing built for it names it, as
   ``STKH_NO_PRIVILEGED_TYPES`` already requires of node types.

   It is separate from ``STKH_SELF_HOSTING`` because either can hold without
   the other. Agconflo could run its development workflows on an engine whose
   capabilities were chosen from a list drawn up beforehand, and an engine
   could be given what workflows need that were never its own.

.. stkh_req:: What an agent needs to work on Agconflo is in its graph
   :id: STKH_KNOWLEDGE_IN_THE_GRAPH
   :stakeholder: maintainer
   :statement: Agconflo shall keep everything an agent needs to work on it in its requirements graph.

   The maintainer's words of 2026-12-12: "really everything important should
   be in the docs graph itself documented. Workflow agents should in the
   future be able to do exactly the same thing you do, so they also need
   access to all the same information", and "the point of the docs ghraph is
   to have a structured information database about the project; so basically
   what's usually in your memories".

   Everything, said twice: "in the future this would need to also
   be different graph objects. *everything*". The rules of work, what a tool
   was measured doing wrong, the reasons for a way of working, the maintainer's
   rulings, and what a chat agent would otherwise keep in its own memory or in
   a notes file beside the work.

   The same for every agent: "The workflow model also doesn't have these
   file, I'd guess? So same information for all is still the goal". An agent
   in a chat beside the maintainer and an agent that is a step of one of
   Agconflo's own workflows work from the same needs, so what one learns the
   other can find.

   What it rules out is knowledge kept anywhere an agent alone would look: an
   agent's memory, an instruction file read at the start of a session, a notes
   file. Of the files that held it before this goal was written: "in
   the end I don't want these files" and "a fixed rule that they should never
   be created again in the future, once everything is migrated", for the
   reason that "these documentations have a habit of growing ridiculously"
   (``EVD_AGENT_FILES_MEASURED``). What stays outside the graph is what has to
   be there before the graph can be asked: how to install the tool that asks
   it.

   It is separate from ``STKH_GRAPH_QUERIED_FIRST`` because either can hold
   without the other. An agent can ask the graph first and still find the
   answer only in a file beside it, and a graph can hold everything while an
   agent reads its files instead.

.. stkh_req:: A step of work finds what it needs and nothing else
   :id: STKH_ONLY_WHAT_A_STEP_NEEDS
   :stakeholder: maintainer
   :statement: Agconflo shall let a query of its requirements graph return the needs one step of work requires without the needs it does not.

   The maintainer's words of 2026-12-12: "the docs should still be split as
   far as possible and be organized in a graph and not just one document or it
   misses the point again and the small model would also always have all the
   info available. Only ever the info needed for each step should be given and
   used", "so that reasonaple cypher queries can find what's needed for
   specific tasks", and "also link stuff and tag it in a reasonable way, other
   than one parent and all children with no extra info".

   This is Agconflo's own thesis turned on its development: a node sees what
   was wired to it and nothing else, and a step of work is given the knowledge
   that step needs and nothing else. A small model in a step of a workflow
   answers better the less it is given that does not bear on its question, and
   a chat agent spends less reading what it does not need.

   Two things follow, and both are what makes a query able to answer. What is
   recorded is split, one fact to a need, so a query can return one without
   its neighbours. And each need says what it applies to and how it relates to
   the others - which activity of work, which tool, which goal it serves, which
   rule it narrows - so a query has something to select on beyond one parent
   and its children.

   It is separate from ``STKH_KNOWLEDGE_IN_THE_GRAPH`` because either can hold
   without the other. Everything could be in the graph as one long need, and
   knowledge kept in files could be split and tagged.

.. stkh_req:: The metamodel is given what the project's knowledge needs
   :id: STKH_METAMODEL_FROM_NEEDS
   :stakeholder: maintainer
   :statement: Agconflo shall give its requirements metamodel each need type, field and link that the knowledge it records has been shown to need.

   The maintainer's words of 2026-12-12: "new stuff is allowed. this is
   technically part of the engine and also needs to conform to the needs of
   the project. so metamodel changes are like engine changes and need to be
   based on the needs, not the otehr way araound. If tehre are already fitting
   ways then that's all the better, but no reason to fit into that if
   extending it would be better".

   The metamodel - the need types, their fields and the links between them -
   is designed from the questions the project's knowledge has to answer, as
   the engine is from what its workflows need. A type, field or link that
   exists is used where it answers as well as a new one would, and never
   because it exists. Knowledge bent into a type made for something else
   answers the queries of that other thing.

   How a change to the metamodel is built is unchanged: each check it adds is
   proved by a fixture that fails without it (``DEC_FIXTURE_PER_RULE``). That
   rule is about how, not whether.

   It is separate from ``STKH_ENGINE_FROM_WORKFLOW_NEEDS`` because either can
   hold without the other: the engine could be given what its workflows need
   while the metamodel stayed fixed, and the reverse.

.. stkh_req:: A development workflow is cut into small steps
   :id: STKH_SMALL_STEPS
   :stakeholder: maintainer
   :statement: Agconflo shall split each of its development workflows into steps that each put one question to a model.

   The maintainer's words of 2026-12-12: "each step in the workflow should be
   as small as possible for the local LLM to only have to do as simple
   decisions and a few per workflow step. e.g. the hypothesis should get
   created in one node and then the list should get split and each hypothesis
   in the review process should get its own follow up and run async and
   theoretically maybe even parallel to the other hypotheses without even
   knowing about the others", and "every node and step should be broken down
   as far as possible, while keep being generic enoguh for the default
   workflow for all tasks [...] This can go as far down as having yes/no
   questions or single sentence answers. The less the model has to output as
   output the more reliable it gets."

   Small in what it answers, not in how long it thinks: "Each step should
   have thinking though, and not too little (more is better, especially since
   at the next step that gets not passed through the context, and only the
   "real" answer is; that's basically the main benefit from arconflo: only
   relevant stuff is in the context at all times)", and of a cap on thinking,
   "some tasks are more complicated than others, so limiting thinking might
   have negative consequences".

   It is separate from ``STKH_ONLY_WHAT_A_STEP_NEEDS``: that goal is about what
   a step is given, this one about what it is asked. A step could be given
   exactly what it needs and still be asked five things at once.

.. stkh_req:: Nothing about Agconflo is documented outside its graph
   :id: STKH_NOTHING_DOCUMENTED_OUTSIDE_THE_GRAPH
   :stakeholder: maintainer
   :statement: Agconflo shall keep no documentation of itself outside its requirements graph.

   The maintainer's words of 2026-12-12: "that nothing should be documented
   outside the graph should also become a core stakeholder requirement". Said
   first of the README, "Maybe no md files should be a general rule in the
   project... Seems like another documentation document to be integrated",
   and then of the explanations in scripts, configuration and comments: "all
   that stuff also shouldn't be there but in the documentation. nothing should
   have any long explanations and those places should instead link to where
   they can actually be found in the docs. nothing should get documented out
   of the graph; though codelinks can be used if they work, as they are part
   of the graph".

   Documentation is anything saying what Agconflo is, how it works, how to
   work on it or why it is as it is: a Markdown file, a section of the README,
   a comment explaining more than what its item is, the reasoning in a
   script's header, a configuration file's comments, the message of a schema
   rule. Outside the graph, each is a second copy that nothing keeps true, or
   the only copy, where no query finds it.

   Not documentation outside the graph: a codelinks marker, which the graph
   reads from the source as a need of its own; a comment saying in a line what
   its item is and naming the need that explains it; and data, such as the
   files a workflow is tested on, which stand in for another project. The one
   place outside is the README: its lines pointing at the graph, and the setup
   of a clone, which installs the tool that asks the graph and so has to be
   readable before it can be asked (``DEC_ONE_LINE_ENTRY``).

   It is separate from ``STKH_KNOWLEDGE_IN_THE_GRAPH`` because either can hold
   without the other: everything an agent needs could be in the graph with
   copies of it elsewhere, and nothing could be elsewhere while the graph
   lacks what an agent needs. And from ``STKH_REASONS_IN_THE_GRAPH``, which
   asks the same of the reasons for the source code alone.

.. stkh_req:: Agconflo is built on the newest versions
   :id: STKH_NEWEST_VERSIONS
   :stakeholder: maintainer
   :statement: Agconflo shall be built on the newest release of each dependency and tool it uses, pinned exactly.

   Stated by the maintainer on 2026-08-14, emphatically and for everything -
   libraries, command-line tools, language editions, toolchains - as the
   agent memory of the time recorded it; the words themselves were not kept.
   A pre-release is preferred where it carries a feature the project
   actually needs, as ubc's did with Cypher. Newest is not unpinned: an exact
   version keeps a build reproducible, and a bump is a commit of its own.

.. stkh_req:: The development workflows learn from each issue
   :id: STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE
   :stakeholder: maintainer
   :statement: Agconflo shall improve each of its development workflows from the issues its project is worked on, one change of the workflow at a time.

   The maintainer's words of 2026-12-12: "I don't want old issues to be fixed
   for benchmarking, but from after we finish this chat, each time an issue is
   worked on the local workflow agent should get the same task and only after
   finishing in the Chat the Chat-Agent [...] should look at the results of
   the Workflow and improve it, kind like reinforcement learning, but instead
   of weights it's the workflow that gets updated. For that I want to also
   make the "learn rate" smaller by collecting the list of issues that the
   Chat-Agent finds, then estimate which is the "worst" one and only fix that;
   the others should be written into a list of issues (tally sheet), but not
   get fixed."

   The tally is there to show over the rounds how often a flaw strikes, and
   how often does not decide alone: "This doesn't mean that the highest tally
   always has to be the "worst" issue (it's subjective (but the Chat Agent
   should decide itself without my input; agconflow should work completely
   autonomous without me compared to EpubTTS)), e.g. a really hard and
   breaking bug could only happen after a few issues, than that one might be
   worst, even if some other issues have 3 tallies."

   An issue is used once, when it is new: a workflow adjusted until it passes
   one old issue has learned that issue. It is separate from
   ``STKH_ENGINE_FROM_WORKFLOW_NEEDS``: that one changes the engine from what a
   workflow lacks, this one the workflow from what its runs got wrong.

.. stkh_req:: An agent finds what it needs installed
   :id: STKH_NOTHING_TO_INSTALL
   :stakeholder: maintainer
   :statement: Agconflo shall have every tool an agent working on it needs installed before the agent's session begins.

   The maintainer's words of 2026-12-13, of a chat agent that ran the
   installer of ``ubc`` as its first step: "everything should always already
   be installed, so that the agents don't have to install anything".

   An agent's steps are for the work it was given. One spent on installing is
   lost to it, can fail where the agent cannot tell why - behind a proxy, with
   no Docker - and costs a small model the context it has least of. Installed
   means ready to run: the tools in ``tools/``, the commit hook in force, and
   where Docker can be reached the images the tests and the development
   workflows run in.

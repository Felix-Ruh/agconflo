============================
Rules of recording knowledge
============================

How an agent writes down what it learns or is told while it works, so that
the next agent - in a chat or in a step of a workflow - finds it in the graph
and nowhere else (``STKH_KNOWLEDGE_IN_THE_GRAPH``), split and linked so that a
step finds what it needs (``STKH_ONLY_WHAT_A_STEP_NEEDS``). The maintainer's
bet of 2026-12-12 is what these rules answer: "I'd bet if I said the same
thing in a new chat it'd just append it to a file again."

.. rule:: What an agent learns goes into the graph
   :id: RULE_LEARNING_GOES_INTO_THE_GRAPH
   :during: ACT_RECORD
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :supported_by: EVD_AGENT_FILES_MEASURED
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall record what it learns about working on Agconflo as needs in the requirements graph.

   What it learns is anything the next agent would otherwise have to find out
   again or be told again: a ruling of the maintainer, a measurement, a trap
   of a tool, a way of working that turned out to matter, a choice and why it
   was made. Written as needs it reaches every agent alike - "same
   information for all is still the goal" - where an agent's own memory or a
   file beside the work reaches only whoever reads that file.

.. rule:: No notes file, agent memory or agent instruction file
   :id: RULE_NO_NOTES_FILE
   :during: ACT_RECORD
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH, STKH_NOTHING_DOCUMENTED_OUTSIDE_THE_GRAPH
   :supported_by: EVD_AGENT_FILES_MEASURED
   :follows: DEC_NO_AGENT_FILES
   :refines: RULE_LEARNING_GOES_INTO_THE_GRAPH
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall keep no notes file, agent memory or agent instruction file about its work on Agconflo.

   The maintainer's words of 2026-12-12, to an agent that had begun a notes
   file to carry the day's rulings across compactions: "just as I'm saying
   this you already record everything into one file *again*. in the future
   this would need to also be different graph objects. *everything*". The
   memory, AGENTS.md, CLAUDE.md and that notes file each grew by being
   appended to (``EVD_AGENT_FILES_MEASURED``), and are gone
   (``DEC_NO_AGENT_FILES``).

   A notes file is any file that outlives the task it was written in and
   holds what was learned or decided: a resume note, a list of findings kept
   up to date, a plan file kept beside the work, a tally sheet. A file a task
   writes and throws away - a script, a probe's output, a draft of a commit
   message - is not one. Claude Code's memory for this project and a file it
   loads at the start of every session are the same thing by other names.

.. rule:: One fact, one need
   :id: RULE_ONE_FACT_ONE_NEED
   :during: ACT_RECORD, ACT_AUTHOR_NEED
   :derived_from: STKH_ONLY_WHAT_A_STEP_NEEDS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall write each fact it records as a need of its own.

   A need holding two rules is returned to a step that needs one of them,
   with the other beside it. A paragraph that says two things is two needs;
   a body holds the reason for its statement, the maintainer's words and what
   it was measured against, and no second obligation.

.. rule:: A fact is recorded as the type it is
   :id: RULE_RECORD_BY_KIND
   :during: ACT_RECORD, ACT_AUTHOR_NEED
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :follows: DEC_RULE_IS_A_NEED_TYPE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall record a goal as a stakeholder requirement, a choice as a decision, a measurement as evidence and a way of working as a rule.

   - A goal the maintainer states - what the project is for, what it must
     never do - is a ``stkh_req`` with ``stakeholder: maintainer``.
   - A choice among alternatives, with why the others lost, is a ``dec``.
   - What was measured, with how and when, is an ``evd``, naming in
     ``concerns`` the tool it was measured on.
   - How an agent is to work is a ``rule``.
   - A need a development workflow was shown to have, which the engine cannot
     meet, is an issue in ``Felix-Ruh/agconflo-issues`` first and then a
     stakeholder requirement built through the V
     (``STKH_ENGINE_FROM_WORKFLOW_NEEDS``); a defect found while working on
     something else is an issue too.

   Where none of these records a fact as well as a new type would, the
   metamodel is extended (``RULE_EXTEND_THE_METAMODEL``).

.. rule:: A recorded need is linked by what it is to others
   :id: RULE_LINK_WHAT_IS_RECORDED
   :during: ACT_RECORD, ACT_AUTHOR_NEED
   :derived_from: STKH_ONLY_WHAT_A_STEP_NEEDS
   :follows: DEC_RULE_LINKS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall link each need it records to the needs it serves, rests on, narrows, overrides, follows, comes after or concerns.

   The maintainer's words of 2026-12-12: "also link stuff and tag it in a
   reasonable way, other than one parent and all children with no extra
   info". A query selects on what joins needs, so a link not written is a
   question no query can answer: which rules guard against this trap, what
   this rule is an exception to, what comes before it.

   A rule names every activity it applies during, not only the first, and
   its audience, authority and check say whom it is for, what it leaves to
   the agent and what holds the agent to it. The metamodel's rules require a
   rule's activity and goal (``DEC_RULE_LINKS``); the rest only a reviewer
   sees.

.. rule:: A ruling is recorded in the maintainer's words, with its date
   :id: RULE_RULING_IN_THE_MAINTAINERS_WORDS
   :during: ACT_RECORD
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :refines: RULE_RECORD_BY_KIND
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall record a ruling of the maintainer with the maintainer's own words and the date it was given.

   A ruling paraphrased is a ruling some agent decided the maintainer meant.
   The words are quoted as written, mistakes of typing included, and taken
   from what the maintainer wrote - the session's transcript - and never from
   a summary of it, which drops and reshapes exactly what a ruling turns on:
   the inventory of 2026-12-12 (``EVD_KNOWLEDGE_INVENTORIED``) put three of
   that day's rulings at the wrong time and gave another in other words.

.. rule:: What is learned is recorded where and when it is learned
   :id: RULE_RECORD_AS_IT_HAPPENS
   :during: ACT_RECORD
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :refines: RULE_LEARNING_GOES_INTO_THE_GRAPH
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall record what it learns in the session it learns it, on the branch of the work it is doing.

   Noted for later is how a notes file starts. A finding goes into the
   commit doing the work it was found in, as a need, and a ruling given in a
   chat is written as its need in that session; a context that is compacted
   or a session that ends loses what was only meant to be written.

.. rule:: The progress of a piece of work lives in its issue and its pull request
   :id: RULE_PROGRESS_IN_THE_ISSUE
   :during: ACT_RECORD, ACT_REPORT
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :refines: RULE_NO_NOTES_FILE
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent shall keep the progress of a piece of work in its issue and its pull request.

   How far a piece of work has got ends when the work does, so it is not
   knowledge to keep; it still has to survive a compaction, and a notes file
   is where it went instead. The issue says where the work stands, the pull
   request's description what was done and checked. The plan and its
   decisions are needs (``RULE_PLAN_IN_ITS_PULL_REQUEST``,
   ``RULE_PLAN_DECISIONS_PROPOSED``): until 2026-12-18 this rule, then
   ``RULE_PLANS_IN_THE_ISSUE``, kept the plan in the issue as well, and the
   maintainer ruled it into the graph (``DEC_PULL_REQUEST_IS_A_NEED_TYPE``).
   What outlives the work - a measurement made on the way, a ruling given
   during it - is a need (``RULE_RECORD_AS_IT_HAPPENS``).

.. rule:: The metamodel is extended where nothing fits
   :id: RULE_EXTEND_THE_METAMODEL
   :during: ACT_RECORD, ACT_CHANGE_METAMODEL
   :derived_from: STKH_METAMODEL_FROM_NEEDS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall extend the requirements metamodel where no type, field or link records a fact as well as a new one would.

   The maintainer's words of 2026-12-12: "no reason to fit into that if
   extending it would be better". A fact bent into a type made for something
   else is returned by the queries for that other thing and missed by the
   queries for itself. An existing type, field or link is used where it
   answers as well, and never only because it exists. The extension is built
   as any change to the metamodel is, each new check with a fixture that
   fails without it.

.. rule:: A date comes from git or the environment
   :id: RULE_DATES_FROM_THE_ENVIRONMENT
   :during: ACT_RECORD, ACT_AUTHOR_NEED
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :supported_by: EVD_DATE_COPIED_FROM_A_NOTE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall take every date it records from git or from the environment it runs in.

   A date handed over by a note, a plan or an earlier session is a claim to
   check, not a fact to copy. A fabricated date is well formed, so no rule
   can catch it, and one propagated through thirteen places here before it
   was found (``EVD_DATE_COPIED_FROM_A_NOTE``). A date later than today is
   evidence that something was invented rather than observed.

.. rule:: The rules of an activity are asked for before it starts
   :id: RULE_ASK_FOR_THE_RULES_OF_THE_ACTIVITY
   :during: ACT_GATHER, ACT_QUERY_GRAPH, ACT_RECORD
   :derived_from: STKH_ONLY_WHAT_A_STEP_NEEDS, STKH_GRAPH_QUERIED_FIRST
   :follows: DEC_ONE_LINE_ENTRY
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent working in a chat shall query the rules of an activity before it starts that activity.

   A chat agent is handed nothing but the line pointing at the graph, so it
   asks for each activity's rules as it reaches the activity - those for
   recording knowledge before it writes anything down. A step of a workflow
   is given its activity's rules by its workflow instead
   (``RULE_STEP_GIVEN_THE_RULES_OF_ITS_ACTIVITY``).

.. rule:: A workflow step is given the rules of its activity
   :id: RULE_STEP_GIVEN_THE_RULES_OF_ITS_ACTIVITY
   :during: ACT_WORKFLOW
   :derived_from: STKH_ONLY_WHAT_A_STEP_NEEDS, STKH_KNOWLEDGE_IN_THE_GRAPH
   :follows: DEC_ONE_LINE_ENTRY
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent writing a development workflow shall give each of its model steps the rules of the step's activity and audience and no others.

   The workflow model reads no file at the start of a session, so what it
   knows of working on Agconflo is what its step is given: "The workflow
   model also doesn't have these file, I'd guess? So same information for all
   is still the goal". It is given the rules a query for its activity and for
   the audiences ``all`` and ``workflow`` returns, and nothing else, as
   ``STKH_ONLY_WHAT_A_STEP_NEEDS`` asks.

.. rule:: No explanation outside the graph
   :id: RULE_NO_EXPLANATION_OUTSIDE_THE_GRAPH
   :during: ACT_RECORD, ACT_IMPLEMENT, ACT_TEST, ACT_CHANGE_METAMODEL, ACT_WORKFLOW
   :derived_from: STKH_NOTHING_DOCUMENTED_OUTSIDE_THE_GRAPH, STKH_REASONS_IN_THE_GRAPH
   :supported_by: EVD_CODELINKS_LANGUAGES
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall leave in a script, a configuration file or a comment no explanation beyond a line saying what its item is and naming the need that explains it.

   The maintainer's words of 2026-12-12: "nothing should have any long
   explanations and those places should instead link to where they can
   actually be found in the docs. nothing should get documented out of the
   graph; though codelinks can be used if they work, as they are part of the
   graph".

   Where the file's language is one codelinks reads (Rust, shell, YAML and
   the others in ``EVD_CODELINKS_LANGUAGES``), the link is a marker, which the
   graph reads as a need of its own. Elsewhere - TOML, JSON, Cypher - it is a
   comment naming the need's id (``EVD_CODELINKS_READS_SHELL_AND_YAML``,
   ``DEC_COMMENT_BLOCKS_AT_MOST_THREE_LINES``). The explanations already
   outside are moved by Felix-Ruh/agconflo-issues#13; until then this rule
   holds for what is newly written.

.. rule:: No Markdown document about Agconflo
   :id: RULE_NO_MARKDOWN_DOCUMENT
   :during: ACT_RECORD, ACT_AUTHOR_NEED, ACT_WORKFLOW
   :derived_from: STKH_NOTHING_DOCUMENTED_OUTSIDE_THE_GRAPH
   :refines: RULE_NO_EXPLANATION_OUTSIDE_THE_GRAPH
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: gate
   :statement: An agent shall write no Markdown file about Agconflo other than the root README.

   The maintainer's words of 2026-12-12, of the README: "Maybe no md files
   should be a general rule in the project... Seems like another
   documentation document to be integrated". The root README keeps the
   maintainer's disclaimer, a paragraph saying what Agconflo is, the lines
   pointing at the graph, the setup of a clone, which installs the tool that
   asks the graph, and the licence (``DEC_ONE_LINE_ENTRY``); a workflow's
   README, a notes file and an agent instruction file are documents this
   rules out. The files a workflow is tested on are data standing in for
   another project, and a task text or a fixture project's README among them
   is about that project: under ``workflows/*/fixtures/``, the one place
   ``scripts/markdown-files.sh`` lets a Markdown file be, beside the README.
   The commit hook and CI run it.

.. rule:: A choice the graph does not record with its evidence is open to change
   :id: RULE_UNRECORDED_CHOICE_IS_OPEN
   :during: ACT_PLAN, ACT_IMPLEMENT, ACT_WORKFLOW
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :supported_by: EVD_CALL_LIMIT_RECORDED_NOWHERE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall treat a value or choice that no decision of the graph records with its evidence as open to change.

   The maintainer's words of 2026-12-13, asked whether the issue workflow's
   limit of 30 model calls could go: "like, which decision led to this and
   what's its evidence. that's exactly the stuff that needs to be recorded in
   the graph. if it isn't, then there isn't evidence and it can be changed".
   None did (``EVD_CALL_LIMIT_RECORDED_NOWHERE``), and the limit had ended
   working steps in two runs. A value in code, a script, a manifest or a profile
   is held to nothing until a decision gives its reason; one that has a
   decision changes as ``RULE_DECISION_SUPERSEDED_ON_EVIDENCE`` says.

.. rule:: A value an agent sets is recorded as a decision with its evidence
   :id: RULE_VALUE_RECORDED_AS_A_DECISION
   :during: ACT_IMPLEMENT, ACT_WORKFLOW, ACT_RECORD
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :refines: RULE_RECORD_BY_KIND
   :supported_by: EVD_CALL_LIMIT_RECORDED_NOWHERE
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When it sets a limit or a default or another value held in code or a script or a configuration, An agent shall record it as a decision with the evidence it rests on.

   The other half of ``RULE_UNRECORDED_CHOICE_IS_OPEN``, from the same
   words: what is not recorded has no evidence. A limit set without one is
   the case measured: 30 model calls, chosen when the issue workflow was
   written, reasoned nowhere, and ending its steps since. A value with no
   evidence yet is recorded as such, so that the next agent knows it is open.

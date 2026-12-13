========================
Rules of starting a task
========================

The first page an agent reads: what it does first with any task, each rule
with the query or command that does it (``ACT_START``). The line every agent
starts with names the query that lists them (``DEC_ONE_LINE_ENTRY``).

.. rule:: A task starts from the graph, not the files
   :id: RULE_START_FROM_THE_GRAPH
   :during: ACT_START
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :refines: RULE_GRAPH_BEFORE_THE_FILES
   :supported_by: EVD_DSH_AGENT_EXPLORED_BEFORE_THE_GRAPH
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When it starts a task, An agent shall find what the task needs in the requirements graph first, with the queries these rules show, and open a file only for what the graph cannot answer.

   An agent given a task with the line in its context listed, read and
   searched files for 18 calls before it asked the graph anything
   (``EVD_DSH_AGENT_EXPLORED_BEFORE_THE_GRAPH``). The files the graph is built
   from are read only to edit them (``RULE_GRAPH_FILES_READ_ONLY_TO_EDIT``),
   and a hook refuses a search of them.

.. rule:: The rules of an activity are asked for by its id
   :id: RULE_START_RULES_OF_THE_ACTIVITY
   :during: ACT_START
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :refines: RULE_ASK_FOR_THE_RULES_OF_THE_ACTIVITY
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When it starts an activity, An agent shall ask the graph for its rules, as MATCH (r:rule)-[:during]->(a:activity {id: "ACT_PLAN"}) RETURN r.id, r.statement asks for those of planning.

   ``MATCH (a:activity) RETURN a.id, a.title`` lists the activities. A rule's
   reasons are its ``content``: ``RETURN r.id, r.content`` for one rule.

.. rule:: What the graph says about a thing is found by its text
   :id: RULE_START_SEARCH_THE_TEXT
   :during: ACT_START
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :refines: RULE_SEARCH_TEXT_WITH_CONTAINS
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When it needs what the graph holds about a thing, An agent shall search the needs' text for it, as MATCH (n) WHERE n.title CONTAINS "issue workflow" OR n.content CONTAINS "issue workflow" RETURN n.id, n.type, n.title.

   ``n.docname`` says which document holds a need, for the one edit that
   needs the file. An empty answer is believed only after a query that
   should answer has answered (``RULE_CONTROL_BEFORE_AN_EMPTY_ANSWER``).

.. rule:: An issue named by its number is read from the issues repository
   :id: RULE_START_ISSUE_FROM_ITS_REPOSITORY
   :during: ACT_START
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_ISSUES_IN_THE_PRIVATE_REPOSITORY
   :supported_by: EVD_DSH_AGENT_EXPLORED_BEFORE_THE_GRAPH
   :concerns: TOOL_GH
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When a task names an issue by its number, An agent shall read it from the private issues repository, as gh issue view 2 -R Felix-Ruh/agconflo-issues reads issue 2, and never from the code's repository.

   The code's repository, Felix-Ruh/agconflo, numbers its pull requests from
   1 as well: its "2" is a pull request merged in August 2026, which an agent
   looking there for issue 2 fetched
   (``EVD_DSH_AGENT_EXPLORED_BEFORE_THE_GRAPH``). The issues repository is
   private, so its pages cannot be fetched without ``gh``.

.. rule:: A development workflow named by a task is found as a need
   :id: RULE_START_WORKFLOW_FROM_ITS_NEED
   :during: ACT_START
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :concerns: WORKFLOW_ISSUE
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When a task names a development workflow, An agent shall find it with MATCH (w:workflow) RETURN w.id, w.title, w.path and read how it is run in that need's content.

   A task asking for an issue to be fixed by a workflow means the issue
   workflow, ``WORKFLOW_ISSUE``; the other, ``WORKFLOW_RECORD_GOALS``, records
   goals. A workflow's need says how it is prepared and run, and its flaws
   and stopgaps name it in ``concerns``.

.. rule:: How to record what is learned is asked for first
   :id: RULE_START_KNOW_HOW_TO_RECORD
   :during: ACT_START
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :refines: RULE_LEARNING_GOES_INTO_THE_GRAPH
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When it starts a task, An agent shall ask how what it learns is recorded, as MATCH (r:rule)-[:during]->(a:activity {id: "ACT_RECORD"}) RETURN r.id, r.statement.

   A ruling of the maintainer, a measurement or a way of working goes into
   the graph as it happens, never into a notes file; writing it down
   elsewhere is the mistake an agent makes without being told
   (``DEC_ONE_LINE_ENTRY``).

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

.. rule:: A task in a chat goes through every activity of the flow
   :id: RULE_START_THROUGH_EVERY_ACTIVITY
   :during: ACT_START
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_START_FROM_THE_GRAPH
   :ears_pattern: event
   :audience: chat
   :authority: do
   :checked: review
   :statement: When it starts a task, An agent working in a chat shall take the task through every activity in the order of their after links, as MATCH (a:activity)-[:after]->(b:activity) RETURN a.id, b.id lists them, however small the task.

   The maintainer, on 2026-12-18, once a review of PR #148 by hypotheses of
   every kind had run only after its merge: "you also should hold at least
   to that top level of the flow"; and: "be sure (maybe you already did
   before compaction) that it's made clear in the entry of the graph, that
   even chat agents should uphold to the high level flow of the graph. (or
   maybe som node linked to it, as it's not really relevant to agents in
   the workflow, which might also read it)". The flow runs from starting,
   setting up and gathering through planning, writing needs, implementing,
   testing and reviewing to committing and reporting, and each activity's
   rules say how
   (``RULE_START_RULES_OF_THE_ACTIVITY``): a plan's uncertain details
   settled by experiment, tests of every kind, a review by hypotheses
   checked by running, the change's own defects fixed before its merge
   (``RULE_OWN_FINDINGS_FIXED_BEFORE_THE_MERGE``). A workflow's step is one
   activity and is given that activity's rules alone
   (``RULE_STEP_GIVEN_THE_RULES_OF_ITS_ACTIVITY``), so this rule is a
   chat's.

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

.. rule:: An issue's plans and decisions are found under its pull requests
   :id: RULE_START_PLAN_FROM_ITS_PULL_REQUEST
   :during: ACT_START, ACT_RESUME
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :after: RULE_START_ISSUE_FROM_ITS_REPOSITORY
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When a task names an issue, An agent shall find the plans of its pull requests in the graph, as MATCH (p:pull_request) WHERE p.issues CONTAINS "issues#44" RETURN p.id, p.title, p.content finds issue 44's.

   The decisions of one of them, proposed or taken, are ``MATCH
   (d:dec)-[:decided_in]->(p:pull_request {id: "PR_132"}) RETURN d.id,
   d.dec_status, d.statement`` (``DEC_PULL_REQUEST_IS_A_NEED_TYPE``). A
   plan written before 2026-12-18 is on the issue.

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

   A task asking for an issue to be fixed by a workflow means
   ``WORKFLOW_AGCONFLO``; the others the query lists are those it took the
   place of, which it names in ``replaces``
   (``DEC_REPLACED_WORKFLOW_KEPT_AS_A_NEED``), and none of them can be run.
   A workflow's need says how it is prepared and run, and its flaws and
   stopgaps name it in ``concerns``.

.. rule:: What a workflow cannot do yet is asked before it is used
   :id: RULE_START_WHAT_A_WORKFLOW_CANNOT_DO
   :during: ACT_START
   :derived_from: STKH_GRAPH_QUERIED_FIRST
   :after: RULE_START_WORKFLOW_FROM_ITS_NEED
   :supported_by: EVD_AGENT_DESIGNED_AROUND_A_STOPGAP
   :concerns: WORKFLOW_ISSUE
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When a task is to be done by a development workflow, An agent shall ask what that workflow cannot do yet, as MATCH (s:stopgap)-[:concerns]->(w:workflow {id: "WORKFLOW_AGCONFLO"}) RETURN s.title, s.content asks of the Agconflo workflow.

   A stopgap that rules the task out is not designed around
   (``RULE_NO_DESIGN_AROUND_THE_ENGINE``): its ``removed_by`` names the issue
   that lifts it, which is the work to do first, or to ask the maintainer
   about. One said the issue workflow could not yet work on agconflo itself,
   until Felix-Ruh/agconflo-issues#7 lifted it, and an agent that did not ask
   spent 44 calls designing a way round it
   (``EVD_AGENT_DESIGNED_AROUND_A_STOPGAP``).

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

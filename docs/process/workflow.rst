==========================================
Rules of working on a development workflow
==========================================

What working on Agconflo's own development workflows is for, and what it
asks of an agent: the engine is given what they are shown to need
(``STKH_ENGINE_FROM_WORKFLOW_NEEDS``), and that loop is all the repository
does.

.. rule:: A limit of the engine is written down as a need
   :id: RULE_ENGINE_LIMIT_IS_A_FINDING
   :during: ACT_WORKFLOW
   :derived_from: STKH_ENGINE_FROM_WORKFLOW_NEEDS
   :concerns: TOOL_GH
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When a workflow cannot be written or run the way its work wants, An agent shall file what the workflow needs as an issue, in terms that hold for any workflow, with what was measured.

   A loop that cannot sit where it belongs, a choice that has to hide in a
   script, a list that cannot be split, anything a shell script around
   ``agconflo`` has to do. The issue goes to the private issues repository
   (``RULE_ISSUES_IN_THE_PRIVATE_REPOSITORY``) and is built through the V as a
   need a workflow showed (``RULE_WORKFLOW_NEED_IS_A_GOAL``).

.. rule:: No workflow is designed around the engine
   :id: RULE_NO_DESIGN_AROUND_THE_ENGINE
   :during: ACT_WORKFLOW, ACT_PLAN
   :derived_from: STKH_ENGINE_FROM_WORKFLOW_NEEDS
   :refines: RULE_ENGINE_LIMIT_IS_A_FINDING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall design no workflow around a limit of the engine.

   The maintainer's words of 2026-12-12: "the whole point is that the engine
   get built to serve the needs of the workflows". A limit of the engine is a
   finding, never a constraint.

.. rule:: A stopgap says that it is one
   :id: RULE_STOPGAP_SAYS_SO
   :during: ACT_WORKFLOW
   :derived_from: STKH_ENGINE_FROM_WORKFLOW_NEEDS
   :excepts: RULE_NO_DESIGN_AROUND_THE_ENGINE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall name a workaround keeping a workflow running as a stopgap where it stands and in its issue, with what removes it.

   It goes when what removes it is built.

.. rule:: Nothing in the engine knows a workflow
   :id: RULE_ENGINE_KNOWS_NO_WORKFLOW
   :during: ACT_WORKFLOW, ACT_IMPLEMENT
   :derived_from: STKH_ENGINE_FROM_WORKFLOW_NEEDS, STKH_NO_PRIVILEGED_TYPES
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall build into the engine no capability that names a workflow.

   What is built is the general capability; the workflow that showed the need
   is its evidence and its first user.

.. rule:: Issues are kept in the private issues repository
   :id: RULE_ISSUES_IN_THE_PRIVATE_REPOSITORY
   :during: ACT_GATHER, ACT_PLAN, ACT_WORKFLOW
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_ISSUES_IN_A_PRIVATE_REPOSITORY
   :concerns: TOOL_GH
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall look up and file Agconflo's issues in the repository Felix-Ruh/agconflo-issues.

   ``gh issue list -R Felix-Ruh/agconflo-issues``. A step of a workflow files
   none: what it finds is in its run, for a chat agent to file.

.. rule:: A pull request names the issue it settles
   :id: RULE_PULL_REQUEST_CLOSES_ITS_ISSUE
   :during: ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_ISSUES_IN_A_PRIVATE_REPOSITORY
   :concerns: TOOL_GH
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent working in a chat shall name the issue a pull request settles as Closes Felix-Ruh/agconflo-issues#N in its description.

   A pull request that is one of several for an issue says ``Part of`` instead.

.. rule:: Whoever merges checks that the issue closed
   :id: RULE_MERGER_CHECKS_THE_ISSUE_CLOSED
   :during: ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_ISSUES_IN_A_PRIVATE_REPOSITORY
   :after: RULE_PULL_REQUEST_CLOSES_ITS_ISSUE
   :concerns: TOOL_GH
   :ears_pattern: event
   :audience: chat
   :authority: do
   :checked: review
   :statement: When a pull request naming an issue it closes is merged, An agent shall check that the issue is closed.

   Closing across two repositories was seen to work on 2026-12-12, when #88
   closed Felix-Ruh/agconflo-issues#9; the check is what notices the day it
   does not.

.. rule:: A model step asks one small question
   :id: RULE_STEP_ASKS_ONE_SMALL_QUESTION
   :during: ACT_WORKFLOW
   :derived_from: STKH_SMALL_STEPS
   :follows: DEC_ONE_QUESTION_PER_MODEL_STEP
   :supported_by: EVD_SMALL_STEPS_ON_THE_LOCAL_MODEL
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent writing a development workflow shall give each model step one question whose answer is a yes or no, a sentence or a short list where it can be.

   A list is made in one step and each item handled in a step of its own that
   knows nothing of the others. The less a step writes, the more reliably it
   answers in form.

.. rule:: A model step's thinking is not capped
   :id: RULE_NO_CAP_ON_THINKING
   :during: ACT_WORKFLOW
   :derived_from: STKH_SMALL_STEPS
   :supported_by: EVD_A_STEP_THOUGHT_TEN_MINUTES
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent writing a development workflow shall set no limit on how long a model step thinks.

   The maintainer's words of 2026-12-12: "some tasks are more complicated
   than others, so limiting thinking might have negative consequences". A
   step that thinks too long is asked too wide a question, and the answer is
   a narrower question. A guard against a call that never ends is another
   thing, far above what any step needs (Felix-Ruh/agconflo-issues#10).

.. rule:: How a workflow is written is looked up in the graph
   :id: RULE_USAGE_FROM_THE_GRAPH
   :during: ACT_WORKFLOW
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :follows: DEC_USAGE_IS_A_NEED_TYPE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent writing or running a workflow shall take how each of its documents, scripts and commands is written from the usage needs of the graph.

   ``MATCH (u:usage) RETURN u.written_in, u.id, u.title ORDER BY
   u.written_in, u.id`` lists them by where each is written; ``RETURN
   u.content`` of one gives its example, and ``MATCH (u:usage {id:
   "..."})-[:specified_by]->(r) RETURN r.id, r.statement`` what the engine
   does with it.

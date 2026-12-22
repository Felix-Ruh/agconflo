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
   none itself. A run of the issue workflow on an issue files what it
   confirms and does not put right through a wired step, after searching
   for it there (``DEC_ISSUE_WORKFLOW_FILES_WHAT_IT_LEAVES``); what any
   other run finds is in its report, for a chat agent to file.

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

.. rule:: A workflow's work is split into as many generic steps as it can be modelled in
   :id: RULE_WORK_SPLIT_INTO_MODELLED_STEPS
   :during: ACT_WORKFLOW, ACT_PLAN
   :derived_from: STKH_SMALL_STEPS
   :refines: RULE_STEP_ASKS_ONE_SMALL_QUESTION
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent writing a development workflow shall split its work into as many generic steps as the work's structure can be modelled in.

   The maintainer's words of 2026-12-18, approving the plans of ``PR_135``
   and ``PR_136``: "Again for the workflow stage later, all these things
   should be broken down into as many steps as somehow possible, while
   keeping it generic; but as you see, alsmost every step is usually don in
   some structured way that can be modeled." Earlier the same day, on the
   kinds of test the issue workflow misses: "similar gaps probably exist
   because the workflow still isn't as broken down as it could be."

.. rule:: The unified issue workflow's steps are planned with the maintainer over its graph
   :id: RULE_UNIFIED_WORKFLOW_PLANNED_TOGETHER
   :during: ACT_WORKFLOW, ACT_PLAN
   :derived_from: STKH_SMALL_STEPS
   :concerns: WORKFLOW_ISSUE
   :ears_pattern: event
   :audience: chat
   :authority: do
   :checked: review
   :statement: When it plans the one workflow replacing the issue workflow's chained stages, An agent working in a chat shall render its graph of steps for the maintainer and settle with the maintainer which steps split further.

   The maintainer's words of 2026-12-18: "When making the unified workflow
   we should do a planning session together where you render the exact
   graph and I make more proposals which parst can be split further, and
   you can also make suggestions. But thats for later". The workflow it
   plans is ``WORKFLOW_AGCONFLO``, whose steps were settled so on its board;
   the agent brings its own proposals to split as well.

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

.. rule:: A tool is granted a copy, never the checkout
   :id: RULE_GRANT_NO_CHECKOUT
   :during: ACT_WORKFLOW
   :derived_from: STKH_TOOLS_CONFINED
   :supported_by: EVD_TOOLS_LIVE_RUN
   :concerns: TOOL_GIT, TOOL_DOCKER
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall grant a tool's writable folder a copy of the repository made for the run, never the checkout it works in.

   Inside a writable grant a tool may change anything, mistakes included,
   as ``STKH_TOOLS_CONFINED`` allows. In a copy ``git diff`` shows every
   change and removing the copy discards them; ``EVD_TOOLS_LIVE_RUN`` read a
   run's changes that way from a granted worktree.

.. rule:: A tool running ubc is granted a clone whose origin is on GitHub
   :id: RULE_UBC_TOOL_GETS_A_CLONE
   :during: ACT_WORKFLOW
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_GRANT_NO_CHECKOUT
   :supported_by: EVD_UBC_REFUSES_A_WORKTREE, EVD_UBC_NO_GRANT_IN_A_WORKTREE, EVD_UBC_NO_GRANT_FOR_A_LOCAL_ORIGIN
   :concerns: TOOL_UBC, TOOL_GIT
   :ears_pattern: optional
   :audience: all
   :authority: do
   :checked: review
   :statement: Where a tool runs ubc, An agent shall grant it a clone whose origin is the repository on GitHub rather than a worktree.

   ubc grants its licence neither in a worktree, mounted or not, nor in a
   clone whose ``origin`` is a local path, and a gate that cannot run skips
   itself. ``git clone`` of a local clone names that clone as ``origin``, so
   ``git -C ../work remote set-url origin
   https://github.com/Felix-Ruh/agconflo.git`` follows it.

.. rule:: What a root step left is searched for setuid files
   :id: RULE_SETUID_AFTER_A_ROOT_STEP
   :during: ACT_WORKFLOW
   :derived_from: STKH_TOOLS_CONFINED
   :follows: DEC_STEP_USER_ROOT_INCLUDED
   :supported_by: EVD_ROOT_STEP_WITHOUT_CAPABILITIES, EVD_GIT_BLIND_TO_SETUID
   :concerns: TOOL_DOCKER, TOOL_GIT
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: review
   :statement: When a tool has run as root in a writable folder, An agent shall list the files there whose setuid bit is set before using what the tool left.

   A root step can set the bit on a file it writes, which on the host is then
   a program running as root for whoever may run it, and ``git diff`` does
   not show it. ``find ../work -perm -4000`` does.

.. rule:: What every call of a prompt shares comes first
   :id: RULE_PROMPT_SHARED_PART_FIRST
   :during: ACT_WORKFLOW
   :derived_from: STKH_PROMPT_CACHE_REUSED
   :supported_by: EVD_REPEATED_PREFIX_SERVED_FROM_CACHE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent writing a workflow's script shall put the part of a prompt that every call of it shares before the part that changes.

   What calls share from their first byte is what a provider caching by
   itself reuses across them. Marking where a prompt's shared part ends, for
   a cache that needs marks, is left undone
   (``DEC_CACHE_MARKED_BEFORE_A_CONTINUATION``).

.. rule:: A model cached only when marked is named through its provider's adapter
   :id: RULE_MARKED_CACHE_THROUGH_ITS_ADAPTER
   :during: ACT_WORKFLOW
   :derived_from: STKH_PROMPT_CACHE_REUSED
   :follows: DEC_CACHE_MARKS_THROUGH_GENAI
   :supported_by: EVD_GENAI_CACHE_MARKS_BY_ADAPTER
   :concerns: TOOL_GENAI
   :ears_pattern: optional
   :audience: all
   :authority: do
   :checked: review
   :statement: Where a role is played by a model whose provider caches only what a request marks, An agent shall name the model through that provider's own adapter.

   ``anthropic::claude-...`` rather than the same model through OpenRouter,
   where ``genai`` drops the marks and the model runs uncached.
   ``DEC_CACHE_MARKED_BEFORE_A_CONTINUATION`` lists what each provider is
   given.

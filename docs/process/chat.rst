===================================
Rules of an agent working in a chat
===================================

What applies to an agent working beside the maintainer in a chat, Claude Code
above all, and to no step of a workflow: resuming after its context was
compacted, speaking with the maintainer, and its shell.

.. rule:: A compacted context is rebuilt from the repository first
   :id: RULE_RESUME_FROM_THE_REPOSITORY_FIRST
   :during: ACT_RESUME
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :ears_pattern: event
   :audience: chat
   :authority: do
   :checked: review
   :statement: When its context has been compacted, An agent working in a chat shall rebuild it from the requirements graph and the files of its next task first, then the repository's state, then the session's transcript.

   A compaction summary is one agent's lossy account of a session, written
   under pressure: a pointer, never the record. Reading the transcript first
   inherits the previous agent's framing, its mistakes included. The state is
   ``git status``, ``git log --oneline -5`` and
   ``git rev-list --left-right --count origin/main...main``.

   The maintainer settled the order on 2026-12-12, when the instructions for
   every project still asked for the transcript first: "the local one is
   better and the global one should actually also be in that order". Both
   now read the repository first and the transcript last.

.. rule:: A transcript is read with claude-history where it is installed
   :id: RULE_TRANSCRIPT_WITH_CLAUDE_HISTORY
   :during: ACT_RESUME
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :after: RULE_RESUME_FROM_THE_REPOSITORY_FIRST
   :concerns: TOOL_CLAUDE_CODE
   :ears_pattern: optional
   :audience: chat
   :authority: do
   :checked: review
   :statement: Where the claude-history command is installed, An agent working in a chat shall read a session's transcript with it.

   ``claude-history --current --user -o <scratchpad>/user.md`` gives every
   human message in full, read whole; ``claude-history --current --tails -o
   <scratchpad>/tails.md`` the assistant's last words per response, read from
   the end; ``--turn N -d`` one turn in detail where a message points at it.
   The transcript is ``~/.claude/projects/<project-slug>/<session-uuid>.jsonl``,
   the session's id in ``CLAUDE_CODE_SESSION_ID``.

.. rule:: A transcript is extracted by what each row is
   :id: RULE_TRANSCRIPT_EXTRACTED_BY_ITS_SHAPE
   :during: ACT_RESUME
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :supported_by: EVD_TRANSCRIPT_SHAPE
   :refines: RULE_TRANSCRIPT_WITH_CLAUDE_HISTORY
   :concerns: TOOL_CLAUDE_CODE
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent working in a chat shall extract a transcript by content block, keeping messages typed during a turn and answers to questions, and skipping other tool results, the summary, subagent rows and repeated rows.

   For when claude-history is not there. Everything goes to the scratchpad,
   read selectively: every human message in full, as an index to the rest,
   and the agent's own prose for the last few turns. ``PYTHONIOENCODING=utf-8``
   when extracting with Python.

.. rule:: The transcript's extent is reported
   :id: RULE_TRANSCRIPT_EXTENT_REPORTED
   :during: ACT_RESUME, ACT_REPORT
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :after: RULE_TRANSCRIPT_EXTRACTED_BY_ITS_SHAPE
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent working in a chat shall report how far back a transcript it read goes and whether it is complete, and correct what the repository asserts that the transcript contradicts.

.. rule:: What the maintainer must act on is in the final message
   :id: RULE_ACTION_IN_THE_FINAL_MESSAGE
   :during: ACT_REPORT
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent working in a chat shall put anything the maintainer has to act on in its final message or in a question.

   Text written between tool calls is not read.

.. rule:: The question tool is for what is the maintainer's
   :id: RULE_QUESTION_TOOL_FOR_THE_MAINTAINERS_DECISIONS
   :during: ACT_PLAN, ACT_REPORT
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_DECIDE_WHAT_CAN_BE_MEASURED
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent working in a chat shall use the question tool only for what is the maintainer's to decide.

   Merging, a value only the maintainer has, a confirmation to click, a
   preference the repository does not record. A choice the files, a query or
   an experiment can settle is the agent's to settle and report.

.. rule:: No background poller unless the maintainer asks
   :id: RULE_NO_BACKGROUND_POLLER
   :during: ACT_TEST, ACT_WORKFLOW, ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :concerns: TOOL_CLAUDE_CODE
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: never
   :checked: review
   :statement: An agent working in a chat shall start no background poller or scheduled wake-up to wait on something long unless the maintainer asks for one.

   It hands the wait over, says what to look for, and stops. On 2026-12-12
   the maintainer asked for one, a watch on a workflow run re-armed every 45
   minutes until the run ended, which this rule allows at the maintainer's
   word and at no one else's.

.. rule:: A wake-up is set once, while something the agent started still runs
   :id: RULE_ONE_WAKE_UP_WHILE_SOMETHING_RUNS
   :during: ACT_TEST, ACT_WORKFLOW, ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :excepts: RULE_NO_BACKGROUND_POLLER
   :concerns: TOOL_CLAUDE_CODE
   :ears_pattern: event
   :audience: chat
   :authority: do
   :checked: review
   :statement: When it ends a turn while something it started still runs, An agent working in a chat shall set one wake-up that fires once, to keep its cache warm.

   The maintainer's words of 2026-12-18, replacing the recurring watch of
   45 minutes asked for the day before: "delete that watch, and only set
   yourself a watch one time if something is still running and you end your
   turn. then set it again manually if it wakes you. then it's always just
   running when there is actually a reason to keep the cache warm". Woken
   while the thing still runs, the agent ends its turn again and so sets
   the next; nothing recurring is set, and nothing is set while nothing
   runs.

.. rule:: The table closing a turn names what runs and when the agent is woken
   :id: RULE_TABLE_NAMES_WHAT_RUNS
   :during: ACT_REPORT
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_ONE_WAKE_UP_WHILE_SOMETHING_RUNS
   :concerns: TOOL_CLAUDE_CODE
   :ears_pattern: event
   :audience: chat
   :authority: do
   :checked: review
   :statement: When it ends a turn while something it started still runs, An agent working in a chat shall name in the table closing its message what runs and when its wake-up fires.

   The maintainer's words of 2026-12-18, of the table of the issues, their
   state, next step and estimate that closes the agent's turns: "also add to
   the eta table when some measurement is currently running in the
   bnackground andyou'll get waked yourself". The row of the work the
   running thing belongs to says what runs and the wake-up's time.

.. rule:: A long command's cost is weighed first
   :id: RULE_WEIGH_A_LONG_COMMAND
   :during: ACT_TEST, ACT_GATHER, ACT_WORKFLOW
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall weigh the cost of a long or expensive command before running it.

   Long commands get interrupted, and what an interruption loses is spent.

.. rule:: Exit 126 is a block by policy
   :id: RULE_EXIT_126_IS_POLICY
   :during: ACT_SETUP, ACT_TEST
   :derived_from: STKH_SELF_HOSTING
   :supported_by: EVD_BLOCKED_BINARY_LOOKS_INSTALLED
   :ears_pattern: unwanted
   :audience: all
   :authority: ask
   :checked: review
   :statement: If a binary exits with status 126, then An agent shall treat it as blocked by policy and ask rather than work around the block.

   ``[ -x ]`` reports a blocked binary as executable, so a binary is probed by
   running it.

.. rule:: Multi-line text reaches the shell through a file
   :id: RULE_NO_MULTILINE_SHELL_TEXT
   :during: ACT_COMMIT, ACT_IMPLEMENT, ACT_TEST, ACT_RECORD
   :derived_from: STKH_SELF_HOSTING
   :supported_by: EVD_HEREDOC_FAILED
   :concerns: TOOL_SH, TOOL_CLAUDE_CODE
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: never
   :checked: review
   :statement: An agent working in a chat shall pass no multi-line text to a shell command inline, as a heredoc, a here-string or a multi-line python -c.

   The text is written to a file in the scratchpad with the editor's own tool
   and the file handed to the shell: ``git commit -F <file>``, ``python
   <file>``. Broken on 2026-12-12 by the agent writing this rule, which ran
   several multi-line ``python3 -c`` edits; they worked on Linux, and the
   rule holds all the same.

.. rule:: Throwaway work stays outside the repository
   :id: RULE_SCRATCH_OUTSIDE_THE_REPOSITORY
   :during: ACT_GATHER, ACT_TEST, ACT_IMPLEMENT
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall keep throwaway scripts, probes and scratch clones outside the repository.

.. rule:: Independent tool calls go together
   :id: RULE_INDEPENDENT_CALLS_TOGETHER
   :during: ACT_GATHER, ACT_QUERY_GRAPH
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent working in a chat shall make tool calls that do not depend on each other together in one message.

.. rule:: A version is looked up, never recalled
   :id: RULE_LOOK_UP_VERSIONS
   :during: ACT_SETUP, ACT_IMPLEMENT, ACT_PLAN
   :derived_from: STKH_NEWEST_VERSIONS
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall look up the version of a dependency or tool it names, never state one from memory, and pin it exactly.

.. rule:: Subagents run on Opus or Sonnet, and few
   :id: RULE_SUBAGENTS_ON_OPUS_OR_SONNET
   :during: ACT_GATHER, ACT_PLAN, ACT_REVIEW
   :derived_from: STKH_SELF_HOSTING
   :concerns: TOOL_CLAUDE_CODE
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent working in a chat shall start a subagent only on Opus or Sonnet, chosen by how hard its task is, and only where it is worth what it costs.

   The maintainer's words of 2026-12-12: "you can't use fable subagents, only
   opus or sonnet depending on how difficult the task is", and "prpbably try
   avoiding subagents for this task, ... as they are indirectly more
   expensive anyway (since they all have to regain the context from
   scratch)". A subagent left without a model inherits the session's; its
   long work is written to a file as it goes, so a stop loses nothing.

.. rule:: What the session-start hook installed is used, not installed again
   :id: RULE_USE_WHAT_IS_INSTALLED
   :during: ACT_START, ACT_SETUP
   :derived_from: STKH_NOTHING_TO_INSTALL
   :follows: DEC_EVERY_SESSION_PROVISIONED
   :supported_by: EVD_AGENT_RAN_AN_INSTALLER_NEEDLESSLY
   :concerns: TOOL_UBC, TOOL_NEXTEST, TOOL_DOCKER
   :ears_pattern: event
   :audience: chat
   :authority: do
   :checked: review
   :statement: When the session-start hook reports a tool installed, An agent working in a chat shall use the tool without running its installer.

   The hook's last line names what it installed and what it could not; the
   README's line still says how ``ubc`` is installed, for a person setting up
   a clone. What the hook could not install is the maintainer's to hear about,
   not the agent's to install. A clone an agent makes for its work is set up
   as the README says (``RULE_WORK_IN_A_CLONE``): the hook provisions the
   session's checkout.

.. rule:: In a dsh session, what a container writes goes under /tmp
   :id: RULE_DSH_CONTAINERS_WRITE_UNDER_TMP
   :during: ACT_TEST, ACT_WORKFLOW
   :derived_from: STKH_SELF_HOSTING
   :supported_by: EVD_DSH_DOCKER_CONFINED
   :concerns: TOOL_DSH, TOOL_DOCKER
   :ears_pattern: state
   :audience: chat
   :authority: do
   :checked: review
   :statement: While working in a dsh session, An agent working in a chat shall give a folder a container is to write, a development workflow's run folder among them, a path under /tmp.

   Docker in a dsh session sees the projects' folder read-only and dsh's
   ``/tmp`` at the same path (``EVD_DSH_DOCKER_CONFINED``), so no container
   can write a run folder in the checkout, and one under ``/tmp`` works:
   ``sh workflows/issue/fixtures/try.sh wrap /tmp/try-wrap``. The tests need
   nothing: their folders are made under ``/tmp`` already, and what they mount
   from the checkout they only read; all 440 passed with the build output in
   the checkout.

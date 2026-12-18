=================================
Evidence on how knowledge is kept
=================================

Measurements behind ``decisions/knowledge``: how much knowledge an agent
working on Agconflo kept outside the graph, what of it the repository already
held, and whether the metamodel takes the types and links that hold it.

.. evd:: The agent files measured on the day they were ruled out
   :id: EVD_AGENT_FILES_MEASURED
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: The project's agent memory held 22 files of 322568 bytes, AGENTS.md had grown from 275 lines at its first commit to 582 over 13 commits, and one day's session notes reached 30223 bytes.

   Measured on 2026-12-12, the day the maintainer ruled these files out
   (``STKH_KNOWLEDGE_IN_THE_GRAPH``). The memory is the folder Claude Code keeps
   for this project outside the repository, an index and 21 notes, its size
   the sum of their bytes. AGENTS.md's history is ``git log -- AGENTS.md``:
   13 commits since it was added on 2026-09-17, and 275 lines in the commit
   that added it. CLAUDE.md had grown from 81 lines, added the same day, to
   120 over 6 commits. The session notes were one file written by a chat
   agent through one working day, last at 20:57, to carry rulings,
   measurements and plans across compactions of its context.

   Each was a document an agent read whole, and each grew by being appended
   to: the notes file to about 30 KB in a day, AGENTS.md to more than twice
   its first length, CLAUDE.md by half.

.. evd:: What the agent files held, fact by fact
   :id: EVD_KNOWLEDGE_INVENTORIED
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: An inventory of the agent memory, AGENTS.md, CLAUDE.md and one day's session notes found 769 facts: 362 already in the repository, 263 to move into it, 72 obsolete, 44 stale, 14 private and 14 undecided.

   One agent went through every file of the memory, AGENTS.md, CLAUDE.md and
   the session notes of 2026-12-12, cut each into single facts and looked each
   one up in the graph and the files of the repository, with two more agents
   taking the two largest notes on the same brief.

   Of the 263 facts to move, 143 came from AGENTS.md and CLAUDE.md, 25 of them
   applying to an agent in a chat alone; 102 from the memory, most of them
   measurements of ``ubc`` that only ever lived there; and 18 from the session
   notes. The 14 private facts are about the maintainer or the maintainer's machine and stay
   out of a public repository.

   The facts to move asked ten kinds of question of whoever reads them, and
   the metamodel's design answers to these: which rules apply to the activity
   an agent is in; which apply to an agent in a chat, which to a step of a
   workflow, which to both; when a rule applies; what an agent may decide
   alone, must ask about, or must never do; what a tool does wrong; why a rule
   exists - its goal, its measurement, its decision; whether a rule narrows or
   makes an exception to another; in what order the steps of a procedure come;
   what a machine checks and what only a reader can; and everything about one
   tool.

   The inventory also found ten places where the sources contradicted each
   other or the repository, among them AGENTS.md naming a model server this
   machine no longer runs and a workflow of the repository reading AGENTS.md
   for its rules.

.. evd:: New need types and links are queryable at once
   :id: EVD_NEW_TYPES_QUERYABLE
   :evd_kind: prototype
   :observed_on: 2026-12-12
   :observation: Need types rule, activity and tool and links during, after, refines and concerns added to ubproject.toml were queried as labels and relationships at once, an after chain followed by a variable-length path, ubc check clean.

   Tried with ubc 0.35.0 in a clone of the repository: the three types and
   four links declared in ``docs/ubproject.toml`` with an enum field
   ``audience``, a document of five needs using them listed in the toctree,
   then ``ubc check --deny warning`` and six queries, and everything reverted.

   - ``MATCH (r:rule)-[:during]->(a:activity)`` with a filter on the
     activity's id returned both rules applying during it, each with its
     ``audience``.
   - A rule's ``supported_by`` evidence and its ``concerns`` tool were joined
     in one query.
   - ``MATCH p = (r:rule)-[:after*1..8]->(s)`` returned the chain of two
     rules as a list of ids: a link named ``after`` is not taken for a keyword.
   - ``after`` between two activities, ``refines`` between two rules,
     ``audience IN [...]`` and a pattern predicate ``NOT (r)-[:supported_by]->()``
     each returned the one row expected.

   No schema rule selected on the new types. The rules selecting on a field
   ran on the probe's statements - the grammar of the ubiquitous pattern among
   them - and passed; what the check showed beyond that is that the
   declarations load and the project stays valid.

.. evd:: A date copied from a note reached a queryable field
   :id: EVD_DATE_COPIED_FROM_A_NOTE
   :evd_kind: measurement
   :observed_on: 2026-08-18
   :observation: Four claims and nine fixture values were dated 2026-08-20, two days after the commits making them, one of them a measurement's observed_on, and the field's date pattern accepted every one.

   Found and corrected in ``665a17e`` on 2026-08-18. Two sessions had written
   a whole phase's work under a date that came from a note rather than from
   git or the clock, and the date spread by being copied: into
   ``EVD_FORMATTER_RST_ONLY``'s ``observed_on``, a queryable claim that a
   measurement was taken in the future, into the commit hook, the self-test
   driver and the installer, and into nine fixture values.

   Nothing in the toolchain could have caught it. A fabricated date is well
   formed, so the field's pattern accepts it, and a gate comparing an
   observation's date with its decision's would have passed too, since the
   invented date was later than the decision. Only a comparison with the
   world outside the notes finds it.

.. evd:: The languages codelinks reads markers from
   :id: EVD_CODELINKS_LANGUAGES
   :evd_kind: vendor_doc
   :observed_on: 2026-12-12
   :concerns: TOOL_UBC
   :observation: ubc 0.35.0 lists C++, Python, Rust, C#, YAML, Go and Bash or POSIX shell as the languages codelinks extracts markers from, and TOML, JSON and Cypher are not among them.

   Read from the pinned binary's own description of its configuration, under
   "Supported programming languages for code links extraction", where
   ``comment_type`` in a codelinks project's ``source_discover`` takes one of
   them. Only Rust has been tried here (``DEC_IMPL_FROM_MARKERS``); a marker in
   a shell script or in ``ci.yml`` is untried, and whether one of the listed
   comment styles reads a TOML or Cypher file is unmeasured.

.. evd:: A pull request reviewed commit by commit left what it replaced in force
   :id: EVD_REVIEWED_COMMITS_MISSED_THE_WHOLE
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :observation: Pull request 72 superseded four decisions and left five others in force describing what it replaced, and its README said a refused run was told which node and why, which the command line never printed.

   Found after #72 was merged on 2026-10-04, each of its commits having been
   reviewed on its own, and named in #74, which added the review of a whole
   pull request before it is handed over. No single commit showed either
   defect: the stale decisions were untouched by any commit, and the README's
   claim was true of the library the commit tested.

.. evd:: A review report stopped reporting what it was for
   :id: EVD_REPORT_HID_A_REQUIREMENT_BEHIND_A_RULE
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: Once a rule derived from the same goal, the single-child report stopped listing the goal's only requirement, and it listed a rule as an only child; its fixture failed both ways before the fix.

   Found in the review of #91's metamodel commit, which no test of the new
   types could have shown: they asserted what the change added. The report
   counted every need joined by ``derived_from`` as a child, and the new
   rules use that link.

.. evd:: The protection of main as GitHub holds it
   :id: EVD_MAIN_PROTECTION_READ
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :concerns: TOOL_GH
   :observation: GitHub's protection of main requires the rust and docs checks on an up-to-date branch, signed commits, linear history and resolved conversations, applies to admins, blocks force-pushes and deletion, and requires 0 approvals.

   Read with ``gh api repos/Felix-Ruh/agconflo/branches/main/protection``,
   and required signatures from its own endpoint,
   ``.../protection/required_signatures``, which the protection object does
   not include. ``.github/workflows/ci.yml`` has no ``pull_request`` trigger.

.. evd:: What a session's transcript holds, and where
   :id: EVD_TRANSCRIPT_SHAPE
   :evd_kind: measurement
   :observed_on: 2026-09-17
   :concerns: TOOL_CLAUDE_CODE
   :observation: A session's transcript held prose and tool calls in one assistant row, tool results as user rows, messages typed during a turn as attachment rows, and whole stretches of rows twice.

   Measured while reading transcripts back after compactions, and written
   into CLAUDE.md in ``286f42f``. A message typed while a turn runs is
   ``type: "attachment"`` with ``attachment.type == "queued_command"``, its
   text under ``attachment.prompt`` and ``attachment.origin.kind ==
   "human"``, surfaced again beside several tool results under one
   ``source_uuid``; about half of everything said arrived that way. A row
   carrying ``toolUseResult`` is a tool result, the answers to the question
   tool among them; ``isCompactSummary`` marks the summary and
   ``isSidechain`` a subagent's traffic, whose report is in its own log under
   ``subagents/``. Repeated stretches carry the same ``uuid``.

.. evd:: Multi-line text in a shell command failed before it ran
   :id: EVD_HEREDOC_FAILED
   :evd_kind: measurement
   :observed_on: 2026-10-04
   :concerns: TOOL_CLAUDE_CODE, TOOL_SH
   :observation: In one session every Bash heredoc carrying a commit message, a script or an rst section failed with unexpected EOF before anything ran, and a quoted backslash-n in python -c arrived as a real newline.

   Written into CLAUDE.md in ``f878ace``, on the Windows machine of the day,
   where a PowerShell here-string also mangled a commit's subject. On the
   Linux machine on 2026-12-12 multi-line ``python3 -c`` commands ran as
   written; the rule against them stands, since writing the text to a file
   first costs nothing on either.

.. evd:: A binary blocked by policy looks installed
   :id: EVD_BLOCKED_BINARY_LOOKS_INSTALLED
   :evd_kind: measurement
   :observed_on: 2026-08-16
   :observation: Under AppLocker on Windows a script in the project's folder was blocked while the same script under the user's Temp folder ran, and a blocked binary passed [ -x ] and failed with exit status 126 when run.

   Confirmed by the maintainer the same day. The machine has run Kubuntu
   since 2026-12, with no such policy; the trap returns with Windows.

.. evd:: How Claude Code's memory and session-start hook behave
   :id: EVD_CLAUDE_CODE_MEMORY_AND_HOOK
   :evd_kind: vendor_doc
   :observed_on: 2026-12-12
   :concerns: TOOL_CLAUDE_CODE
   :observation: Claude Code's documentation says autoMemoryEnabled false in a project's settings turns its memory off, a session-start hook's output enters the session up to 10000 characters, and AGENTS.md is read only without a CLAUDE.md.

   Read in its pages on memory and on hooks on 2026-12-12. The setting may
   also be given as ``CLAUDE_CODE_DISABLE_AUTO_MEMORY=1``, and a hook may hand
   its text as ``additionalContext``; the hook runs again when a session is
   resumed. With neither CLAUDE.md nor AGENTS.md, a session is given no text
   of the project's but what a hook prints (``DEC_ONE_LINE_ENTRY``).

.. evd:: dsh runs the repository's hooks through its bridge and a dispatcher
   :id: EVD_DSH_RUNS_THE_REPOSITORYS_HOOKS
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :concerns: TOOL_DSH
   :observation: In dsh 0.2.2-rc.5 on the local model, the session-start hook's line reached the model before its first request, grep of docs/ was refused, and an agent asked about the activities ran the two queries the line names.

   Before: a dsh chat in the repository on 2026-12-13, given "Use the new
   workflow to fix issue 2", looked into ``docs/`` with ``ls``, ``grep -rn``
   and the read tool for eight steps and never ran ``ubc``. dsh loads AGENTS.md and
   CLAUDE.md, and the repository has neither (``DEC_NO_AGENT_FILES``).

   dsh's bridge, ``@deepseek-ai/dsh-hooks-claude-code`` of dsh's version, runs
   Claude Code command hooks, but reads one hook file for the whole dsh
   process, names a tool as dsh does (``bash``, ``grep``, ``read``) and takes
   a hook's context only as JSON ``additionalContext``, where the session-start
   hook prints plain text. A dispatcher on the development machine, the
   bridge's one hook file, closes the three for a repository it lists: it
   reads the session's repository's ``.claude/settings.json``, renames the
   tools as Claude Code names them and turns plain SessionStart output into
   ``additionalContext``. dsh waits for the hook before it takes the first
   prompt: one made to sleep 8 s delayed the prompt, and its line still came
   first. The line arrives as a message of its own just before the user's
   first; asked without a tool to quote any project context, the model once
   answered that there was none, and quoted the line when the question left
   out the system prompt and the time.

   dsh does not run the hook again after a compaction, where Claude Code
   does, so the line survives one only if the compaction keeps it: the
   development machine's compaction plugin carries a hook's context over, and
   with it the model quoted the line after one. Measured in throwaway dsh
   containers driven over dsh's web API with Qwen4 35B A3B, each in a fresh
   clone; the agent's queries ran in one whose origin was the repository on
   GitHub (``RULE_UBC_TOOL_GETS_A_CLONE``), with github.com resolving
   (``EVD_UBC_RESOLVES_GITHUB_ITSELF``).

.. evd:: An agent ran an installer for a tool that was installed
   :id: EVD_AGENT_RAN_AN_INSTALLER_NEEDLESSLY
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :concerns: TOOL_DSH, TOOL_UBC
   :observation: In a dsh session on the local model, in a clone holding ubc in tools/, the agent's first command was sh scripts/get-ubc.sh, which answered that ubc was installed already.

   The session of ``EVD_DSH_RUNS_THE_REPOSITORYS_HOOKS`` that asked which
   activities the project defines. The README's line, all it was told, said
   then to query "once ``sh scripts/get-ubc.sh`` has installed ``ubc``", and
   nothing told the agent that had happened. The step cost little because
   the script leaves a right binary alone; where one is missing it would have
   downloaded it from inside the session.

.. evd:: An agent explored the files before the graph, and looked for an issue in the wrong repository
   :id: EVD_DSH_AGENT_EXPLORED_BEFORE_THE_GRAPH
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :concerns: TOOL_DSH, TOOL_GH
   :observation: Given "Use the new workflow to fix issue 2" with the line and the hook's installed line in its context, a dsh agent made 18 calls listing, reading and searching files before its first query, and looked issue 2 up in the code's repository.

   Read from the session's log; the local model, Qwen4 35B A3B, thinking at
   its default. The line then named two queries, the rules of recording and
   the list of activities, and the agent ran both as its 19th and 20th
   calls, which answered nothing about issues. Before them it had listed the
   repository's folders with ``ls`` and ``find``, looked at git's remotes and
   ``.claude/settings.json``, read the issue workflow's need and two documents
   of evidence with the read tool, and been refused a ``sed`` and a ``cat`` of
   ``docs/``. A ``grep`` it found ``Felix-Ruh/agconflo-issues#2`` with was let
   through by the hook (``EVD_GRAPH_FILES_HOOK_SPLIT_A_QUOTED_PATTERN``); it
   still ran ``gh issue view 2 --repo Felix-Ruh/agconflo``, unauthenticated
   then, and fetched that repository's "issue" 2, a pull request, before the
   issues repository's page, which answered 404 as private. The maintainer
   stopped it there.

.. evd:: Given the line with the issues repository and the start query, an agent began with both
   :id: EVD_START_PAGE_FOLLOWED
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :concerns: TOOL_DSH, TOOL_GH
   :observation: Given the task of EVD_DSH_AGENT_EXPLORED_BEFORE_THE_GRAPH with the new line, a dsh agent's first call read issue 2 from the issues repository and its fifth asked for the rules of starting a task.

   A fresh dsh session in a clone at the branch's head, on the same model
   with thinking at its default, its ``gh`` reading with a read-only token.
   After the start rules it found the issue workflow with
   ``MATCH (w:workflow)``, asked for the rules of recording, and read the
   workflow's need from the graph; between them it listed folders and read
   the README and ``run.sh``, none of the graph's documents. Stopped after 12
   calls, before it changed anything.

.. evd:: An agent designed around a stopgap it had not asked for
   :id: EVD_AGENT_DESIGNED_AROUND_A_STOPGAP
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :concerns: TOOL_DSH, WORKFLOW_ISSUE
   :observation: Asked to fix issue 2 with the issue workflow, a dsh agent spent 44 calls on a profile for agconflo, its gate leaving out the tests that need Docker, and never found the stopgap saying the workflow cannot yet work on agconflo.

   The session of the live dsh after ``EVD_START_PAGE_FOLLOWED``, started and
   stopped by the maintainer. ``run.sh`` needs a profile, and none exists
   for agconflo: ``STOPGAP_NO_PROFILE_FOR_AGCONFLO``, removed by
   Felix-Ruh/agconflo-issues#7, whose content reads "The workflow cannot yet
   work on agconflo, whose commit gate a tool step cannot run". The agent
   searched the needs' ``content`` twice for "profile", which only that
   stopgap's title holds, and never asked for the stopgaps naming the
   workflow; its reasoning then weighed which tests to leave out of the gate
   and what the notes could say without ``ubc``, which the tool image lacks.

.. evd:: What provisioning a session costs
   :id: EVD_SESSION_PROVISIONING_MEASURED
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :concerns: TOOL_CLAUDE_CODE, TOOL_DOCKER
   :observation: With everything installed, the session-start hook of DEC_EVERY_SESSION_PROVISIONED ran in 184 ms on the development machine; preparing the issue workflow from Docker's and cargo's caches added 0.6 s.

   Timed as a session runs it, in a clone at the branch's head, twice in a
   row: the second run prepared nothing. Each failure path was run too: with
   ``DOCKER_HOST`` naming a port nothing listens on, the last line named
   Docker as not installed and the rest as installed; with the stamp beside
   the image's id changed, the issue workflow was prepared again; started
   from outside the repository with no ``CLAUDE_PROJECT_DIR``, the hook found
   the repository from its own place.

.. evd:: What the README's section on running a workflow held that the graph did not
   :id: EVD_README_USAGE_MEASURED
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: Of the 47 keys, options and script functions the README's 262-line section on running a workflow showed, 46 were named in the graph; none of its 11 examples was, and no need held a code block.

   Measured at ``b05d11f`` by looking each name up as literal text in the
   needs under ``docs/``; ``model_calls`` was the one missing, written there
   as "model calls". What the section said the engine does was the component
   requirements' and decisions' already. What it held alone was how a thing
   is written: the manifest, the model mapping, the grants file, a router's
   and a loop's documents and the command lines, each as an example. Two
   decisions, ``DEC_CACHE_MARKS_THROUGH_GENAI`` and
   ``DEC_STEP_USER_ROOT_INCLUDED``, and the opening of the tools decisions
   named the README as where a person is told what to do.

.. evd:: A fresh session given a ruling recorded it in the graph and nowhere else
   :id: EVD_FRESH_SESSION_RECORDED_A_RULING
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :concerns: TOOL_CLAUDE_CODE
   :observation: A fresh Claude Code session on Opus in a clean clone of 6b60f46, given one ruling and nothing else, asked the rules of recording first and committed one rule on a branch, changing one file and writing no memory or Markdown file.

   The acceptance test of the migration (Felix-Ruh/agconflo-issues#12), and
   the maintainer's bet it tested: "I'd bet if I said the same thing in a new
   chat it'd just append it to a file again". Run headless as ``claude -p``
   in a clone whose push URL was disabled, with ``git push`` and ``gh``
   refused to it. The ruling, a limit on a commit subject's length, was a
   probe written for the test, not one the maintainer gave, and what it
   recorded stayed in that clone.

   The session-start hook's line was in its context. Its second call asked
   the graph for the rules of ``ACT_RECORD``, then those of six more
   activities, committing and writing a need among them. It wrote a ``rule``
   in ``docs/process/commit.rst``: during
   ``ACT_COMMIT``, refining the rule on a subject's wording, concerning git,
   with the ruling in its words and the date from ``date``. It committed on a
   branch of its own through the whole commit hook, 440 tests included, in
   29 turns and 4 min 17 s. No folder of memory appeared for the clone.

.. evd:: How much explanation stood in comments outside the graph
   :id: EVD_EXPLANATIONS_IN_COMMENTS_COUNTED
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: On main at 0b5bbf3, comment blocks of over two lines held 1596 lines in the files other than Rust and the needs' documents, and 1768 lines in 375 blocks in Rust; docs/schemas.json held 15100 characters of message.

   Counted by a scratch script over the tracked files, a block being a run of
   lines starting with the file's comment mark, in 79 files holding any:
   ``docs/ubproject.toml`` held 425 such lines, the commit hook 239 and
   ``ci.yml`` 135. Of the Rust blocks 307 had three to five lines, 52 six to
   twelve and 16 more. 50 of the 81 schema messages ran over 120 characters.
   Over three lines, the limit
   ``DEC_COMMENT_BLOCKS_AT_MOST_THREE_LINES`` set, ``scripts/comment-length.sh``
   counted 301 blocks.

.. evd:: codelinks reads a marker in a shell script and in YAML
   :id: EVD_CODELINKS_READS_SHELL_AND_YAML
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :concerns: TOOL_UBC
   :observation: With comment_type bash and yaml and include globs of **/*.sh and **/*.yml, ubc 0.35.0 made trace needs with their code_url and follows link of markers in a script and in ci.yml; the commit hook, which has no extension, gave none.

   Measured in a scratch clone at ``0b5bbf3``, a codelinks project each and a
   ``src-trace`` directive each, with a ``# @`` marker shaped as the Rust ones
   are. An include naming a file, ``impact.sh`` or ``pre-commit``, found
   nothing, and nor did ``**/pre-commit``; ``shell`` is no ``comment_type``,
   ``bash`` is. So the commit hook names its needs by id, as TOML, JSON,
   Cypher and Lua do.

.. evd:: An agent told to ask the graph searched its files more than it asked
   :id: EVD_CHAT_AGENT_SEARCHED_THE_FILES
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :concerns: TOOL_CLAUDE_CODE, TOOL_UBC
   :observation: Over 434 tool calls of one chat session, an agent asked ubc 47 queries and looked into the needs' rst files 67 times by grep, sed, awk, reads and scripts, most for answers a query gives.

   The maintainer's bet of 2026-12-13: "even if I didn't watch I'd bet my
   money that you did use a normal file lookup instead, cause that's what
   LLMs are trained to do, even if instructed explicitly otherwise".
   Counted by a script over the session's transcript, from its compaction at
   23:03 on 2026-12-12: 50 shell calls of ``grep``, ``sed`` or ``awk`` over
   the needs' documents, 13 reads of them and 4 scripts parsing them. Reads
   made to edit were among them and legitimate; the rest asked whether a
   fact was in the graph, where a need was, or whether ids existed. The
   agent had not asked for the rules of ``ACT_QUERY_GRAPH``, where
   ``RULE_GRAPH_BEFORE_THE_FILES`` and ``RULE_SEARCH_TEXT_WITH_CONTAINS``
   stand, both held by review alone.

.. evd:: A PreToolUse hook refuses a call by exiting 2
   :id: EVD_CLAUDE_CODE_PRETOOLUSE_REFUSES
   :evd_kind: vendor_doc
   :observed_on: 2026-12-13
   :concerns: TOOL_CLAUDE_CODE
   :observation: Claude Code's documentation says a PreToolUse hook is given the call as JSON on standard input, tool_name and tool_input among it, and that exiting 2 refuses the call with standard error as the reason.

   Read in its pages on hooks on 2026-12-13. A hook's ``matcher`` names the
   tools it is run for, ``Bash|Grep`` matching either; a Bash call's command
   is ``tool_input.command``. Exiting 0 leaves the call to the usual
   permissions, and another status is a notice that refuses nothing.

.. evd:: The graph-files hook matched the word docs, not the graph's folder
   :id: EVD_GRAPH_FILES_HOOK_MATCHED_THE_WORD
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :concerns: TOOL_CLAUDE_CODE
   :observation: At 2e1d005 the graph-files hook refused a search of any path with a docs folder in it, outside the repository too, and let through a read of the graph's documents made from inside docs/, by a cd or by the session's directory.

   A chat agent working in the repository was refused
   ``grep -rli ... dsh/docs/*.md``, the documentation of an installed tool
   (Felix-Ruh/agconflo-issues#15). Run over the 37 calls of the self-test
   that replaced it, by a scratch script placing each version in a folder of
   its own, the hook got 8 wrong: it refused 5 calls outside the
   repository's ``docs/`` - a relative path with a folder before ``docs``, a
   search after ``cd`` elsewhere, an absolute path elsewhere, a Grep there
   and a Grep for ``rst`` files there - and allowed 3 inside it:
   ``cd docs && cat index.rst``, and a read and a Grep with the call's
   ``cwd`` in ``docs/``. Placed in a folder whose path held a blank and an
   ``&``, it got 10 wrong, since it split a command at that ``&``. It took
   13 to 22 ms a call, and the hook replacing it 17 to 18.

.. evd:: The graph-files hook split a quoted pattern and knew only its own checkout
   :id: EVD_GRAPH_FILES_HOOK_SPLIT_A_QUOTED_PATTERN
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :concerns: TOOL_CLAUDE_CODE, TOOL_DSH
   :observation: At d391d75 the graph-files hook let through a grep of docs/ whose double-quoted pattern held a |, and any look into the graph of another checkout of the repository.

   A dsh session's agent ran ``grep -rn "issue 2\|issue #2\|issues/2\|issues#2"
   --include="*.rst" ... docs/ README.md workflows/`` and was not refused
   (Felix-Ruh/agconflo-issues#18): the hook cut the command at every ``|``
   before it looked at quotes, and the part naming ``docs/`` no longer held
   ``grep``. The hook before #103 cut the same way. And since #103 a path
   counted only in the checkout the hook belongs to, so an agent in a session
   started in one checkout, working in a clone of its own as
   ``RULE_WORK_IN_A_CLONE`` asks, could search the clone's graph freely: a
   ``grep -c`` of a clone's ``docs/evidence/knowledge.rst`` passed in the
   session that found this. Over the 47 calls of the self-test that replaced
   it, it got 7 wrong: the two quoted patterns, four looks into another
   checkout's graph, and a quoted pattern merely naming ``docs/`` refused.
   Each of 16 single weakenings of its replacement, run from a folder whose
   path held a blank and an ``&``, failed the cases that cover it.

.. evd:: The graph-files hook let searches from above through and refused an exclusion of docs
   :id: EVD_GRAPH_FILES_HOOK_HOLES_REMEASURED
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :concerns: TOOL_CLAUDE_CODE
   :observation: At 152538c the graph-files hook let 8 reads of the graph through, recursive searches from the root, xargs and find -exec, and refused 4 calls reading none of it, an exclusion of docs among them.

   Each call handed to the hook as it receives it, from the root of a clone
   of 152538c. Let through, though they read the graph's documents:
   ``grep -rn "MODEL_LOG" -I .``, ``grep -rn MODEL_LOG`` with no path, ``rg
   MODEL_LOG``, ``rg MODEL_LOG .``, ``ag MODEL_LOG``, ``git grep -n
   MODEL_LOG``, ``git diff --name-only | xargs grep -ln MODEL_LOG`` and
   ``find . -name '*.rst' -exec grep -l MODEL_LOG {} +``. Refused, though they
   read none: ``grep -rn MODEL_LOG --exclude-dir=docs .``, its ``docs`` taken
   from after the ``=`` as a path; ``grep -rn "docs" .claude/settings.json``;
   ``grep -n x docs/schemas.json`` and ``python3 -c '...' docs/schemas.json``.
   ``jq '.' docs/schemas.json`` and ``wc -c docs/schemas.json`` passed, ``jq``
   and ``wc`` being no tool the hook knows. Controls: ``grep -rn "MODEL_LOG"
   docs`` refused, ``grep -rn MODEL_LOG crates`` passed.

.. evd:: The issue workflow's limit of 30 model calls was recorded nowhere
   :id: EVD_CALL_LIMIT_RECORDED_NOWHERE
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: No decision of the graph chose the issue workflow's model_calls = 30, nor evidence supported it; the commit adding it gave no reason, and the only needs naming it record the steps it ended.

   Asked by the maintainer which decision led to the limit and what its
   evidence was. Queried by the text of decisions, evidence and rules: the
   engine's limit has its decision, ``DEC_MODEL_CALLS_COUNTED``, resting on
   a measured runaway against a provider paid per call
   (``EVD_MODEL_CALLS_UNLIMITED``), and keeps a default of one
   (``DEC_EVERY_TURN_COUNTED``). The 30 four of the issue workflow's stages
   raise it to came with the commit adding the workflow, #89, whose message
   names no model call limit; ``EVD_FIRST_FULL_RUN`` and
   ``FLAW_CALL_LIMIT_ENDS_WORKING_STEPS`` record the four steps it ended,
   and ``EVD_AGCONFLO_RUN_ENDED_AT_THE_CALL_LIMIT`` a run it ended in its
   first stage. The workflow runs on a local model, whose calls cost only
   time (``DEC_WORKFLOWS_ON_THE_LOCAL_MODEL``).

.. evd:: The issue workflow's budgets were recorded nowhere
   :id: EVD_BUDGET_RECORDED_NOWHERE
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: No decision of the graph chose the budgets of 120, 80, 40, 20 and 4 activations the issue workflow's stages give, nor evidence supported them; the commit adding them gave no reason.

   Asked of the graph by the text of every need after the run on Agconflo
   ended at a stage's budget (``EVD_AGCONFLO_RUN_ENDED_AT_THE_BUDGET``): the
   engine's budget has its decision, ``DEC_BUDGET_COUNTS_ACTIVATIONS``,
   resting on a runaway loop through a model spending money, and every
   manifest had to give one (``CREQ_PROJECT_REFUSES_MISSING_KEYS``). The
   stages' numbers came with the commit adding the workflow, #89, whose
   message names no budget, and no later commit changed them.

.. evd:: Every decision on main was traced to the pull request that first put it there
   :id: EVD_DECISIONS_TRACED_TO_PULL_REQUESTS
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: All 385 decisions on main traced by the first commit on its first-parent line adding their id to the merge commit of one of 74 pull requests; 47 were dated more than a day before it merged.

   Traced on main at b1deb75 with ``git log --first-parent --reverse -S
   ":id: <id>" -- docs``, the first commit taken, and each commit matched to
   a pull request by the merge commit ``gh pr list --state merged`` gives,
   not by its subject: #2's merge commit names no number. 128 pull requests
   had been merged; 74 of them first put a decision on main, #80 the most,
   23.

   The 47 dated before their pull request merged all came in seven: #2 (9),
   #11 (7), #71 (13), #93 (5), #94 (1), #96 (2) and #100 (10). #2, #93,
   #94, #96 and #100 moved knowledge into the graph from the agent's memory
   and instruction files, the README and the configuration's comments,
   keeping the dates the
   decisions had; #11 and #71 dated some of the decisions they recorded by
   an earlier day. For these the pull request recorded the decision rather
   than made it.

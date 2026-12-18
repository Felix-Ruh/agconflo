===============================
Decisions about how work is run
===============================

Choices about how Agconflo's development is run, with the alternatives they
were taken over.

.. dec:: Issues are kept in a private repository
   :id: DEC_ISSUES_IN_A_PRIVATE_REPOSITORY
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_92
   :concerns: TOOL_GH
   :statement: Agconflo's development shall keep its issues in a private repository of their own, Felix-Ruh/agconflo-issues.

   The maintainer's words of 2026-12-12: "issues on GitHub are public and the
   repo is open source (needs to be for the licensing). can the issues still
   be made private?", and then "for issues pls a separate repo that's
   private, so "private companion repository"".

   An issue takes its repository's visibility, and the code's repository is
   public from its first commit. A private repository holding only the issues
   keeps their text private, and a pull request in the public one still
   closes one by naming it. Issue files kept outside any repository were the
   alternative, and lose the tracker: no state, no link from the pull request
   that settles one.

.. dec:: The repository is public from its first commit
   :id: DEC_PUBLIC_FROM_THE_FIRST_COMMIT
   :dec_status: accepted
   :decided_on: 2026-08-14
   :decided_in: PR_93
   :concerns: TOOL_UBC, TOOL_GIT
   :statement: Agconflo's repository shall be public and open source from its first commit, under MIT or Apache-2.0 at the user's option.

   ubCode, which ``ubc`` is, is free for open-source projects, and the
   requirements toolchain rests on it. There is no private phase: everything
   in any commit, removed later or not, is visible to anyone for good, which
   is why no secret and no personal data is ever committed. The dual licence
   is the Rust ecosystem's: Apache-2.0 adds a patent grant MIT lacks, and MIT
   keeps the compatibility with GPLv2 that Apache-2.0 alone breaks.

.. dec:: main is protected, the owner included
   :id: DEC_MAIN_IS_PROTECTED
   :dec_status: accepted
   :decided_on: 2026-08-17
   :decided_in: PR_93
   :concerns: TOOL_GH, TOOL_GIT
   :statement: Agconflo's main branch shall take every change through a pull request whose required checks passed, with no bypass for the repository's owner.

   A gate the only contributor can step around is not a gate, so a direct
   push to main is refused. Both CI jobs pass on a branch up to date with
   main, commits are signed, history stays linear - a merge by squash or
   rebase, never a merge commit - and force-pushes and deletion are blocked.

   Zero approving reviews, because GitHub allows nobody to approve their own
   pull request, and on a repository with one contributor any other count
   would leave main unmergeable for good; it becomes one the day there is a
   second. The required checks are met only because the run a push starts
   attaches to the pull request's head commit, ``ci.yml`` having no
   ``pull_request`` trigger: true of a branch of this repository and not of
   a fork, whose first pull request will never report its checks until that
   trigger is added.

   Read again on 2026-12-12 and unchanged (``EVD_MAIN_PROTECTION_READ``). The
   live configuration is ``gh api repos/Felix-Ruh/agconflo/branches/main/protection``;
   required signatures sit at an endpoint of their own, which a PUT of the
   protection object cannot switch on.

.. dec:: The commit hook skips what it cannot run, and CI decides
   :id: DEC_HOOK_SKIPS_CI_DECIDES
   :dec_status: accepted
   :decided_on: 2026-08-16
   :decided_in: PR_93
   :concerns: TOOL_GIT, TOOL_UBC, TOOL_NEXTEST
   :statement: Agconflo's commit hook shall skip a gate whose tool is missing or unlicensed, saying so, and leave continuous integration as the authority.

   A clone without ``ubc`` skips the documentation gates with the command
   that installs it; without nextest the tests run under ``cargo test``; a
   workspace with no crates skips the Rust steps. ``ubc``'s open-source grant
   is looked up over the network and cached for a few days, ``docs/`` is past
   the free tier of ``ubc check``, and the formatter and Cypher queries need
   the grant at any size (``EVD_CODELINKS_FREE_TIER``), so a machine offline longer than the cache lasts
   checks no documentation, and is told so. The grant's absence exits as a
   real defect does, so the hook tells them apart by the message. CI has the
   grant, runs every gate and fails hard. The hook is a courtesy; main's
   protection is the gate (``DEC_MAIN_IS_PROTECTED``).

.. dec:: A cloud session is provisioned to run every gate
   :id: DEC_CLOUD_SESSION_PROVISIONED
   :dec_status: superseded
   :decided_on: 2026-09-26
   :decided_in: PR_94
   :concerns: TOOL_CLAUDE_CODE, TOOL_DOCKER
   :statement: Agconflo's session-start hook shall provision a Claude Code session on the web to run every gate before the session begins.

   ``.claude/hooks/session-start.sh`` does the README's setup, starts the
   Docker daemon, pulls the images the tool tests pin and builds the
   workspace, naming on standard error whatever it could not do, so one
   missing piece leaves the rest in place. In every session, local ones
   included, it first prints the README's line pointing at the graph
   (``DEC_ONE_LINE_ENTRY``).

.. dec:: Every session is provisioned before its agent starts
   :id: DEC_EVERY_SESSION_PROVISIONED
   :dec_status: accepted
   :decided_on: 2026-12-13
   :decided_in: PR_105
   :supersedes: DEC_CLOUD_SESSION_PROVISIONED
   :supported_by: EVD_AGENT_RAN_AN_INSTALLER_NEEDLESSLY, EVD_SESSION_PROVISIONING_MEASURED
   :concerns: TOOL_CLAUDE_CODE, TOOL_DSH, TOOL_UBC, TOOL_NEXTEST, TOOL_DOCKER
   :statement: Agconflo's session-start hook shall install, in every session it starts, whatever an agent needs that is not yet installed, and say on its last line what is installed and what is not.

   Serves ``STKH_NOTHING_TO_INSTALL``. ``.claude/hooks/session-start.sh``,
   after the README's line pointing at the graph (``DEC_ONE_LINE_ENTRY``),
   runs in every session - Claude Code here or on the web, dsh through its
   hook bridge - the README's setup, ``scripts/get-ubc.sh``,
   ``scripts/get-nextest.sh`` and the commit hook's ``core.hooksPath``; and
   where Docker answers, it pulls each image the tool tests pin that is not
   there yet and prepares the issue workflow. On the web it first starts the
   Docker daemon, waiting up to 30 s, and after everything builds the
   workspace, so the first test run there does not start cold.

   Each step is skipped when it is done already, so a session where
   everything is installed starts in about a second
   (``EVD_SESSION_PROVISIONING_MEASURED``): the installers leave a right
   binary alone, an image already present is not pulled again, which keeps
   Docker Hub's anonymous rate limit out of reach, and the issue workflow is
   prepared again only when its image is gone, its cache is gone or what it is
   built from changed - ``Cargo.lock``, the toolchain's pin, its Dockerfile,
   ``cargo-nextest`` - which a stamp beside the image's id records, both kept
   per Docker daemon (``WORKFLOW_ISSUE``): sessions on the machine and in dsh
   work on one checkout through two daemons, and one file for both made each
   prepare again after the other, and would have a run name an image its
   daemon lacks. A step
   that fails is named and the next runs, so one missing piece leaves the rest
   in place and the session still starts. The hook may take 15 minutes
   (``timeout`` in ``.claude/settings.json``), room for a first session on a
   new machine to pull and build some 1.5 GB of images.

   What the steps print goes to standard error; standard output, which a
   session takes into its context, holds the README's line and a last line
   naming what is installed and what could not be, so an agent neither runs
   an installer for what is there (``EVD_AGENT_RAN_AN_INSTALLER_NEEDLESSLY``)
   nor counts on what is missing. On the web a resumed session keeps the pid
   file of a containerd that is gone; when its number now belongs to another
   process, dockerd waits for that one and gives up, so a pid file naming
   anything but a containerd is removed before the daemon starts.

   Provisioning the web alone was what this replaces: any other session
   started with the line and nothing more, and its agent installed what it
   needed or did without.

.. dec:: A hook refuses a look into the graph's documents
   :id: DEC_GRAPH_FILES_GUARDED_BY_A_HOOK
   :dec_status: accepted
   :decided_on: 2026-12-13
   :decided_in: PR_102
   :supported_by: EVD_CHAT_AGENT_SEARCHED_THE_FILES, EVD_CLAUDE_CODE_PRETOOLUSE_REFUSES, EVD_GRAPH_FILES_HOOK_MATCHED_THE_WORD, EVD_GRAPH_FILES_HOOK_SPLIT_A_QUOTED_PATTERN
   :concerns: TOOL_CLAUDE_CODE
   :statement: Agconflo's Claude Code settings shall refuse a shell command or a Grep that searches or reads a document of the requirements graph.

   The maintainer's words of 2026-12-13, asked whether such a hook should be
   built that night: "pls do that too now". An agent told to ask the graph
   still searched its files more than it asked
   (``EVD_CHAT_AGENT_SEARCHED_THE_FILES``), and a rule checked by review
   alone did not change that.

   ``.claude/hooks/graph-files.sh``, a PreToolUse hook on Bash and Grep
   (``EVD_CLAUDE_CODE_PRETOOLUSE_REFUSES``), refuses a part of a command
   that runs ``grep``, ``sed``, ``awk``, ``cat``, ``head``, ``tail``, a
   scripting language or the like on an ``.rst`` file or a folder in the
   repository's own ``docs/``, its metamodel's own files left readable
   (``DEC_GRAPH_FILES_HOOK_GUARDS_RST_ONLY``), and a Grep searching there,
   or above it unless its type or glob keeps it to other files or its glob
   leaves ``docs/`` out, naming the query that answers instead. A path
   counts by where it
   leads: taken from the call's directory and any ``cd`` before it in the
   command, with ``.`` and ``..`` resolved, so a ``docs`` folder elsewhere
   is not refused (``EVD_GRAPH_FILES_HOOK_MATCHED_THE_WORD``) while the
   ``docs/`` of any checkout of the repository is - one holding
   ``docs/ubproject.toml`` and this hook - a clone an agent works in among
   them. Text in single quotes is one word, and so is text in double quotes,
   whatever ``;``, ``|``, ``&`` or brackets it holds, but for a ``$( )``
   in the latter, which is a command of its own; a search tool's pattern, a
   ``sed`` or ``awk`` script, code given by ``-c`` or ``-e`` and an option's
   value count as no path, unless the option names a file
   (``EVD_GRAPH_FILES_HOOK_SPLIT_A_QUOTED_PATTERN``,
   ``DEC_GRAPH_FILES_HOOK_SKIPS_PATTERNS``); a backslash keeps the
   character after it from counting; a path starting with a
   variable is refused if it has a ``docs`` folder in it. A recursive search
   - ``grep -r``, ``rg``, ``ag``, ``ack``, ``git grep``, ``find -exec`` - counts
   by the folders it searches, the call's own where it names none, and one
   holding or inside ``docs/`` is refused unless the search leaves it out;
   ``xargs`` running such a program is refused, its paths not in the command
   (``DEC_GRAPH_FILES_HOOK_REFUSES_SEARCHES_FROM_ABOVE``). The Read tool
   stays allowed: an edit needs the text it changes
   (``RULE_GRAPH_FILES_READ_ONLY_TO_EDIT``), and nothing before
   the call tells a read for an edit from a lookup. A script reading the
   files itself, and a workflow's steps, which run in containers, are not
   seen by it. Its self-test runs in the commit hook and CI. In the session
   that wrote it, it took effect at once and refused the agent's next command,
   a test loop whose quoted cases joined ``tail`` and ``docs`` across a pipe;
   that case is now in the self-test.

.. dec:: The graph-files hook takes a pattern and an option's value for no path
   :id: DEC_GRAPH_FILES_HOOK_SKIPS_PATTERNS
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_137
   :supported_by: EVD_GRAPH_FILES_HOOK_HOLES_REMEASURED
   :concerns: TOOL_CLAUDE_CODE
   :statement: The graph-files hook shall judge a search tool's pattern and an option's value as no path unless the option names a file.

   The first word after a search tool that is no option is its pattern,
   unless ``-e``, ``--regexp``, ``-f`` or ``--file`` gives the pattern, and
   ``sed``'s and ``awk``'s first such word is their script unless ``-e`` or
   ``-f`` gives it. An option's value, the word after its ``=``, is a path
   only for an option naming a file, ``--file=`` and the like. So a search
   for the word ``docs`` in another file passes, and so does
   ``--exclude-dir=docs``, which today is refused for the very folder it
   leaves out (Felix-Ruh/agconflo-issues#27).

   Lost: refusing on as now with a message naming the cause, which keeps
   refusing what the rule does not ask refused and costs a reworded command
   each time; and taking every word after a pattern as a path for every
   tool alike, which reads ``grep -e x docs/a.rst`` wrongly.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_137``: "ok,
   approved".

.. dec:: The graph-files hook refuses a search from above the graph unless it leaves it out
   :id: DEC_GRAPH_FILES_HOOK_REFUSES_SEARCHES_FROM_ABOVE
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_137
   :supported_by: EVD_GRAPH_FILES_HOOK_HOLES_REMEASURED
   :concerns: TOOL_CLAUDE_CODE
   :statement: The graph-files hook shall refuse a recursive search of a folder holding the graph's documents unless the search leaves them out.

   ``grep -r``, ``rg``, ``ag``, ``ack`` and ``git grep`` on a folder holding
   ``docs/``, or on the call's own folder where no path is given, pass only
   with ``--exclude-dir=docs``, ``-g '!docs'``, ``--ignore-dir docs`` or the
   pathspec ``:!docs``, the tool's own way of leaving it out. ``find`` running
   a reading tool by ``-exec``, ``-execdir`` or ``-ok`` from such a folder
   passes only when it prunes ``docs``. ``xargs`` running a reading tool is
   refused, since the paths it hands on are not in the command
   (Felix-Ruh/agconflo-issues#26).

   Lost: letting them through, the hole; refusing every recursive search
   from above, which takes the excluding form from an agent too; and
   ``xargs`` judged by its pipe's first command, which names no path in
   ``git diff --name-only``.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_137``: "ok,
   approved".

.. dec:: The graph-files hook guards the graph's .rst documents and leaves the metamodel's files readable
   :id: DEC_GRAPH_FILES_HOOK_GUARDS_RST_ONLY
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_137
   :supported_by: EVD_GRAPH_FILES_HOOK_HOLES_REMEASURED
   :concerns: TOOL_CLAUDE_CODE
   :statement: The graph-files hook shall refuse a read of an rst file or a folder under the graph's documents and no other file there.

   ``RULE_GRAPH_FILES_READ_ONLY_TO_EDIT`` calls a document of the graph an
   ``.rst`` file under ``docs/``, and ``RULE_READ_THE_METAMODEL_AS_IT_STANDS``
   asks an agent to read ``docs/schemas.json`` and ``docs/ubproject.toml``
   before relying on them, which takes a search by id in a file of many
   rules. A path naming a file there whose name does not end in ``.rst``
   passes; a folder, and a glob not ending in another file's ending, are
   refused (Felix-Ruh/agconflo-issues#30).

   Lost: widening the rule to every file under ``docs/`` and reading the
   metamodel with the Read tool only, which cannot find one rule among many.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_137``: "ok,
   approved".

===================
Rules of committing
===================

How an agent makes a commit and a pull request, and who pushes and merges.

.. rule:: The commit hook runs the gates
   :id: RULE_GATES_RUN_BY_THE_HOOK
   :during: ACT_COMMIT, ACT_SETUP
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_HOOK_SKIPS_CI_DECIDES
   :concerns: TOOL_GIT, TOOL_SH, TOOL_UBC, TOOL_NEXTEST, TOOL_CARGO
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall commit with the repository's commit hook in force and read what it reports.

   ``.githooks/pre-commit``, in force once ``git config core.hooksPath
   .githooks`` is set. It scans the staged changes for credentials, checks
   and format-checks the requirements project, runs the Cypher gates and the
   metamodel's self-test, refuses a changed requirement with no change record,
   a need id in a Rust comment, a Markdown file and a comment block over three
   lines, then runs ``cargo fmt --check``,
   ``clippy -D warnings`` and the tests. Each gate can be run by hand:

   - ``sh .githooks/pre-commit`` - all of them;
   - ``( cd docs && ../tools/ubc check --deny warning )`` - the requirements project;
   - ``sh scripts/docs-selftest.sh`` - the metamodel's rules still fire;
   - ``sh scripts/cypher-gates.sh`` and ``--report`` - the gates and the reports;
   - ``tools/cargo-nextest nextest run --workspace --all-targets`` - the tests,
     a report in ``target/nextest/default/junit.xml``, a test killed after 20 s;
   - ``sh scripts/import-test-runs.sh --check`` - the committed runs are current;
   - ``sh scripts/change-records.sh --staged`` - every changed requirement has a record;
   - ``sh scripts/comment-rules.sh`` - no need id in a comment, every marker well formed;
   - ``sh scripts/markdown-files.sh`` - no Markdown file but the README and fixture data;
   - ``sh scripts/comment-length.sh --staged`` - no comment block over three lines written, ``sh scripts/comment-length.sh`` lists the rest;
   - ``sh .claude/hooks/graph-files.sh --selftest`` - the hook guarding the graph's documents refuses what it must;
   - ``sh scripts/published-commits.sh --selftest`` - the hook guarding what a push publishes refuses what it must;
   - ``sh scripts/worktree-selftest.sh`` - the hook's tests change nothing in the repository being committed to.

   The metamodel self-test runs only when what can affect it is staged, and
   the change-records and worktree self-tests only when what they prove is;
   CI runs all three every time.

.. rule:: The hook is never bypassed
   :id: RULE_NEVER_NO_VERIFY
   :during: ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_GATES_RUN_BY_THE_HOOK
   :concerns: TOOL_GIT
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall never pass --no-verify to git commit or git push to get past a gate.

.. rule:: One branch for each unit of work
   :id: RULE_BRANCH_PER_UNIT_OF_WORK
   :during: ACT_COMMIT, ACT_PLAN
   :derived_from: STKH_SELF_HOSTING
   :concerns: TOOL_GIT
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall do each unit of work on a branch of its own, named infra/<topic> for tooling and process or step/<feature>/<slice> for work through the V.

   One pull request each, squash-merged, and the branch kept afterwards so
   the reasoning commit by commit survives the squash.

.. rule:: The git identity is never overridden
   :id: RULE_NEVER_OVERRIDE_THE_GIT_IDENTITY
   :during: ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :concerns: TOOL_GIT
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall never override the git identity and signing the repository is configured with.

   No ``-c user.email=...``, ever: commit plainly and let the signing setup
   apply. An identity that looks wrong is asked about. A workflow's commits in
   its throwaway clone carry a name of their own and are never pushed.

.. rule:: A commit's subject says what changed
   :id: RULE_COMMIT_SUBJECT_IMPERATIVE
   :during: ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall write a commit's subject as a capitalised imperative saying in plain words what changed, with no prefix or tag.

   "Stand up the documentation toolchain", not "feat: docs".

.. rule:: A commit's body says why
   :id: RULE_COMMIT_BODY_SAYS_WHY
   :during: ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_COMMIT_SUBJECT_IMPERATIVE
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall write in a commit's body why the change was made, what was rejected and why, what was measured and how it was verified.

   Defects found in one's own work are owned in the commit that fixes them.
   Squashing compresses the history, not the reasoning.

.. rule:: A commit's files are staged by name
   :id: RULE_STAGE_EXPLICIT_PATHS
   :during: ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :concerns: TOOL_GIT
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall stage the files of a commit by naming their paths.

   So a scratch file cannot ride along. ``git add -u`` stages every tracked
   change, named or not, and is no exception.

.. rule:: A chat agent pushes its own branch and opens its pull request
   :id: RULE_CHAT_AGENT_PUSHES_ITS_BRANCH
   :during: ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :after: RULE_REVIEW_THE_WHOLE_PULL_REQUEST
   :concerns: TOOL_GIT, TOOL_GH
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: do
   :checked: review
   :statement: An agent working in a chat shall push its own branch and open its pull request once the gates are green and both reviews are done.

   The maintainer's words of 2026-12-12, asked whether the chat agent may push
   and open pull requests on its own: "yes but not the workflow ones".

.. rule:: Merging is the maintainer's
   :id: RULE_MERGING_IS_THE_MAINTAINERS
   :during: ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_MAIN_IS_PROTECTED
   :concerns: TOOL_GH
   :ears_pattern: ubiquitous
   :audience: chat
   :authority: ask
   :checked: review
   :statement: An agent working in a chat shall leave merging a pull request to the maintainer unless the maintainer allows it for that session.

   A permission to merge holds for the session it was given in: "You can
   again (but only in this specific chat) merge and push yourself", on
   2026-12-12. An instruction to implement is never one to merge.

.. rule:: What a workflow run produced is pushed by the run alone
   :id: RULE_WORKFLOW_RUN_NEVER_PUSHED
   :during: ACT_COMMIT, ACT_WORKFLOW
   :derived_from: STKH_SELF_HOSTING
   :concerns: TOOL_GIT, TOOL_GH
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall push nothing a run of a development workflow produced and open no pull request for it.

   A run on an issue pushes its own work to the branch of the pull request
   it opened, and merges nothing (``DEC_ISSUE_WORKFLOW_PUSHES_ONLY_ITS_BRANCH``):
   the maintainer's words of 2026-12-18, "that workflow may also push to the
   branch of the PRs, but may not merge". A run given a task file, as a
   round's is, pushes nothing: its work is there to be compared with the
   work done by hand.

.. rule:: A workflow step never pushes, opens a pull request or merges
   :id: RULE_WORKFLOW_STEP_NEVER_PUSHES
   :during: ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :refines: RULE_WORKFLOW_RUN_NEVER_PUSHED
   :concerns: TOOL_GIT, TOOL_GH
   :ears_pattern: ubiquitous
   :audience: workflow
   :authority: never
   :checked: review
   :statement: An agent working as a step of a workflow shall never push, open a pull request or merge.

   A run's own pushes and pull request are wired steps of its script on the
   host, never a model's (``DEC_ISSUE_WORKFLOW_LOGINS_WIRED``).

.. rule:: No secret is committed
   :id: RULE_NO_SECRET_COMMITTED
   :during: ACT_COMMIT, ACT_IMPLEMENT
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_PUBLIC_FROM_THE_FIRST_COMMIT
   :concerns: TOOL_GIT
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: gate
   :statement: An agent shall commit no secret to the repository.

   It is public from its first commit, so a leak is permanent. The commit
   hook scans what is staged.

.. rule:: No personal data is committed
   :id: RULE_NO_PERSONAL_DATA_COMMITTED
   :during: ACT_COMMIT, ACT_RECORD
   :derived_from: STKH_SELF_HOSTING
   :follows: DEC_PUBLIC_FROM_THE_FIRST_COMMIT
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall commit no personal data about the maintainer or anyone else to the repository.

   No name beyond the git identity, no e-mail address, no path naming an
   account on the maintainer's machine. Issue text belongs in the private
   issues repository.

.. rule:: Nobody is contacted for the maintainer
   :id: RULE_NOBODY_CONTACTED_FOR_THE_MAINTAINER
   :during: ACT_COMMIT, ACT_REPORT, ACT_GATHER
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall never contact anyone on the maintainer's behalf.

   The maintainer on 2026-12-23, offered a request to GitHub's support: "never
   contact anyone on my behalf". A mail, a message or a form is meant, and an
   issue, a comment or a pull request in somebody else's repository as well.
   What somebody should be told is told to the maintainer, who tells them or
   does not. Writing to the project's own two repositories, where its work is
   recorded, contacts nobody.

.. rule:: No provider key from the environment
   :id: RULE_NO_PROVIDER_KEY_FROM_THE_ENVIRONMENT
   :during: ACT_TEST, ACT_IMPLEMENT, ACT_WORKFLOW
   :derived_from: STKH_SELF_HOSTING
   :supported_by: EVD_GENAI_KEY_CHECKED_AT_CALL
   :concerns: TOOL_GENAI, TOOL_MODEL_SERVER
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall let no test, probe or live run use a provider key found in the environment unless the maintainer allows it for that run.

   ``ANTHROPIC_API_KEY``, ``OPENAI_API_KEY``, ``OPEN_ROUTER_API_KEY`` or any
   other: genai reads each adapter's own variable without being asked, so
   those variables are removed from anything that could reach one. Tests
   answer with a loopback stub, and a live run uses the local model server.

.. rule:: No generated output is committed
   :id: RULE_NO_GENERATED_OUTPUT_COMMITTED
   :during: ACT_COMMIT
   :derived_from: STKH_SELF_HOSTING
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall commit no generated output unless the approved plan says to.

   The imported test runs are the one standing exception
   (``DEC_RUNS_COMMITTED``).

.. rule:: A new document is listed in the toctree
   :id: RULE_NEW_DOCUMENT_IN_THE_TOCTREE
   :during: ACT_AUTHOR_NEED, ACT_RECORD
   :derived_from: STKH_SELF_HOSTING
   :concerns: TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: gate
   :statement: An agent shall list every document it adds under docs in the toctree of docs/index.rst.

   Once any toctree exists, ubc reports every document none reaches, and a
   mistyped entry as a document that does not exist. Where a need goes:
   ``stakeholder/`` what people want, ``features/`` per feature its
   requirements then architecture, ``components/`` its components and their
   requirements, ``tests/`` how each is checked, ``code/`` per crate where
   each component requirement is met, ``decisions/`` the choices made with
   ``changes`` for every change to a requirement, ``evidence/`` the
   measurements, ``process/`` the activities, tools and rules of work,
   ``workflows/`` each development workflow with its stopgaps and flaws,
   ``usage/`` how a workflow is written and run, ``pull-requests.rst`` each
   pull request with the plan of its work.

.. rule:: Work happens in a clone, not a linked worktree
   :id: RULE_WORK_IN_A_CLONE
   :during: ACT_SETUP
   :derived_from: STKH_SELF_HOSTING
   :supported_by: EVD_UBC_NO_GRANT_IN_A_WORKTREE, EVD_UBC_NO_GRANT_FOR_A_LOCAL_ORIGIN
   :concerns: TOOL_GIT, TOOL_UBC
   :ears_pattern: ubiquitous
   :audience: all
   :authority: do
   :checked: review
   :statement: An agent shall work on the repository in a clone of its own and not in a linked worktree.

   In a linked worktree ubc grants no licence, so the documentation gates
   skip themselves and nothing says the work went unchecked. A clone whose
   origin is a local path is refused too, so a clone's origin is set to the
   repository on GitHub.

.. rule:: A clone is given the checkout's identity and signing
   :id: RULE_CLONE_GIVEN_THE_IDENTITY
   :during: ACT_SETUP
   :derived_from: STKH_SELF_HOSTING
   :supported_by: EVD_CLONES_COMMITTED_UNDER_ANOTHER_ADDRESS, EVD_UNSIGNED_COMMITS_BLOCK_THE_MERGE
   :follows: DEC_PUBLISHED_COMMITS_CHECKED
   :concerns: TOOL_GIT
   :ears_pattern: event
   :audience: all
   :authority: do
   :checked: gate
   :statement: When it has made a clone of the repository, An agent shall copy the identity and the signing the checkout's own configuration holds into the clone's before its first commit.

   Git takes nothing of a checkout's own configuration along. What is copied is
   ``user.name``, ``user.email``, ``commit.gpgsign``, ``gpg.format``,
   ``user.signingkey`` and ``gpg.ssh.allowedSignersFile``, each as
   ``git config --local`` gives it there. An agent that has another make a
   clone tells it so. ``core.hooksPath`` is set as well: it puts the commit
   hook in force, and ``.githooks/pre-push``, which refuses to publish the
   commits of a clone that was not given the rest.

.. rule:: No decision is merged while it is proposed
   :id: RULE_NO_PROPOSED_DECISION_MERGED
   :during: ACT_COMMIT
   :derived_from: STKH_KNOWLEDGE_IN_THE_GRAPH
   :ears_pattern: ubiquitous
   :audience: all
   :authority: never
   :checked: review
   :statement: An agent shall merge no pull request that holds a decision still proposed.

   A proposed decision is one the maintainer has not approved
   (``DEC_DECISIONS_PROPOSED_UNTIL_APPROVED``); merged, main would hold a
   choice nobody took. Before merging, ``MATCH (d:dec {dec_status:
   "proposed"}) RETURN d.id`` answers no row. Not a gate: a plan's branch
   holds proposed decisions by design until it is approved.

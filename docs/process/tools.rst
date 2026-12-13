==========================
Tools the development uses
==========================

What Agconflo's development uses from outside, one need each, so that what is
known about a tool - its traps above all - is found through the rules,
decisions and measurements that name it in ``concerns``
(``DEC_TOOL_IS_A_NEED_TYPE``).

.. tool:: ubc, the requirements toolchain
   :id: TOOL_UBC
   :pinned_in: scripts/get-ubc.sh

   ubCode's command line: it checks and formats the requirements project,
   runs the metamodel's rules and answers Cypher queries of the graph. Fetched
   into ``tools/`` and always run by its path. Its script refuses a download
   whose SHA-256 is not the pinned one, leaves a right binary alone and
   downloads again with ``--force``.

.. tool:: git
   :id: TOOL_GIT

   The repository's history, its commit hook and its signing.

.. tool:: gh, GitHub's command line
   :id: TOOL_GH

   Pull requests, CI runs, branch protection and the issues of the private
   issues repository.

.. tool:: Cargo and the Rust toolchain
   :id: TOOL_CARGO
   :pinned_in: rust-toolchain.toml

   Building the workspace, formatting and linting it.

.. tool:: cargo-nextest
   :id: TOOL_NEXTEST
   :pinned_in: scripts/get-nextest.sh

   The test runner, for the JUnit report the test results are imported from.
   Fetched into ``tools/`` and always run by its path, by a script that
   checks it as ``TOOL_UBC``'s does.

.. tool:: Docker
   :id: TOOL_DOCKER

   The containers a tool step runs in, and the images the tool tests pin by
   digest.

.. tool:: POSIX sh
   :id: TOOL_SH

   The shell the commit hook and every script in ``scripts/`` are written
   for.

.. tool:: genai
   :id: TOOL_GENAI
   :pinned_in: Cargo.toml

   The library a model is called through, which reads a provider's key from
   the environment by itself.

.. tool:: Claude Code
   :id: TOOL_CLAUDE_CODE

   The agent a maintainer works with in a chat, with its session-start hook,
   its memory and its settings.

.. tool:: DeepSeek Harness (dsh)
   :id: TOOL_DSH

   The agent a maintainer works with in a chat on the local model, through a
   web interface. Of the repository's files it would load an AGENTS.md or a
   CLAUDE.md, which the repository does not keep (``DEC_NO_AGENT_FILES``); the
   repository's Claude Code hooks reach its sessions through dsh's hook bridge
   (``EVD_DSH_RUNS_THE_REPOSITORYS_HOOKS``).

.. tool:: The local model server
   :id: TOOL_MODEL_SERVER

   The server on the development machine a development workflow's model steps
   are sent to, named by a workflow's model mapping.

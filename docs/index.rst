=====================
Agconflo requirements
=====================

This is the root of Agconflo's requirements project. Requirements are grouped by
subject, and every group is listed in the table of contents below.

That listing is enforced rather than decorative. A document is indexed and
validated wherever it sits, but once any toctree exists in a project, ubc reports
every document that no toctree reaches - so a requirements file that nobody added
below fails the build instead of sitting unread.

The metamodel they are written against lives in ``ubproject.toml`` and
``schemas.json``: the need types, the links that join them, and the rules
covering mandatory fields per level, link targets, allocation cardinality, EARS
grammar and requirement smells. Exact counts are deliberately not repeated here -
prose that restates a number goes stale the first time the number changes, and
nothing checks it. The invariant is worth stating instead: every one of those
rules is guarded by a fixture in ``docs-selftest/`` that fails without it,
because a wrongly shaped rule can be silently ignored rather than rejected.

.. toctree::
   :maxdepth: 2

   stakeholder/context
   stakeholder/authoring
   stakeholder/execution
   stakeholder/interface
   stakeholder/process
   features/context
   features/wiring
   features/topology
   features/run
   features/behaviour
   features/models
   features/resume
   features/person
   features/yield
   features/runner
   features/tools
   features/environment
   features/routing
   features/repetition
   features/caching
   features/modules
   features/reflection
   features/invocation
   features/items
   features/endings
   features/globals
   features/results
   features/inputs
   components/context
   components/wiring
   components/topology
   components/run
   components/behaviour
   components/models
   components/resume
   components/person
   components/yield
   components/runner
   components/tools
   components/environment
   components/routing
   components/repetition
   components/caching
   components/modules
   components/reflection
   components/invocation
   components/items
   components/endings
   components/globals
   components/results
   components/inputs
   tests/context
   tests/wiring
   tests/topology
   tests/run
   tests/behaviour
   tests/models
   tests/resume
   tests/person
   tests/yield
   tests/runner
   tests/tools
   tests/environment
   tests/routing
   tests/repetition
   tests/caching
   tests/modules
   tests/reflection
   tests/invocation
   tests/items
   tests/endings
   tests/globals
   tests/results
   tests/inputs
   code/agconflo-core
   code/agconflo-lua
   code/agconflo-runner
   code/agconflo-cli
   code/junit-to-needs
   code/workflow-edit
   code/board-check
   code/workflow-stub
   code/scripts
   decisions/context
   decisions/workflow
   decisions/topology
   decisions/run
   decisions/behaviour
   decisions/models
   decisions/resume
   decisions/person
   decisions/yield
   decisions/runner
   decisions/tools
   decisions/routing
   decisions/caching
   decisions/modules
   decisions/reflection
   decisions/invocation
   decisions/items
   decisions/endings
   decisions/globals
   decisions/results
   decisions/inputs
   decisions/code
   decisions/toolchain
   decisions/requirements
   decisions/workflows
   decisions/changes
   decisions/knowledge
   decisions/process
   evidence/toolchain
   evidence/requirements
   evidence/changes
   evidence/topology
   evidence/run
   evidence/behaviour
   evidence/models
   evidence/resume
   evidence/person
   evidence/runner
   evidence/tools
   evidence/yield
   evidence/routing
   evidence/repetition
   evidence/caching
   evidence/workflows
   evidence/reflection
   evidence/invocation
   evidence/items
   evidence/endings
   evidence/globals
   evidence/results
   evidence/inputs
   evidence/knowledge
   evidence/issue-workflow
   evidence/wrong-turns
   evidence/agconflo-workflow
   process/activities
   process/start
   process/tools
   process/record
   process/query-graph
   process/verification
   process/plan
   process/author-need
   process/change-metamodel
   process/workflow
   process/implement
   process/test
   process/review
   process/commit
   process/report
   process/chat
   process/learning
   workflows/issue
   workflows/record-goals
   workflows/agconflo-workflow
   workflows/agconflo-board
   workflows/agconflo-questions
   usage/manifest
   usage/models
   usage/grants
   usage/documents
   usage/scripts
   usage/commands
   pull-requests

======================
Activities of the work
======================

What an agent working on Agconflo does, one need each, so that a step of work
asks for the rules of the activity it is in and gets those alone
(``DEC_ACTIVITY_IS_A_NEED_TYPE``). The cycle of a change is their ``after``
chain: starting a task, setting up, gathering facts, planning, writing needs,
implementing, testing, reviewing, committing, reporting. Asking the graph,
recording what was learned and working on a development workflow have no
place in that order: they happen within any of the others.

.. activity:: Starting a task
   :id: ACT_START

   What an agent does first with any task it is given: finding in the graph
   what the task needs, how to ask for it, where the task's issue is, and
   how what it learns gets recorded. The line every agent starts with names
   the query for this activity's rules (``DEC_ONE_LINE_ENTRY``), so they are
   the first page an agent reads, each with an example query or command.

.. activity:: Setting up a clone
   :id: ACT_SETUP
   :after: ACT_START

   Making a clone of the repository able to run every gate: the tools it
   fetches into ``tools/``, the commit hook, Docker and the images the tool
   tests pin. It comes first because nothing else can be checked until it is
   done - the graph itself cannot be asked before ``ubc`` is installed.

.. activity:: Gathering facts
   :id: ACT_GATHER
   :after: ACT_SETUP

   Finding out how things are before deciding anything: what the graph holds
   about the thing to change, what the files say, what an experiment shows.

.. activity:: Asking the requirements graph
   :id: ACT_QUERY_GRAPH

   Writing and reading a query of the graph, in any activity: what a query
   answers, what makes it answer nothing while looking right, and when to
   believe an empty answer.

.. activity:: Planning a change
   :id: ACT_PLAN
   :after: ACT_GATHER

   Choosing what to do from the facts gathered: the options, one
   recommendation each, the pitfalls, the order of commits, the tests, and
   what is most likely to be wrong.

.. activity:: Writing a need
   :id: ACT_AUTHOR_NEED
   :after: ACT_PLAN

   Writing or changing a requirement, decision, measurement, rule or any other
   need: its statement and grammar, its links, and the procedure an existing
   requirement's change goes through.

.. activity:: Changing the metamodel
   :id: ACT_CHANGE_METAMODEL
   :after: ACT_PLAN

   Changing the need types, fields, links, schema rules and Cypher gates the
   graph is checked against, and the fixtures proving each fires.

.. activity:: Implementing
   :id: ACT_IMPLEMENT
   :after: ACT_AUTHOR_NEED

   Writing the code that meets a requirement, and the comments and markers
   tracing it to the graph.

.. activity:: Testing
   :id: ACT_TEST
   :after: ACT_IMPLEMENT

   Writing tests of the three kinds, running them, and proving that each
   catches what it is for.

.. activity:: Reviewing
   :id: ACT_REVIEW
   :after: ACT_TEST

   Reading one's own diff as a stranger's before a commit, and a whole pull
   request before it is handed over, with hypotheses verified by running.

.. activity:: Committing
   :id: ACT_COMMIT
   :after: ACT_REVIEW

   Making a commit and a pull request: the gates, the message, the branch,
   who pushes and who merges.

.. activity:: Reporting
   :id: ACT_REPORT
   :after: ACT_COMMIT

   Telling the maintainer what was done, what went wrong and what comes next,
   with the evidence.

.. activity:: Recording what was learned
   :id: ACT_RECORD

   Writing down what an agent learned or was told while working - a ruling,
   a measurement, a way of working, a choice - as needs in the graph, in any
   activity and as it happens.

.. activity:: Working on a development workflow
   :id: ACT_WORKFLOW

   Writing, running and improving the development workflows Agconflo runs on
   itself, and turning what they cannot do into requirements of the engine.

.. activity:: Resuming after a compaction
   :id: ACT_RESUME

   Rebuilding what a chat agent knows of its session once its context has
   been compacted into a summary: from the graph and the files, the
   repository's state, and the session's transcript.

.. activity:: Running a learning round
   :id: ACT_ROUND

   Giving a development workflow the issue an agent works by hand, comparing
   the two results, recording the workflow's flaws and fixing the worst one
   (``STKH_WORKFLOWS_LEARN_FROM_EACH_ISSUE``).

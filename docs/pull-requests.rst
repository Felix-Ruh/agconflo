=============
Pull requests
=============

Each pull request of Agconflo's repository is a need, its id ``PR_`` and its
number, titled as the pull request is. Its body holds the plan of its work, and
every decision made in it names it by ``decided_in``
(``DEC_PULL_REQUEST_IS_A_NEED_TYPE``). The pull requests merged before
2026-12-18 were written from the repository's history, with the issues their
descriptions close or are part of and no plan (``DEC_DECISIONS_LINKED_BY_FIRST_MERGE``).

.. pull_request:: Document the branch protection now enforced on main
   :id: PR_1

.. pull_request:: Migrate enough memory into the requirements graph
   :id: PR_2

.. pull_request:: Correct measurement dates that had not happened yet
   :id: PR_3

.. pull_request:: Put the working mode in the repository
   :id: PR_4

.. pull_request:: Specify the Context feature from requirements to test cases
   :id: PR_5

.. pull_request:: Move the ubc pin to 0.35.0
   :id: PR_6

.. pull_request:: Record the Phase 4 spike's measurements as evidence
   :id: PR_7

.. pull_request:: Implement the Context feature in agconflo-core
   :id: PR_8

.. pull_request:: Trace agconflo-core's code to its component requirements
   :id: PR_9

.. pull_request:: Import test results and close the trace end to end
   :id: PR_10

.. pull_request:: Specify graph validation, from the workflow decisions to its test cases
   :id: PR_11

.. pull_request:: Implement graph validation in agconflo-core
   :id: PR_12

.. pull_request:: Specify reading and writing a workflow, from the format measurements to its test cases
   :id: PR_13

.. pull_request:: Implement reading and writing a workflow in agconflo-core
   :id: PR_14

.. pull_request:: Report every name in a workflow that picks out nothing or more than one thing
   :id: PR_15

.. pull_request:: Refuse a parameter declared as both required and optional
   :id: PR_16

.. pull_request:: Specify running a workflow, from the prototype's measurements to its test cases
   :id: PR_17

.. pull_request:: Implement running a workflow in agconflo-core
   :id: PR_18

.. pull_request:: Refuse an output of an undeclared type or one the run already holds
   :id: PR_19

.. pull_request:: Specify running node behaviour, from the Lua measurements to its test cases
   :id: PR_20

.. pull_request:: Run node behaviour as sandboxed Lua scripts in agconflo-lua
   :id: PR_21

.. pull_request:: Refuse a second context under an identifier a run already holds
   :id: PR_22

.. pull_request:: Specify calling a model, from offline measurements of genai to its test cases
   :id: PR_23

.. pull_request:: Let a script call a model by a role the caller maps, through genai
   :id: PR_24

.. pull_request:: Specify resuming an interrupted run, from measurements to its test cases
   :id: PR_25

.. pull_request:: Write a run down as text and resume it from the text in another process
   :id: PR_26

.. pull_request:: Specify a person taking part in a run, from measurements to its test cases
   :id: PR_27

.. pull_request:: Let a person perform a step of a scripted run, answered from its record
   :id: PR_28

.. pull_request:: Record three goals: a model yields for context, tools through nodes, and reflection
   :id: PR_29

.. pull_request:: Hold every requirement to its own parents, and make changing one a recorded request
   :id: PR_30

.. pull_request:: Put the eight earlier requirement changes through the change procedure
   :id: PR_31

.. pull_request:: Record what the yield feature was measured on, before specifying it
   :id: PR_32

.. pull_request:: Put four requirements the yield collides with through the change procedure
   :id: PR_33

.. pull_request:: Specify a model yielding to a node, from measurements to its test cases
   :id: PR_34

.. pull_request:: Let the core perform, record and resume a model's calls
   :id: PR_35

.. pull_request:: Let a script's model call the node types its instance declares
   :id: PR_36

.. pull_request:: Keep the reasons for the code in the graph, not in its comments
   :id: PR_37

.. pull_request:: Bring junit-to-needs' comments to what the code does, and hold the crate
   :id: PR_38

.. pull_request:: Bring agconflo-lua's comments to what its code does, and hold the crate
   :id: PR_39

.. pull_request:: Bring agconflo-core's comments to what its code does, and hold every crate
   :id: PR_40

.. pull_request:: Record a goal: a workflow runs from its documents alone
   :id: PR_41

.. pull_request:: Record what a run's host was measured on, before specifying one
   :id: PR_42

.. pull_request:: Specify running a workflow from its documents, from decisions to test cases
   :id: PR_43

.. pull_request:: Run a workflow from its documents: agconflo-runner and the agconflo command
   :id: PR_44

.. pull_request:: Record a goal: a tool changes nothing it was not granted
   :id: PR_45

.. pull_request:: Record what confining a tool in a container was measured on
   :id: PR_46

.. pull_request:: Specify performing a tool within its grant, from evidence to test cases
   :id: PR_47

.. pull_request:: Perform a tool within its grant: agconflo-runner's tools, the sandbox and --grants
   :id: PR_48

.. pull_request:: Record a goal: a tool runs in the environment its workflow names
   :id: PR_49

.. pull_request:: Perform a tool in the environment its workflow names
   :id: PR_50

.. pull_request:: Run a root person's tool steps as root, and provision a cloud session
   :id: PR_52

.. pull_request:: Record a goal: an agent asks the requirements graph before its files
   :id: PR_53

.. pull_request:: Ask the graph for a table, which counts its own rows
   :id: PR_54

.. pull_request:: Record two goals: a node chooses a run's branch, a workflow repeats part of itself
   :id: PR_55

.. pull_request:: Record the generation model: one graph, edges walked again, nothing optional
   :id: PR_58

.. pull_request:: Record what deciding a route was measured on, before specifying it
   :id: PR_59

.. pull_request:: Let a tool container trust the certificate authorities the person grants, so ubc runs in it
   :id: PR_60

.. pull_request:: Specify a router's script asking a model to choose among named options
   :id: PR_61

.. pull_request:: Let a router's script ask a decisions model to choose, through host.decide
   :id: PR_62

.. pull_request:: Remove optional parameters, and refuse a node type still declaring them
   :id: PR_63

.. pull_request:: Specify a workflow repeating itself and a router taking the branch it chose
   :id: PR_64

.. pull_request:: Build the decisions client at the first decision, not with every roster
   :id: PR_65

.. pull_request:: Start Docker in a resumed session whose containerd pid file names another process
   :id: PR_66

.. pull_request:: Give a run its inputs wherever nothing binds a parameter, and remove the entry mark
   :id: PR_67

.. pull_request:: Repeat a node on each new context along the edges into it
   :id: PR_68

.. pull_request:: Let a router choose where its run goes on to, and run a review loop
   :id: PR_69

.. pull_request:: Let a person performing a router name where its run goes on to
   :id: PR_70

.. pull_request:: Add a workflow that records approved stakeholder goals, and why it is built so
   :id: PR_71

.. pull_request:: Give every activation one pass's contexts, worked out from the wiring
   :id: PR_72

.. pull_request:: Record the review loop run live against the local model
   :id: PR_73

.. pull_request:: Review a pull request whole before handing it over
   :id: PR_74

.. pull_request:: Say what #72 changed in the decisions still citing it, and name what a refused start refuses
   :id: PR_75

.. pull_request:: Declare a loop's first context in its workflow, and refuse a loop nothing starts
   :id: PR_76

.. pull_request:: Cite the decision in force for repetition by edges in its goal
   :id: PR_77

.. pull_request:: Mark a model's next turn for the provider's cache, superseding the prefix store
   :id: PR_78

.. pull_request:: Let a workflow's scripts share code through modules, and hold no Python
   :id: PR_79

.. pull_request:: Make a router pass on what it was given and make no context of its own
   :id: PR_80

.. pull_request:: Record seven goals for working with Agconflo through a web interface
   :id: PR_81

.. pull_request:: Tell a model why the engine refused its call, and go on
   :id: PR_82

.. pull_request:: Point the transcript catch-up at claude-history, and name the traps it found
   :id: PR_83

.. pull_request:: Keep the commit hook's self-tests out of the repository when committing from a worktree
   :id: PR_84

.. pull_request:: Ask cargo for the target directory the compile-fail cases build in
   :id: PR_85

.. pull_request:: Pin the Rust toolchain to 1.100.1
   :id: PR_86

.. pull_request:: Say what the repository is for: the engine is given what its workflows need
   :id: PR_87

.. pull_request:: Build the compile-fail snippets with the repository's lock file
   :id: PR_88
   :issues: Felix-Ruh/agconflo-issues#9

.. pull_request:: Add the issue workflow: one task to one commit, in small steps on a local model
   :id: PR_89

.. pull_request:: Invoke a workflow as a node of another
   :id: PR_90
   :issues: Felix-Ruh/agconflo-issues#1

.. pull_request:: Keep an agent's knowledge in the graph: the foundation
   :id: PR_91
   :issues: Felix-Ruh/agconflo-issues#12

.. pull_request:: Keep an agent's knowledge in the graph: gathering, planning, writing needs
   :id: PR_92
   :issues: Felix-Ruh/agconflo-issues#12

.. pull_request:: Keep an agent's knowledge in the graph: implementing, testing, reviewing, committing
   :id: PR_93
   :issues: Felix-Ruh/agconflo-issues#12

.. pull_request:: Keep an agent's knowledge in the graph: the chat agent and the session's rulings
   :id: PR_94
   :issues: Felix-Ruh/agconflo-issues#12

.. pull_request:: Keep an agent's knowledge in the graph: the development workflows
   :id: PR_95
   :issues: Felix-Ruh/agconflo-issues#12

.. pull_request:: Keep an agent's knowledge in the graph: how a workflow is written and run
   :id: PR_96
   :issues: Felix-Ruh/agconflo-issues#12

.. pull_request:: Keep an agent's knowledge in the graph: remove the agent files and refuse Markdown
   :id: PR_97
   :issues: Felix-Ruh/agconflo-issues#12

.. pull_request:: Record what a workflow step decides, and the acceptance test
   :id: PR_98
   :issues: Felix-Ruh/agconflo-issues#12

.. pull_request:: Hold every comment block to three lines, gated as it shrinks
   :id: PR_99
   :issues: Felix-Ruh/agconflo-issues#13

.. pull_request:: Move the metamodel configuration's explanations into the graph
   :id: PR_100
   :issues: Felix-Ruh/agconflo-issues#13

.. pull_request:: Record that the maintainer kept the three-line limit
   :id: PR_101

.. pull_request:: Read the graph's documents only to edit them, and guard it
   :id: PR_102

.. pull_request:: Refuse only paths that lead into the repository's own docs
   :id: PR_103
   :issues: Felix-Ruh/agconflo-issues#15

.. pull_request:: Record that a dsh session is pointed at the graph by the same hook
   :id: PR_104
   :issues: Felix-Ruh/agconflo-issues#16

.. pull_request:: Provision every session before its agent starts
   :id: PR_105
   :issues: Felix-Ruh/agconflo-issues#17

.. pull_request:: Keep the issue workflow's image id per Docker daemon
   :id: PR_106

.. pull_request:: Keep a quoted pattern whole, and guard every checkout's graph
   :id: PR_107
   :issues: Felix-Ruh/agconflo-issues#18

.. pull_request:: Start every task from a first page of the graph, and name the issues
   :id: PR_108
   :issues: Felix-Ruh/agconflo-issues#19

.. pull_request:: Ask what a workflow cannot do yet before using it
   :id: PR_109
   :issues: Felix-Ruh/agconflo-issues#20

.. pull_request:: Give each tool container a Docker engine of its own when the grants say so
   :id: PR_110

.. pull_request:: Let the grants name a proxy and host addresses for a run's tool steps
   :id: PR_111

.. pull_request:: Run Agconflo's whole commit hook as the issue workflow's gate on itself
   :id: PR_112
   :issues: Felix-Ruh/agconflo-issues#7

.. pull_request:: Let the issue workflow run from dsh with nothing for the agent to choose
   :id: PR_113

.. pull_request:: Treat a choice the graph does not record with evidence as open to change
   :id: PR_114

.. pull_request:: Bound a model's calls by what they cost, and leave a free model's unbounded
   :id: PR_115
   :issues: Felix-Ruh/agconflo-issues#21

.. pull_request:: Bound a run's steps by what its models cost, and leave a free model's run unbounded
   :id: PR_116
   :issues: Felix-Ruh/agconflo-issues#22

.. pull_request:: Send a request too long for its model on to the next model of its role, a role played by models in order
   :id: PR_117
   :issues: Felix-Ruh/agconflo-issues#25

.. pull_request:: Hold loops nested in and following one another through invoked workflows
   :id: PR_118
   :issues: Felix-Ruh/agconflo-issues#4

.. pull_request:: Keep a model call's reasoning and time in the run's record
   :id: PR_119
   :issues: Felix-Ruh/agconflo-issues#5

.. pull_request:: Give a command's exit status apart from its output, and read it so in the issue workflow
   :id: PR_120
   :issues: Felix-Ruh/agconflo-issues#8

.. pull_request:: Run the issue workflow on the local model as Strata serves it, one model at its whole context
   :id: PR_121

.. pull_request:: Run a step once for each item of a list
   :id: PR_122
   :issues: Felix-Ruh/agconflo-issues#2

.. pull_request:: Give a tool a granted folder read-only or as a throwaway copy, in containers of its own run
   :id: PR_123
   :issues: Felix-Ruh/agconflo-issues#6, Felix-Ruh/agconflo-issues#31

.. pull_request:: Let alternative branches meet again in one binding, and branch the issue workflow where its steps skipped themselves
   :id: PR_124
   :issues: Felix-Ruh/agconflo-issues#3

.. pull_request:: Keep an item's failure in its list where its binding says so, and decide a failed run's record
   :id: PR_125
   :issues: Felix-Ruh/agconflo-issues#33, Felix-Ruh/agconflo-issues#29

.. pull_request:: Stop telling the issue workflow's model its shell has no network
   :id: PR_126
   :issues: Felix-Ruh/agconflo-issues#32

.. pull_request:: Let a model mapping set a ceiling on each model's answer, and give the issue workflow's model one
   :id: PR_127
   :issues: Felix-Ruh/agconflo-issues#10

.. pull_request:: Ask a step refused for its answer's form to say the same again, up to five times
   :id: PR_128
   :issues: Felix-Ruh/agconflo-issues#23

.. pull_request:: Keep a step's declared failure as its pass's result, so a loop goes on past it
   :id: PR_129
   :issues: Felix-Ruh/agconflo-issues#39

.. pull_request:: Record the issue workflow's retries measured over a whole run after the restating retry
   :id: PR_130

.. pull_request:: Give the issue workflow's model narrow nodes in place of a shell
   :id: PR_131
   :issues: Felix-Ruh/agconflo-issues#42

.. pull_request:: Keep each plan and its decisions in the graph, under a need for its pull request
   :id: PR_132

   **Scope.** The metamodel gains ``pull_request``, ``decided_in`` from a
   decision to one, ``issues`` on a pull request, and ``proposed`` as a
   decision's status. Every decision recorded so far is linked to the pull
   request whose merge first put it on main, and a schema rule then requires
   the link of every decision. Evidence is not linked to pull requests; the
   ruling named decisions.

   **Build order.**

   1. The type, the link, the field and the status, with the rules on a pull
      request's id and on the link's target and count, and their fixtures;
      the decisions and rules of this plan; this need. Verified by the
      self-test, ``ubc check``, ``ubc format`` and the Cypher gates.
   2. The 128 pull requests merged before, as needs, each of the 385
      decisions recorded before linked to the one that first put it on main,
      and the rule requiring the link, with its fixture; the trace as
      evidence. Verified by the same, and by counting
      decisions without the link (none) against decisions in the graph.

   **Pitfalls.**

   1. A decision whose id was added to main by two commits, moved or
      renamed, traced to the wrong pull request: the first commit on main's
      first-parent line adding its ``:id:`` line is taken, the one that
      recorded it.
   2. A merge commit whose subject names no pull request, as #2's: the
      pull request is found by its merge commit through ``gh``, not by its
      subject.
   3. A schema rule requiring the link added before the link is everywhere:
      every check fails. It comes in the second commit, with the links.
   4. Fixtures holding a decision failing the new rule for a reason not their
      own: each gets a pull request and the link, and the blessed diff is
      read line by line (``RULE_READ_THE_BLESSED_DIFF``).

   **Tests.** Each new rule and the ``issues`` pattern break once in
   ``rule_pull_request``: an id with another prefix, an id with no number, a
   decision decided in evidence, a decision decided in two pull requests,
   issues written without the repository; ``ok_pull_request`` holds a pull
   request working on two issues with a proposed and an accepted decision.
   After the second commit, a decision with no ``decided_in`` breaks the
   presence rule.

   **Most likely wrong:** a decision traced to a pull request that only moved
   it. **Cannot be verified here:** that a decision first added to main was
   also decided there, rather than in a chat before. **Most likely to
   grow:** evidence and rules linked to their pull requests as well.

.. pull_request:: Let the issue workflow's experiment try a command on its copy before it answers
   :id: PR_134
   :issues: Felix-Ruh/agconflo-issues#43

   **Scope.** The check stage's experiment step, and no other, gets ``try``
   (``DEC_ISSUE_WORKFLOW_EXPERIMENT_TRIES``), measured over a whole run on a
   fixture. The plan was written on the issue on 2026-12-18, after the
   maintainer's choice of 2026-12-17 and before plans were kept here, and is
   recorded here as it stood.

   **Build order.**

   1. The node: ``try`` in the check stage only, a ``run`` tool taking
      ``command`` on the check's copy in the stage's one container; the
      experiment's calls and prompt; ``compose.sh`` adding ``graph`` after
      ``list`` whatever follows. Verified by ``agconflo check`` of every
      stage, plain and composed with a graph, and by the check stage alone
      run on the ``wrap`` fixture on Strata.
   2. The whole run on ``wrap``, against ``EVD_NARROW_NODES_ON_A_FIXTURE``
      (16 checks, 31 attempts, 2 settling nothing), as evidence the decision
      rests on.

   **Pitfalls.**

   1. A file a ``try`` call writes stays in the copy the wired run then
      uses: so it was before Felix-Ruh/agconflo-issues#42, and the prompt
      asks for ``probe_`` names.
   2. ``compose.sh``'s exact match missing the experiment's calls, which end
      in ``try``, and the check stage refused for having no looking step: a
      prefix match.
   3. A retry naming ``try``: a retry names no tool
      (``DEC_RETRY_RESTATES_THE_ANSWER``).

   **Tests.** ``agconflo check`` of every stage, plain and composed with a
   graph; ``compose.sh``'s count of graph nodes, the experiment's included;
   the understanding stage unchanged; the whole run on the fixture.

   **Most likely wrong:** whether ``try`` lowers the attempts at all over
   one run of a sampled model. **Cannot be verified here:** a comparison
   with controlled sampling.

.. pull_request:: Give the issue workflow nodes that read and change a project's graph only through the graph
   :id: PR_133
   :issues: Felix-Ruh/agconflo-issues#44

   **Scope.** On a profile naming its graph's documents, ``read``,
   ``search`` and ``list`` refuse them (``DEC_ISSUE_WORKFLOW_GRAPH_FILES_REFUSED``)
   and the edit step changes the graph through three nodes
   (``DEC_ISSUE_WORKFLOW_NEED_NODES``, ``DEC_NEED_NODES_EDIT_BY_A_RUST_TOOL``,
   ``DEC_NEED_NODES_ANSWER_WITH_THE_CHECK``).

   The maintainer approved the plan on 2026-12-18 and put in all three
   parts offered to be cut: "yes, I approve and put all of them in".

   - The same crate applies the edit step's FIND and REPLACE edit too, in
     place of the Perl in ``lib/edit.lua``
     (``DEC_FILE_EDIT_APPLIED_BY_THE_RUST_TOOL``).
   - The workflow follows the procedure for changing a requirement
     (``DEC_ISSUE_WORKFLOW_CHANGE_PROCEDURE``, its design approved the same
     day).
   - Asked by the maintainer the same day and approved as recommended: a
     fourth node deletes a need, but only one the run inserted
     (``DEC_NEED_NODES_DELETE_ONLY_THEIR_OWN``), and a need that stood
     before the run changes only as the profile lets its type
     (``DEC_NEED_NODES_GUARD_WHAT_STOOD``).
   - A whole run on an Agconflo issue whose change touches a requirement,
     Felix-Ruh/agconflo-issues#41 unless the maintainer names another. Its
     gate is the whole commit hook, so the run takes hours. Moved to
     Felix-Ruh/agconflo-issues#45 on 2026-12-18: a decision a run records
     fails the graph check without a pull request to be decided in, and
     the maintainer ruled that the run opens its own. Asked whether this
     pull request may be merged without it, the maintainer answered "yes".

   **Build order.**

   1. The refusal by ``read``, ``search`` and ``list``. Verified by the three
      commands run in the tool image on a
      fixture with a ``docs`` folder, by a plain composition staying the
      repository's byte for byte, and by ``agconflo check`` of every stage,
      plain and composed.
   2. The crate editing a need's directive and applying a file edit, which
      it refuses under the graph's folder, with its tests in the
      workspace's suite, and ``prepare.sh`` building it into the tool image;
      ``lib/edit.lua`` applies through it. Verified by
      its tests and their revert proofs, by its binary run in the image on a
      copy of Agconflo's ``docs`` with ``ubc check`` after each change, and
      by a fixture run's edits applied as before.
   3. The need nodes: their node types and fixed commands, ``GRAPH_CHECK``,
      the prompts, ``NONE`` and the check after an edit. Verified by
      ``agconflo check`` of every stage, plain and composed, and by each
      node called through a stage.
   4. The change procedure, once approved: ``IMPACT`` and its node, the
      plan's question and its status, the planned record edits, and
      ``change-records.sh`` in Agconflo's ``GRAPH_CHECK``. Verified by
      ``agconflo check`` and by the plan stage on a task changing a
      requirement.
   5. The measurements, as evidence linked from the decisions.

   **Measured.** Reading: the understanding stage on Agconflo with
   Felix-Ruh/agconflo-issues#41's task again, against the 32 reads of the
   documents and 8 queries of ``EVD_GRAPH_NODE_ON_AGCONFLO``. Changing: the
   edit stage alone on Agconflo with three changes - a statement reworded, a
   decision inserted with its links, an evidence linked - each passing the
   graph check with no document edited as a file. Whole: the run on an
   Agconflo issue, its requirement changed through the nodes with its
   record, and the project's checks passing on the final state, now with
   Felix-Ruh/agconflo-issues#45.

   **Pitfalls.**

   1. A path reaching the folder by another spelling - ``./docs``,
      ``src/../docs``, a symlink - read anyway: normalised before the test
      (``EVD_GRAPH_FOLDER_LEFT_OUT_BY_PATH``).
   2. A folder of a like name, ``docsx``, left out with it: the exclusions
      match the folder alone (measured).
   3. An insert refused for failing a check it cannot pass yet: reported and
      kept.
   4. ubc's cache in the commit: ``docs/.ub_cache/`` is ignored by git.
   5. ubc not running without its licence, which takes the network
      (``EVD_UBC_CACHE_DOES_NOT_TRAVEL``): Agconflo's profile grants it, and
      a profile without it gets the refusal in the node's answer.
   6. ``ubc format`` changing more than the need: run on the one document,
      whose diff the answer shows.
   7. A quote, ``$`` or backtick in a value made shell: values are passed
      as arguments, never spliced.
   8. The experiment reading the documents through ``try``: accepted, the
      one step with a shell, on a copy that is thrown away
      (``DEC_ISSUE_WORKFLOW_EXPERIMENT_TRIES``).
   9. A file edit under the folder written blind, now that the step cannot
      read it: refused when it is applied.

   **Tests.** Positive: each node changes exactly what it names, ``ubc
   check`` passes once a need is whole, ``read``, ``search`` and ``list`` work
   as before outside the folder, and a plain composition is unchanged.
   Error paths, each because a hole in it is the issue again or a broken
   graph:

   - ``read`` refuses ``docs/x.rst``, ``./docs/x.rst``,
     ``src/../docs/x.rst`` and a symlink into ``docs``;
   - ``search`` and ``list`` refuse ``docs`` and leave it out of ``.``, but
     not ``docsx``;
   - ``need_set`` refuses an unknown id, an id found twice and a line end in
     ``statement``, leaving the file byte for byte;
   - ``need_insert`` refuses an id that exists and an unknown ``after``;
   - ``need_link`` adds a target already there only once;
   - a value with quotes, ``$``, backticks and ``'`` arrives byte for byte;
   - a file edit under ``docs`` is refused when it is applied;
   - ``GRAPH_FILES`` without ``GRAPH`` ends the run with status 2 before
     anything runs.

   **Most likely wrong:** the crate's reading of directive layouts beyond
   those its tests hold, and whether the local model makes a change of
   several calls right. **Cannot be verified here:** that a small model
   gives each row of an impact analysis a verdict worth reading.
   **Most likely to grow:** the procedure for changing a requirement.
   **Estimate:** 6-7 h to build, a new crate with its markers and tests
   among it, about 1 h of stage runs, and the whole run on Agconflo, hours
   of waiting.

.. pull_request:: The issue workflow's work on issue 41
   :id: PR_138
   :issues: Felix-Ruh/agconflo-issues#41

   The plan its run made, as the plan stage wrote it::

       APPROACH: Make `counted` in crates/agconflo-runner/src/runner.rs (used by `resume_in` and `answer_in`) price every record under the record's `.invoked/` folder as well as the top record, and record a ceiling-cut call's model and tokens with its `failed` event (charged in `asked` in crates/agconflo-lua/src/host.rs, written and replayed in crates/agconflo-core/src/record.rs) so a resumed run's counted spend covers what invoked runs and failed-at-ceiling calls spent.
       REJECTED:
       - Storing the run's total in the top record or a sidecar instead of pricing `.invoked/`: it duplicates a figure the invoked records already fix, so total and records can disagree; records on disk from earlier builds carry no figure, so the runs that overspent still resume uncounted; and it freezes prices at the stop rather than re-pricing at the mapping in force now.
       - Pushing the walk into `tokens_in` so the top's tokens cover invoked exchanges: every reader then sees the whole tree, so host.rs's replay arms (718, 721) count an invoked run twice — in its own record and again in its parent's; record.rs would have to know the runner's `.invoked/` layout; and a record's 'own exchanges' would silently change meaning.
       - Recording the cut call's cost in a separate entry — a synthetic exchange or a new `charged` event — rather than with its `failed` event: one call's facts then live in two entries kept or lost apart; a synthetic exchange replays as a call answered from the record, so host.rs:718 counts it again; a new event kind is invisible to readers of `failed` (record.rs:509), dropping the charge again.
       CHANGES:
       - crates/agconflo-lua/src/host.rs: in `asked`'s `ModelFailure::Ceiling` arm (~line 943), alongside charging `roster.spend(price.of(*tokens))`, keep the model's name and the provider-reported tokens (only when there are any) in a new field on `Calls` (line 298), so what the cut call cost survives the script's end.
       - crates/agconflo-lua/src/host.rs: in `perform` (~line 440), once `outcome` is settled as a `ScriptFailure`, put the kept model and tokens into `performing` as a new field (struct `Performing`, line 365) so `perform_activation` can hand them to the run; still no exchange is made for the cut call.
       - crates/agconflo-lua/src/scripted.rs: in `perform_activation` (~lines 608–639), return the model and tokens from `host::perform` together with the failure so the caller can pass them on; extend `serve`'s call-activation branch (~line 692) to pass them down, since a cut call may fail a call's own activation.
       - crates/agconflo-core/src/run.rs: add the cut call's model and tokens to the `Event::Failed` variant (line 1194) and to `take_failure`/`refailed` (lines 1447–1497) so a replayed failure keeps them, and add a `Run::recorded_failed` beside `refailed` that hands them back to the scripted driver.
       - crates/agconflo-core/src/record.rs: in `written_event`'s `Event::Failed` arm (line 809), write `model` and `tokens` beside `failed` and `inputs` when the failure came from a call cut at its model's ceiling, as the exchange arm (lines 776–794) writes them.
       - crates/agconflo-core/src/record.rs: extend `Happened::Failed` (line 913), its reading at lines 1215–1227 (allowing the optional `model`/`tokens` keys past the `only` check), and the replay arm at line 509 to hand the kept model and tokens to the run, so they are not lost across a resume.
       REQUIREMENTS:
       - CREQ_RUNNER_COUNTS_RECORDED_SPEND: the plan prices records under `<record>.invoked/` too, so its "not counted here" clause is changed by the edits, wrong against its parent
       - DEC_CEILING_REACHED_FAILS: the plan writes the cut call's model and tokens with its `failed` event and replays them, so "does not count it again" is changed by the edits, wrong against its parent
       - TRACE_RECORD_VERSION: records now carry `model`/`tokens` beside `failed`, keys its pinned decisions do not name and no version bump is planned, so "Records at version 13" is changed by the edits, wrong against its parent
       POSITIVE:
       - resumed_run_counts_what_its_invoked_runs_spent: a finished top record of a parent whose middle step invokes a child, the child's record under `<record>.invoked/`, a priced fake model and a limit the top record alone stays under but both together pass; runs `resume_in` and `answer_in` over it; checks counted sums both records, not 0, and the run stops at the limit.
       - resumed_run_counts_a_call_cut_at_its_ceiling: a scripted run whose only call is cut at the model's ceiling, charged in `asked` and kept as `failed = "<type>"` with no exchange; the record is written and replayed (once with no tokens reported), then `resume_in` runs; checks the `Failed` event carries `model` and `tokens` (omitted when none), replay keeps them, and counted covers that cost.
       - resumed_run_counts_invoked_runs_with_a_kept_failure: a parent invoking two children under one `.invoked/` folder — one with a priced exchange, one whose only call is cut at its ceiling and kept as a failure — and a top record with no exchanges; a limit passed only if all is counted; runs `resume_in`; checks counted is the sum with nothing counted twice.
       CATCHING:
       - counted_prices_invoked_records: throwaway runner test as the experiment set up — a workflow whose middle step invokes a child asking a model priced a million for a million tokens (1 request, cost 2), run to a finished top record with its <record>.invoked/ beside it, then replayed through resume_in; checks counted returns 2, today it returns 0.
       - counted_prices_failed_ceiling_call: runner test — one priced call asking past its model's ceiling, cut so the item is kept as failed with no exchange anywhere, then the run resumed so counted runs; checks counted returns that call's priced cost, taken from the model and tokens the failed item now carries, instead of today's 0.
       - resumed_limit_covers_invoked_spend: workflow with a spending limit equal to what its invoked child spends, stopped after that spend, then driven through resume_in and answer_in; checks the meter already reads the limit on entry, so no further model request is made and the run stops, where today counted gives 0 and it asks again.
       NEGATIVE:
       - resumed_run_refuses_unknown_invoked_model: a finished run holding a priced top exchange, an invoked sibling naming a model the mapping lacks and another sibling that cannot be read; answer, resume; both refused as an unknown model with the same error, nothing sent, records untouched; the unreadable one adds nothing; once defined both price and the resume is held to their total.
       - counted_prices_invoked_records_once: a finished run whose top and two invoked records hold priced exchanges, one on a model its role now prefers free, plus a kept ceiling-cut failure with model and tokens; counted, answer, resume, spent_by; each record priced once, cut call counted and not doubled, free model not costed or refused, and the total equals spent_by.
       - kept_failure_without_model_or_tokens: a record whose kept item carries failed = with no model and no tokens, one a ceiling cut that reported none and one a plain non-call failure; resume; the failures replay as the same types and fail as before, nothing counted for them, no missing-key error, the record reads back unchanged, spend only its own exchanges plus invoked records.
       PITFALLS:
       - A resumed or answered run is refused SpendLimit though it was within its limit live: the cut call's tokens are counted twice, from the new model/tokens on the failed event and again from an exchange still written for it or recounted on replay, or the .invoked/ walk prices one record twice — a nested folder and its parent's listing both walked.
       - The gap stays open: Calls and Performing keep only one model-and-tokens pair and the tokens are threaded only through serve's call-activation branch, so several ceiling-cut calls, or a cut failing a node's or item's activation rather than the call's own, record one cut call or none — counted reading only exchanges — and the resumed run spends past its limit again.
       - The .invoked/ walk counts records that are not this run's — a stale, overwritten or foreign file left in the folder, or one belonging to another item — inflating the total and refusing a resume that should go through, while a missing or unreadable invoked record adds nothing, so the total matches neither the truth nor spent_by's figure.
       - counted's unknown-model refusal now fires on invoked records, so a run whose finished invoked workflow used a model the current mapping lacks (or whose invoked record is tokenless or stale) can no longer be resumed or answered at all, where before the top record alone priced fine and the run went on.
       - The kept failure's identity is lost or duplicated: if the widened Failed reading rejects the new model/tokens keys on older records, or a replayed failure drops its type or is re-recorded as fresh by take_failure/refailed/recorded_failed, failed-item counts, the top's spent = "8" and how the run ends all shift — a run that used to resume becomes NodeFailed.
       ASSUMED:
       - A call stopped at its model's ceiling hands its model and the provider-reported tokens from `asked`'s ceiling arm through `perform`/`perform_activation`/`serve` into the `Event::Failed` it raises — whether that failure is a script item's activation or a call activation's own — so the run's record ends with a `failed` line naming that model and holding those tokens.
       - A record whose `failed` line carries the extra `model` and `tokens` keys still reads back whole, a failure line written without them still reads as it does today, and the key check at record.rs 1215–1227 is the only gate that would have rejected them.
       - Every model named by an invoked record's exchanges, and the model kept for a ceiling-cut call, is one the mapping used at resume defines, so pricing them adds their cost instead of ending the resume or answer in the refusal an unknown recorded model draws.
       - Walking `<record>.invoked/` finds every run that was charged, including runs those invoked runs themselves invoked, and none of that money is already carried in the top record's `Elsewhere` count or `spent`, so counting the folder adds the missing spend exactly once.

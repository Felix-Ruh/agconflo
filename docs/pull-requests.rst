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

.. pull_request:: Close three holes of the graph-files hook: searches from above, a pattern named docs, the metamodel's files
   :id: PR_137
   :issues: Felix-Ruh/agconflo-issues#26, Felix-Ruh/agconflo-issues#27, Felix-Ruh/agconflo-issues#30

   **Scope.** The hook guarding the graph's documents
   (``DEC_GRAPH_FILES_GUARDED_BY_A_HOOK``) refuses what reads them and
   nothing else (``EVD_GRAPH_FILES_HOOK_HOLES_REMEASURED``):

   - a recursive search from a folder holding ``docs/`` is refused unless
     it leaves ``docs/`` out, and ``xargs`` or ``find -exec`` handing paths
     to a reading tool is judged too
     (Felix-Ruh/agconflo-issues#26);
   - a search tool's pattern and an option's value are no paths, so the
     pattern ``docs`` and ``--exclude-dir=docs`` pass
     (Felix-Ruh/agconflo-issues#27, and the false refusal of an exclusion
     measured while planning);
   - the metamodel's own files, ``schemas.json``, ``ubproject.toml`` and
     ``test-runs.json``, may be read and searched by shell, as the rule's
     ``.rst`` file says (Felix-Ruh/agconflo-issues#30).

   **Build order.**

   1. Patterns and option values: the first word after a search tool that
      is not an option is its pattern, unless ``-e``, ``--regexp``, ``-f``
      or ``--file`` gives it; ``sed``'s and ``awk``'s script likewise; an
      option's value counts as a path only for an option that names a file.
      Verified by planted calls in the self-test.
   2. Searches from above: ``grep -r``, ``rg``, ``ag``, ``ack`` and ``git
      grep`` on a folder holding ``docs/``, the call's own folder where no
      path is given, are refused unless they exclude it in the tool's own
      way; ``xargs`` running a reading tool is refused; ``find`` running one
      by ``-exec``, ``-execdir`` or ``-ok`` from a folder holding ``docs/``
      unless it prunes it. Verified by planted calls.
   3. The metamodel's files: a path under ``docs/`` naming a file whose name
      does not end in ``.rst`` is no document of the graph; a folder there,
      or a glob not ending in such a file's ending, still is; the same for
      Grep; ``DEC_GRAPH_FILES_GUARDED_BY_A_HOOK`` worded to the rule's
      ``.rst`` file. Verified by planted calls.

   **Pitfalls.**

   1. A pattern given by ``-e`` while the first word is a path, ``grep -e x
      docs/a.rst``: that word stays a path.
   2. ``--file=docs/x.rst``, a pattern file read from the graph: an option
      naming a file keeps its value a path.
   3. ``--exclude-dir=docsx`` or ``-g '!docs/a'`` excluding something else:
      only the whole folder counts as left out.
   4. ``cat docs/*``: a glob that does not end in another file's ending is
      the folder, refused.
   5. ``ls docs/process``: ``ls`` reads no file and stays allowed;
      ``cat docs/process``, a folder, stays refused.
   6. A search of code through ``xargs``, ``git ls-files crates | xargs grep
      x``, refused: one reworded command, ``grep -r x crates``, against a
      read the hook cannot see.
   7. ``git grep x -- crates``: a pathspec keeping it to code passes.

   **Tests.** Positive: searches of ``crates``, the pattern ``docs`` in
   ``.claude/settings.json``, ``grep -r x . --exclude-dir=docs``, ``rg x -g
   '!docs'``, ``git grep x -- ':!docs'``, ``grep`` and ``python3`` on
   ``docs/schemas.json``. Error paths, each a read of the graph the hook
   lets through today or would after a careless change: ``grep -r x .``,
   ``grep -r x`` from the root, ``rg x``, ``ag x``, ``git grep x``, each
   from the root and from a folder above a clone; ``xargs grep``; ``find .
   -exec grep``; ``grep -e x docs/a.rst``; ``grep --file=docs/x.rst x
   crates``; ``--exclude-dir=docsx``; ``cat docs/*``; ``cat docs/process``.

   **Most likely wrong:** a tool's option that takes a value read as the
   pattern, shifting the pattern onto a path. **Cannot be verified here:**
   every option of every tool. **Most likely to grow:** the list of tools,
   as agents use others. **Estimate:** 2-3 h.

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

.. pull_request:: Let the issue workflow file the defects it finds and does not put right
   :id: PR_136
   :issues: Felix-Ruh/agconflo-issues#46

   **Scope.** A run on an issue files each defect it confirms and does not
   put right as an issue of its own, after searching the tracker for it,
   and names the issues it filed in its pull request
   (Felix-Ruh/agconflo-issues#46). A run given a task file files nothing
   and lists them in its report, as today. Builds on
   Felix-Ruh/agconflo-issues#45: the tracker and the pull request.

   The maintainer's words of 2026-12-18: "also file that the workflow
   probably misses logic for filing found issues (which also need to be
   filed correctly with gathering and validating the issue context, similar
   to how the EpubTTS issues usually get created by the agent automatically
   and filed when fining any)".

   **Build order.**

   1. Each confirmed suspicion checked again on a copy of the base, the
      code before the change: confirmed there too, it is older than the
      change and is filed, not put right, unless the task asks for it;
      confirmed only after the change, it is put right as today, and filed
      when past the cap of five. Verified by the stand-in ``agconflo`` on
      a tiny project and by the check stage live on run 43's byte-width
      suspicion, which predates its change.
   2. For each finding to file: a step naming the words to search the
      tracker for; the profile's ``TRACKER_SEARCH`` command run on them by
      ``run.sh`` on the host; a step judging the issues found, answering a
      number or ``NEW``; then the title and the body in the profile's
      ``ISSUE_FORM``, from the claim, the experiment's real output and where
      the run met it. Verified by ``agconflo check`` and the steps live on
      run 43's sixth confirmed finding.
   3. Filing, wired in ``run.sh`` with the host's login: the profile's
      ``FILE_ISSUE`` command, at most three a run; the numbers, new or
      found, in the report and in the pull request's description. Verified
      by the stand-in with a stand-in ``gh``.
   4. ``WORKFLOW_ISSUE``'s text, and the body of
      ``RULE_ISSUES_IN_THE_PRIVATE_REPOSITORY``, which says a step of a
      workflow files none; the whole run of Felix-Ruh/agconflo-issues#45
      shows it where it finds anything.

   **Pitfalls.**

   1. A defect filed twice by two runs or an agent: the search comes first,
      and a match is named, not filed again.
   2. A suspicion confirmed by an experiment that tests the wrong thing,
      filed as fact: the issue quotes the experiment's command and output,
      so a reader can see what was shown.
   3. The tracker flooded by one run: three at most, the rest in the
      report.
   4. A defect older than the change put right inside it, widening the
      change (run 43's byte widths): the base check tells the two apart.
   5. The base copy left behind or written to: a worktree of the clone at
      the base, read-only to the check's copy, removed with the run.
   6. A model given the tracker's login: searching and filing are wired in
      ``run.sh`` on the host (``DEC_ISSUE_WORKFLOW_LOGINS_WIRED``); a model
      only writes the search words and the issue's text.

   **Tests.** Positive: a finding older than the change filed and not put
   right; one past the cap filed; a match found and named. Error paths:

   - the search finding the same defect: no issue created, the number named;
   - a refuted suspicion: nothing filed;
   - a fourth finding: kept in the report only;
   - filing refused by the tracker: the run goes on, the report says so;
   - a task-file run: no search, no filing.

   **Most likely wrong:** the local model's judgement that two reports are
   the same defect. **Cannot be verified here:** a body worth the
   maintainer's reading before a real run files one. **Most likely to
   grow:** what else a run files, such as a limit of the workflow it met.
   **Estimate:** 3 h to build, after Felix-Ruh/agconflo-issues#45.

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

.. pull_request:: Let the issue workflow open, push to and never merge its own pull request
   :id: PR_135
   :issues: Felix-Ruh/agconflo-issues#45

   **Scope.** Started on an issue by its number, the issue workflow needs no
   agent after that (Felix-Ruh/agconflo-issues#45): it reads the issue from
   the tracker, decides whether it changes the repository, and if so opens
   one draft pull request, plans in its need, records its decisions in it,
   pushes to its branch and never merges. A run given a task file, as the
   fixtures and a round's run are, opens and pushes nothing, as before.

   The maintainer's words of 2026-12-18, on an agent opening the pull
   request for a run: "You shoudln't be involved. I think it should have a
   decision step in the beginning if a PR is needed (alsways is if there are
   changes done; so it should just decide: do I want to edit stuff in the
   repo?) and then one PR is opened automatically and is used for the
   workflow run." and "also, that workflow may also push to the branch of
   the PRs, but may not merge".

   Moved here from ``PR_133`` the same day: the whole run on an Agconflo
   issue, its requirement changed through the need nodes with its record.

   **Build order.**

   1. ``--issue N``: the profile's ``TRACKER`` command prints the issue,
      which becomes the task; a profile without it ends the run with status
      2. Verified by a stand-in ``agconflo`` on a tiny project, and by
      Agconflo's command reading Felix-Ruh/agconflo-issues#41.
   2. The ``decide`` stage after the reproduction: ``CHANGE`` or ``NONE``
      with why; ``NONE`` ends the run with the new status 8 and opens
      nothing. Verified by ``agconflo check``, the stand-in, and the stage
      live on the ``wrap`` fixture's inputs and on a task already done.
   3. The pull request: the branch, the open commit, the draft, the plan in
      its need, the sentence giving each decision its pull request, the
      final commit, title, description and ready, and the comment when the
      run fails after opening. Verified by the stand-in with a local bare
      repository as the remote and a stand-in ``gh`` recording each call.
   4. ``RULE_WORKFLOW_RUN_NEVER_PUSHED`` and
      ``DEC_WORKFLOW_RUN_COMMITS_UNSIGNED`` reworded to the maintainer's
      ruling (``EVD_ONLY_MAIN_REQUIRES_SIGNATURES``), with
      ``WORKFLOW_ISSUE``'s text.
   5. The whole run on an Agconflo issue by its number, as evidence.

   **Pitfalls.**

   1. Two runs on one issue opening two pull requests: a run whose branch
      or open pull request for the issue exists ends with status 2 before
      any stage.
   2. A push refused after hours of work: the push and ``gh`` logins are
      tried at the start, status 2 before any stage.
   3. The final commit rewriting pushed commits: it is squashed onto the
      plan's commit, not onto the base, so each push is a fast-forward.
   4. The plan's layout lost, its lines and dashes run into one paragraph
      by the markup: it goes in as a literal block. A lone ``*`` or
      backtick breaks nothing (``EVD_PLAN_TEXT_STANDS_IN_A_NEED``).
   5. The need's title apart from the pull request's: both are set from the
      message stage's subject in the final commit.
   6. A model given the credentials: pushing and ``gh`` are wired in
      ``run.sh`` on the host; no tool a model calls reaches them.
   7. The issue text steering the run: the tracker is private and written
      by the maintainer and agents; the text is the task, as a task file is.
   8. ``main`` moving during an hours-long run: the pull request may need a
      rebase, which the run does not do.

   **Tests.** Positive: the calls in order on the stand-in (the probes,
   push of the open commit, ``gh pr create --draft``, push of the plan,
   push of the work, title, description, ready); a task-file run making no
   push and no ``gh`` call. Error paths, each because it is where a run
   opens what it should not or loses what it made:

   - ``--issue`` with a profile lacking ``TRACKER`` or the pull-request
     keys: status 2 before any stage;
   - the branch or an open pull request for the issue exists: status 2,
     nothing pushed;
   - the push URL refused at the start: status 2, no pull request;
   - ``NONE`` from ``decide``: status 8, no push, no ``gh`` call;
   - a stage failing after the opening: one comment with the result,
     nothing more pushed, the pull request still a draft;
   - a status 7 after the opening: the comment asks the maintainer.

   **Most likely wrong:** the local model's ``NONE`` on a task that does
   need a change. **Cannot be verified here:** GitHub's side before the
   whole run; the stand-in shows the calls, not their answers.
   **Most likely to grow:** what happens on review: the maintainer's
   approval accepting the run's decisions, and a run answering review
   comments. **Estimate:** 3-4 h to build, the whole run hours of waiting.

.. pull_request:: Have a plan name a changed requirement's reason so that the issue workflow reads it right
   :id: PR_142
   :issues: Felix-Ruh/agconflo-issues#48

   **Scope.** The plan stage's ``requirements`` step asks each item to end
   in PARENT, WRONG or NEITHER, and nothing checks that it does; ``run.sh``
   then stops with status 7 on any item holding ``NEITHER`` or neither
   ``PARENT`` nor ``WRONG`` in capitals. So the whole run on
   Felix-Ruh/agconflo-issues#41 stopped on items ending "wrong against its
   parent" (``EVD_WHOLE_RUN_ON_ISSUE_41``). The ``list`` form of
   ``lib/ask.lua`` is given the words its items must end with and asks
   again where one does not, and ``run.sh`` reads that last word alone
   (``DEC_ISSUE_WORKFLOW_REASON_AS_LAST_WORD``). Out of scope: a step of its
   own for each requirement's reason, which the one workflow replacing the
   chained stages is to settle with the maintainer
   (``RULE_UNIFIED_WORKFLOW_PLANNED_TOGETHER``).

   **Build order.**

   1. ``forms.list`` takes ``ends``, the words an item must end with,
      matched as written after a closing full stop and emphasis are
      dropped: an item ending otherwise is refused naming the words, and
      asked again as any refused answer is. The ``requirements`` step names
      PARENT, WRONG and NEITHER. Verified by a one-step workflow against a
      stub model server, as ``EVD_RETRY_RESTATE_CHECKED`` was.
   2. ``run.sh`` reads each requirement's last word: NEITHER, or any word
      but PARENT and WRONG, ends the run with status 7; NEITHER within an
      item's text no longer does. Verified by the stand-in ``agconflo``.
   3. ``WORKFLOW_ISSUE``'s text on the step and the check.

   **Pitfalls.**

   1. The word written "WRONG." or "**WRONG**": read bare, the stop and the
      emphasis dropped, its case kept.
   2. Another list step refusing what it took before: ``ends`` is read only
      where a step names it.
   3. A model that never writes the word in capitals: the step fails after
      its five tries (``DEC_ISSUE_WORKFLOW_FIVE_TRIES``) and the run with
      status 1, telling its draft, rather than stopping for the maintainer
      on a question the model never put.

   **Tests.** Positive: items ending PARENT, WRONG and NEITHER read as
   written; a plan naming only PARENT and WRONG going on to the edits.
   Error paths, each because it is how a run stops wrongly or goes on
   wrongly:

   - an item ending "wrong against its parent", the run on issue 41's,
     refused, and its retry ending WRONG kept;
   - an item ending "neither" in lower case refused, not read as a stop or
     as no reason;
   - NEITHER within an item ending PARENT: the run goes on;
   - five unusable answers: the step fails with the last fault;
   - a last word other than the three reaching ``run.sh``, as a plan
     written by hand could: status 7, as today.

   **Most likely wrong:** whether the local model, told again, writes the
   word in capitals. **Cannot be verified here:** a whole run reaching the
   edits, which the next run on an issue shows. **Most likely to grow:**
   other list steps whose items end in a keyword. **Estimate:** 1.5-2 h.

.. pull_request:: Have a model call survive a connection the model's server drops
   :id: PR_143
   :issues: Felix-Ruh/agconflo-issues#47

   **Scope.** The first run on Felix-Ruh/agconflo-issues#41 lost a stage of
   36 minutes to one model call that got no answer while the local model
   was starting (``EVD_MODEL_CALL_FAILED_DURING_A_START``). A start alone
   does not fail a call (``EVD_COLD_START_ANSWERED``), and the failure's
   message does not say what did (``EVD_MODEL_FAILURE_WITHOUT_ITS_CAUSE``).
   So: a request that got no response is sent again after 5, 15 and 45 s,
   to a priced model only where it could not be sent
   (``DEC_MODEL_REQUEST_TRIED_AGAIN``); a failed call's message gives its
   causes (``DEC_MODEL_FAILURE_GIVES_ITS_CAUSES``); each failed try is
   written to standard error and not recorded
   (``DEC_MODEL_FAILED_TRY_REPORTED``). New requirements, no existing one
   changed: a feature requirement under ``STKH_ENGINE_FROM_WORKFLOW_NEEDS``
   and a component requirement of ``COMP_MODEL_ROSTER`` beside
   ``CREQ_ROSTER_PROVIDER_FAILURE``, which still holds for a call failing
   after its tries.

   **Build order.**

   1. The causes: ``ModelFailure::Provider``'s message walks its error's
      sources. Verified by a roster test against a port nothing listens on,
      the message naming the refusal.
   2. The tries, in ``Roster::send_to`` and ``Roster::decide``: a failure
      with no status whose source is a transport error is tried again after
      the waits, the waits a field of the roster that tests set to
      milliseconds; a priced model only on a refused connection. Verified
      by roster tests against a stub server.
   3. The requirements, their markers and ``WORKFLOW_ISSUE``'s text; and
      the one-step workflow against a server closing its first connection.

   **Pitfalls.**

   1. A request charged twice: a priced model is tried again only where
      the connection was refused, before anything was sent.
   2. A provider's refusal tried again: anything with a status, a 400 for
      length or a 500, fails as before; too long keeps its own path.
   3. A run hanging on a server that is gone: three tries, 65 s of waits,
      then the call fails with its causes.
   4. The waits slowing the tests: they are the roster's to set.
   5. The error's type: ``genai`` wraps ``reqwest``'s error, found by its
      sources; one ``reqwest`` in ``Cargo.lock``, so its type is the
      roster's own.

   **Tests.** Positive: a server refusing, then answering: the call
   answered on its second try, one line on standard error. Error paths,
   each because it is how a call fails wrongly or charges twice:

   - a server closing the connection on its first request, then answering:
     answered, an unpriced model;
   - the same for a priced model: fails at once, nothing sent again;
   - a 500 and a 400: no second request;
   - nothing listening ever: four requests, then the failure with its
     causes;
   - a decision's request refused once: answered on its second try.

   **Most likely wrong:** whether the failure on issue 41 was a transport
   error at all; the causes will say the next time. **Cannot be verified
   here:** that failure itself, which did not happen again. **Most likely
   to grow:** a stopped model's start, should one take longer than 65 s.
   **Estimate:** 2-3 h.

.. pull_request:: The issue workflow's work on issue 41
   :id: PR_145
   :issues: Felix-Ruh/agconflo-issues#41

   The plan its run made, as the plan stage wrote it::

     APPROACH: Extend `counted` in `crates/agconflo-runner/src/runner.rs` to price and sum tokens from every record under the run's `<record>.invoked/` folder as well as the top record, and in `crates/agconflo-lua/src/host.rs` with `crates/agconflo-core/src/record.rs` store the charged model and tokens alongside a ceiling-failed call's kept `failed` so `tokens_in` finds that spend when the record is replayed.
     REJECTED:
     - Carry a run-level spend total, charged on every call (invoked runs included) and restored on resume/answer instead of pricing tokens from records: it caches what records already fix, goes stale when a run stops mid-call or an invoked run never finished, freezes write-time prices, leaves no model names for the unknown-model refusal, and older records carry no total.
     - Push the traversal into record loading, making opening a record open `<record>.invoked/` recursively so `tokens_in` covers invoked runs for every caller: it is re-exported from core and pinned by `tokens_kept`/`model_kept` over one record's own exchanges, so every reader would count invoked spend as the record's, and the runner's "unreadable record adds nothing" rule would leak to importers.
     - Record a ceiling-cut call as a real `Happened::Exchange` with its partial response, not as model and tokens beside `failed`: exchanges replay into the conversation and go to the Lua script, so a call that never answered would be fed forward as if it had, it would rewrite the exchange vectors `tokens_kept` pins, and `failed = "<type>"` would stop meaning the call produced nothing usable.
     CHANGES:
     - crates/agconflo-runner/src/runner.rs: `counted` (640) now prices and sums tokens from the top record and every record under `<record>.invoked/`, any depth, into `roster.spend`, refusing undefined models; unreadable records still add nothing; `resume_in`/`answer_in` pass the record's path too; doc comment (636) covers the invoked records.
     - crates/agconflo-core/src/run.rs: `Event::Failed` gains optional charged model and tokens; `fail_item` takes them, `take_failure` logs them with the failure, `refailed` takes them back, so a replayed ceiling-failed call keeps its charge in the record rewritten after it.
     - crates/agconflo-core/src/record.rs: the `failed` event writes the charged model and tokens beside `failed`/`inputs` (808) and the marker names them; `event` (1215, `Happened::Failed` 913) reads them and replays via `refailed` (509), so the spend survives every resume and the record handed on.
     - crates/agconflo-core/src/record.rs: `tokens_in` (603) also lists each kept failure's charged model with its tokens, in event order beside the exchanges, so `counted` finds that spend on replay; its doc comment (600) now says the record's exchanges and its kept failures' charged calls.
     - crates/agconflo-lua/src/host.rs: in `asked`'s ceiling-failure branch (934-945) keep charging `roster.spend(price.of(*tokens))` and send the charged model and those tokens with the `ModelFailed(Ceiling)` it reports, so the run keeps the cost with the failure; fix the branch's comment: the cost is kept with the failure.
     - crates/agconflo-lua/src/scripted.rs: `taken_as_declared` (905) takes the charged model and tokens out of a `ModelFailed(Ceiling)` failure that has them and passes them to `run.fail_item`, so a kept failure is recorded with what the call cost.
     REQUIREMENTS:
     - CREQ_RUNNER_COUNTS_RECORDED_SPEND: its clause that an invoked run keeps its exchanges in its own record and those are not counted here, which the edits drop in favour of counting every record under `<record>.invoked/`, is false against its parent FEAT_PRICED_CALLS_BOUNDED, whose budget covers the whole tree and counts the calls of an earlier start or resume WRONG
     - DEC_CEILING_REACHED_FAILS: the edits record a ceiling-cut call's charged model and tokens with its kept failure so a resumed run counts that spend, against the clause that the call leaves no exchange and a resumed run does not count it again, yet it derives from no parent and can only be changed by a superseding decision NEITHER
     POSITIVE:
     - resume_counts_what_an_invoked_run_spent: top workflow's middle step invokes a child making one call to a model priced 1 per million with 1M tokens in (cost 2), stopped after records are written; run resume_in; counted walks <record>.invoked/, prices the child's exchange, so roster.spend is 2, not today's 0, and a limit below it holds the resume.
     - resume_counts_invoked_records_at_any_depth: same harness with three workflows so the priced call sits two folders under the top one; run resume_in; counted recurses through the invoked records to find it and prices it into roster.spend, so a walk one level deep fails.
     - resume_counts_a_kept_ceiling_failure: an item asks past its model's ceiling, the host charges roster.spend(price.of(*tokens)) and reports ModelFailed(Ceiling) with that model and those tokens, kept by fail_item; stopped; run resume_in; tokens_in lists the charge beside exchanges, counted adds it once, a second resume gives the same figure, and the record handed on keeps it.
     CATCHING:
     - resume_counts_invoked_spend: scratch run whose top step invokes a workflow asking a 1,000,000-priced model with a stub answering once, so run.toml.invoked/ holds the tokens; runs start then resume with the resumed cap below that spend; checks counted spend equals the invoked record's spend and resume stops as exceeded, not Completed.
     - kept_failed_call_cost: record where a call hit its model's ceiling and its activation failed, so the item keeps failed = "<type>"; runs tokens_in over that record once host.rs and record.rs store the charged model and tokens beside failed; checks tokens_in yields that model with its input and output tokens, not an empty list.
     - resume_stops_on_kept_failed_cost: run whose only recorded spend is a kept ceiling-failed call priced above the resumed run's limit; runs resume with a stub that answers only if called; checks resume reports exceeded limit and makes no stub request, where today the uncounted cost lets it proceed.
     NEGATIVE:
     - unknown_recorded_invoked_model_refused: A finished record whose top record names only mapped models and whose nested <record>.invoked/x.invoked/y.toml names an unmapped one; a limit above what readable records cost. Resume it, then answer a fresh copy. Both refuse with the top record's unknown-model error, ask no model, leave roster.spend and the record untouched.
     - unreadable_invoked_record_counted_nothing: A record with priced top exchanges; its <record>.invoked/ holds one readable priced record, one unparseable file, one unlistable folder. Resume/answer it via counted. The bad file and folder add nothing, raise nothing (no refusal, folder not read as a record); the sum is top plus the readable record only, and the run goes on.
     - kept_failure_charge_counted_once: A record of a ceiling-cut kept failure charged with model and tokens, with a tokenless exchange, an outgrown tokenless model and an uncharged failure; and a twin. tokens_in on the first, counted on the second; then resume and answer the twin. The charge is listed once in event order, others as tokens_kept/model_kept pin, no error, still once after each rewrite.
     PITFALLS:
     - Optional charged model and tokens at every link (Event::Failed, fail_item, take_failure, refailed, the write, the marker, the read) mean a missed or None link compiles silently, so a record rewritten after a later resume drops the charge and the next resume counts that spend as zero again, with no pin exercising a failure surviving a rewrite.
     - Records written before the change hold a bare failed = "<type>" with no charged fields, so if the new marker grammar or resume validation is strict those records become unreadable and add nothing, so the whole record's exchanges vanish from the resumed count (or resume is refused) and existing runs with kept ceiling failures still overspend.
     - counted now opens records it never opened and refuses undefined models, so a run whose invoked record or kept failure names a model the current mapping no longer defines is refused on resume/answer where it previously completed, and an unreadable invoked record silently adds nothing, reopening the overspend.
     - The invoked folder is derived from the record path (<record>.invoked/ vs kept.toml.record.invoked/), so getting the suffix, extension stripping or any-depth recursion wrong, or picking up stray files or the top record itself, makes the walk silently find nothing and counted still gives 0, or counts spend that was never made.
     - tokens_in is re-exported as spent_in/budget_in and its result silently carries kept failures' tokens with no signature change, so other importers see more than exchanges: a displayed or budget-checked spent changes value and a consumer comparing it with the host's charge can double-count, while pinned totals and the CLI's spent = "8" / "record unchanged after resume" break.
     ASSUMED:
     - Resuming a record whose invoked runs are themselves nested finds every `<record>.invoked/` record at any depth and `counted` sums their tokens, not just the one level the probe wrote.
     - The tokens and model a ceiling failure was charged with travel from `asked`'s failure branch out to `scripted.rs`'s `taken_as_declared` and are written into the record's kept `failed` event, so a replayed record's `tokens_in` lists that call's tokens.
     - The ceiling branch at host.rs 934-945 is the only place a priced call is charged and then kept without an `Exchange`, so no other kept-failure path still loses spend from a resumed count.
     - Widening `Event::Failed`, `fail_item`, `take_failure` and `refailed` in run.rs to optional charged model and tokens compiles across the workspace with no caller outside the listed files needing an edit.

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

.. pull_request:: Remove sandbox volumes, name nested workflows by their files, give Docker tests a minute
   :id: PR_144
   :issues: Felix-Ruh/agconflo-issues#34, Felix-Ruh/agconflo-issues#28, Felix-Ruh/agconflo-issues#14

   **Changed after the approval.** The form of a failure's names, asked again
   once ``EVD_CHECK_NAMES_THE_JOINED_PATH`` showed the reason it was approved
   for false (``DEC_INVOKED_NAMED_BY_ITS_FILE``); the third commit built
   before the second, which waited on that question; and
   Felix-Ruh/agconflo-issues#14 left open, its test found to stall rather
   than run slow (``EVD_TEXT_KEPT_EXACTLY_STALLS``), which the minute does
   not cure.

   **Scope.** Three defects analysed as one batch.
   Felix-Ruh/agconflo-issues#34: ``Sandbox`` removes its containers with
   ``docker rm -f`` and no ``-v``, so each Docker engine, tests' and runs'
   alike, leaves its ``/var/lib/docker`` volume behind, against
   ``CREQ_SANDBOX_ENGINE_REMOVED`` (``EVD_ENGINE_REMOVAL_LEAVES_ITS_VOLUME``).
   Felix-Ruh/agconflo-issues#28: a failure through invoked workflows names
   each by its path as the naming manifest wrote it
   (``EVD_NESTED_FAILURE_NAMES_PATHS_AS_WRITTEN``); it names each by its file,
   from the folder of the run's first manifest, instead
   (``DEC_INVOKED_NAMED_BY_ITS_FILE``). Felix-Ruh/agconflo-issues#14: the
   tests that start containers take up to 18 s on a busy Docker, killed at
   20 s (``EVD_DOCKER_TESTS_NEAR_THE_LIMIT``); they get a minute
   (``DEC_CONTAINER_TESTS_GIVEN_A_MINUTE``). Out of scope: the 1,620 volumes
   already left, the maintainer's to prune; Felix-Ruh/agconflo-issues#24,
   planned on its own.

   **Build order.**

   1. ``docker rm -f -v`` where ``Sandbox`` removes what it made and where it
      clears leftovers, and in the tests' own removals. Verified by a test
      reading an engine's volumes while it runs and finding none after its
      call stops; and by the count of dangling volumes before and after the
      runner's tests, Docker otherwise idle.
   2. ``runner.rs`` names an invoked workflow by ``Invoked``'s resolved file,
      as a path from the folder of the run's first manifest. Verified by a
      test three invocations deep, each name a file from that folder, and
      the tests expecting the old names given the new.
   3. ``.config/nextest.toml``: an override killing tests of
      ``agconflo-runner`` and ``agconflo-cli`` after six periods of 10 s,
      its comment corrected. Verified by a test sleeping 25 s in each kind of
      crate, killed in one and not the other, then removed.

   **Pitfalls.**

   1. A named volume removed with its container: ``-v`` removes anonymous
      volumes only; the sandbox's named ``-tmp`` and copy volumes are
      removed by name as before.
   2. A failure's message changing for its readers: the tests matching the
      old text, and ``run.sh``, which keeps the message whole.
   3. A hung runner test holding a run a minute: three times the worst seen,
      as the decision weighs.

   **Tests.** Positive: a call with an engine leaves no volume; a failure
   three deep names three files that exist; a runner test of 25 s passes.
   Error paths, each because it is how the defect comes back unseen:

   - the leftovers' clearing, a container of a stopped run removed with its
     volume, which is where a crashed run's engine goes;
   - a run whose first manifest lies two folders below the workflows it
     invokes: each name climbs out with ``..`` as far as its file lies, not
     as far as its naming manifest's path did;
   - a test of ``agconflo-core`` still killed at 20 s.

   **Most likely wrong:** whether a minute is enough on a slow CI runner;
   CI's own times will show it. **Cannot be verified here:** CI's Docker
   load. **Most likely to grow:** other tests that start containers, in a
   crate the override does not name. **Estimate:** 2 h.

.. pull_request:: Give one tool a secret and the network of its own
   :id: PR_146
   :issues: Felix-Ruh/agconflo-issues#51, Felix-Ruh/agconflo-issues#52

   **Changed after the approval.** The usage needs came with the commits in
   which each key took effect, ``[secrets]`` in the grants with the first and
   both keys of a tool with the fourth, rather than all with the fifth. The
   fourth also has the runner's test stand-in record what each step is handed
   (``CREQ_RUNNER_HANDS_THE_TOOL_ITS_REACH``), a requirement the plan did not
   name; and the record-goals workflow's tools ask for the network too, its
   grants granting it.

   **Scope.** Two engine needs of the issue workflow as one run, planned
   together, both asked by the maintainer to be fixed next.
   Felix-Ruh/agconflo-issues#51: a tool is given a secret only it can use,
   the app's key for the GitHub steps (``DEC_TOOL_SECRET_AS_A_MOUNTED_FILE``,
   ``DEC_TOOL_SECRET_GRANTED_AND_NAMED``), and no tool of its container is
   ever offered to a model (``DEC_SECRET_CONTAINER_NEVER_CALLED``).
   Felix-Ruh/agconflo-issues#52: a container gets the network only where a
   tool of it asks and the grants grant it (``DEC_NETWORK_ASKED_BY_THE_TOOL``).
   That changes what a run whose grants grant the network gives its tools:
   those that do not ask lose it, so the issue workflow's tools ask for it
   where its runs use it today. Out of scope: the issue workflow's GitHub
   steps themselves, which come with its rewrite (Felix-Ruh/agconflo-issues#4);
   hosts reachable by one tool alone; and a workflow fitted to a project
   without rewriting it (Felix-Ruh/agconflo-issues#53). Cuttable: commit 5's
   check of the record-goals workflow, if it grants no network.

   **Requirements.** None changes. Added: a stakeholder requirement holding
   the maintainer's goal that a credential reaches only the steps a workflow
   wires; a feature each for the secret and the network; and component
   requirements for the grants reader (reading a secret, refusing a bad
   one), the project reader (a tool's secrets and network, the tools of one
   container agreeing), the runner's check (a secret not granted, a call to
   a tool of a secret's container) and the sandbox (the secret mounted where
   named and nowhere else, the network where asked). ``CREQ_SANDBOX_LOCKED_DOWN``
   still holds: a secret is mounted because the grants name it, and the
   network still needs the grants.

   **Build order.**

   1. ``grants.rs``: ``[secrets]``, each name a plain one and its path from
      the grants file's directory, refused unless the caller can read it as
      a file. Verified by the grants reader's tests, a fault per key.
   2. ``project.rs``: a tool entry's ``secrets``, a list of names, and
      ``network = true``; the tools of one container naming the same, or
      refused at the second. Verified by the project reader's tests.
   3. ``runner.rs``: the check refusing a secret the grants do not give and
      any call, in the workflow or one it invokes, to a tool of a container
      holding a secret. Verified by check tests through the runner and
      ``agconflo check``.
   4. ``sandbox.rs``: each secret bound read-only at ``/run/secrets/<name>``
      in the containers whose tools name it, and the bridge, with an
      engine's connection to it, only where the container's tools ask.
      Verified by Docker tests reading the secret in one container and not
      in another of the same run, and listing each container's network
      interfaces.
   5. The issue workflow's run tools, and those ``compose.sh`` adds, ask for
      the network, so a run on Agconflo reaches GitHub for ``ubc`` as
      before; the usage needs ``USE_GRANTS`` and ``USE_MANIFEST_TOOLS`` show
      both keys. Verified by ``agconflo check`` of every stage composed for
      Agconflo's profile and ``run.sh --gate`` on Agconflo.

   **Pitfalls.**

   1. A command printing its secret: the record keeps every step's output,
      and the engine cannot tell a key or a token from text. A workflow's
      command must not print it, as the issue workflow's token is piped to
      ``curl`` today (``DEC_WORKFLOW_APP_TOKEN_FOR_EACH_CALL``).
   2. A secret whose path the Docker daemon does not see: the mount fails as
      the container is made, as a run folder does
      (``EVD_RUN_FOLDER_UNSHARED_FAILS_LATE``), and is the engine's failure;
      the grants reader can check only that the caller reads it.
   3. A run that relied on the run's network: each tool not asking loses it.
      A search of the workflows and the tests for ``network`` finds them
      before commit 4.
   4. A secret's name used as a path: refused unless one plain part, as a
      folder's name is.
   5. Tests that cannot fail: each is proved by taking its wired-in part out
      again.

   **Tests.** Positive: a secret and the network read from the grants and a
   tool's entry; a step of the tool naming the secret reads it; a container
   whose tool asks has an interface beside ``lo``. Error paths, each the way
   the change fails unseen:

   - a container of another name, in the same run, has no
     ``/run/secrets/<name>``: the leak the feature exists to prevent;
   - an invoked workflow's container of the same name gets the secret only
     where its own tool names it;
   - the check refuses a call to the tool naming the secret and to a run
     tool beside it in its container, in an invoked workflow as well: a
     model reaching the key;
   - grants naming a missing or unreadable secret, and a tool naming a
     secret the grants do not give, are refused naming both;
   - tools of one container differing in their secrets or their network are
     refused;
   - a tool not asking under grants granting the network has none, and one
     asking under grants granting none has none: the narrowing itself;
   - the record and a step's output hold no byte of a dummy secret its tool
     does not print.

   **Most likely wrong:** whether the issue workflow's experiments must keep
   the network on Agconflo, for an experiment running ``ubc``; commit 5 keeps
   today's behaviour and the rewrite decides tool by tool. **Cannot be
   verified here:** a confined daemon of dsh's kind mounting a file outside
   the run folder. **Most likely to grow:** the hosts one tool may reach,
   for a search that needs one host alone. **Estimate:** 4-5 h.

.. pull_request:: Fit a workflow to its project without rewriting its documents
   :id: PR_147
   :issues: Felix-Ruh/agconflo-issues#53

   **Changed after the approval.** The sandbox's proxy variables became
   one list the grants reader refuses settings by. Commit 3 found the
   step's wrapper assigning ``t``, ``l`` and ``c``, which a setting of
   those names would have reached the command as, and named the wrapper's
   variables in capitals. ``FEAT_TOOL_OFFERED_WHERE_SET`` came with commit
   2, which first reads ``when``. A commit of its own exports the types
   ``PR_146`` left unnamed outside the crate. Commit 6's live stages were
   cut for a stand-in model driving the stages through the engine, which
   compared every request byte for byte with ``main``'s and called every
   tool the settings reach (``EVD_STAGES_UNCHANGED_WITHOUT_COMPOSE``).

   **Scope.** Felix-Ruh/agconflo-issues#53, planned in one batch with
   Felix-Ruh/agconflo-issues#54 (``PR_148``), both before the issue
   workflow's rewrite into one run (Felix-Ruh/agconflo-issues#4). The
   maintainer, on 2026-12-18: "Everything that would need "workarounds"
   outside it should get new engine features instead." The grants give a
   run settings by name (``DEC_TOOL_SETTINGS_IN_THE_GRANTS``); a tool's
   command reads those its entry names as environment variables
   (``DEC_SETTING_AS_AN_ENVIRONMENT_VARIABLE``); a tool whose entry names a
   setting under ``when`` is offered only where that setting is set
   (``DEC_TOOL_PROVIDED_WHEN_ITS_SETTING_IS_SET``); and a script reads the
   calls its step offers (``DEC_SCRIPT_READS_ITS_CALLS``). The issue
   workflow then runs its stages from its own documents on Agconflo and on
   a project without a graph, and ``compose.sh`` goes. Out of scope: the
   rewrite; settings a script reads; a manifest declaring its settings.
   Cuttable: commit 6's live stage runs, leaving its checks.

   **Requirements.** None changes: no statement names ``compose.sh``. The
   bodies of ``DEC_ISSUE_WORKFLOW_GRAPH_NODE``,
   ``DEC_ISSUE_WORKFLOW_GRAPH_FILES_REFUSED`` and
   ``DEC_ISSUE_WORKFLOW_LOOKING_NODES`` and the need ``WORKFLOW_ISSUE`` say
   how ``compose.sh`` does it, and are rewritten with commit 6. Added: a
   stakeholder requirement holding the maintainer's goal that one
   workflow's documents run on projects that differ; a feature each for
   the settings, a tool offered where set and a script reading its calls;
   and component requirements for the grants reader, the project reader,
   the sandbox, the runner and the script host. ``STKH_TOOL_COMMAND_FIXED``
   still holds: a model fills in the arguments alone; the command is the
   workflow's and the setting the person's, as the project's own script,
   which Agconflo's fixed ``impact`` command runs, already is.

   **Build order.**

   1. ``grants.rs``: ``[settings]``, each a name of lowercase letters,
      digits and ``_``, none the sandbox sets a variable by, and a text.
      Verified by the grants reader's tests, a fault per key.
   2. ``project.rs``: a tool entry's ``settings``, a list of names, and
      ``when``, one name. Verified by the project reader's tests.
   3. ``sandbox.rs``: a step's environment carries its tool's settings,
      each ``-e name=text`` on its ``docker exec``. Verified by Docker
      tests of two tools in one container.
   4. ``runner.rs``: ``check`` and a start refuse a setting a tool names
      that the grants do not give, and an instance performed by a tool
      naming ``when``; a run drops each call to a tool whose ``when``
      setting is empty, in each workflow it invokes; each step is handed
      its tool's settings. Verified by runner tests with a stand-in model,
      whose requests show the tools offered, and by ``agconflo check``.
   5. The script host: ``host.calls``, the node types the step's model may
      call, in the order its instance declares them. Verified by host
      tests. ``USE_GRANTS``, ``USE_MANIFEST_TOOLS`` and a new usage need of
      ``host.calls`` come with the commit in which each takes effect.
   6. The issue workflow: ``run.sh`` writes the profile's six graph keys
      into the grants as settings, empty where unset, and refuses the
      combinations of them ``compose.sh`` refused; the stages' documents hold
      ``graph``, ``impact`` and the need nodes with ``when``, their
      commands reading settings, and ``read``, ``search`` and ``list`` read
      ``graph_files``; the four ``lib`` modules go and the scripts read
      ``host.calls``; ``compose.sh`` goes, ``run.sh`` copying the stages
      unchanged. Verified by ``agconflo check`` of every stage under
      Agconflo's grants and a fixture's, ``run.sh --gate`` on Agconflo,
      and the understanding stage live on Agconflo, the graph queried and
      its documents refused, and on the ``wrap`` fixture, its first prompt
      the same bytes as one composed before.

   **Pitfalls.**

   1. A secret given as a setting stands in the host's list of processes
      while a step runs; ``USE_GRANTS`` says a secret goes under
      ``[secrets]``.
   2. A script naming a tool its step is not offered tells the model of a
      tool it cannot call. After commit 6 no script requires the removed
      modules, which a search shows.
   3. The profile checks ``compose.sh`` made are lost: a graph folder
      without a graph command, which would leave the model blind to the
      graph, is refused by ``run.sh`` before anything runs. A command
      holding a line end is fine as a setting.
   4. Grants changed between a start and a resume: the tools run the new
      settings, as they would a new image; the record holds neither.
   5. An invoked workflow's calls left undropped: the drop is tested in an
      invoked workflow.
   6. A setting named as a variable the sandbox sets would override the
      proxy for that tool: such names are refused, from the sandbox's own
      list.
   7. Tests that cannot fail: each is proved by taking its wired-in part out
      again.

   **Tests.** Positive: settings read from the grants and a tool's entry; a
   tool sees the settings it names, their text byte for byte; a call to a
   tool whose setting is set is offered and in ``host.calls``. Error paths,
   each the way the change fails unseen:

   - a tool naming a setting the grants do not give is refused by
     ``check`` and a start, naming both, where it would run with an empty
     command;
   - an instance performed by a tool naming ``when`` is refused, even where
     its setting is set, where a run without the setting would stop at it;
   - a call to a tool whose ``when`` setting is empty is neither sent to
     the model nor in ``host.calls``, in an invoked workflow as well: the
     absence the feature exists for;
   - a tool not naming a setting has no variable of it, beside one that
     names it in the same container;
   - names refused: uppercase, a dash, empty, ``http_proxy``; a value that
     is not text.

   **Most likely wrong:** whether the grants are where a project's values
   belong rather than the command line; the first decision says why not
   there. **Cannot be verified here:** a confined daemon of dsh's kind
   handing ``-e`` on. **Most likely to grow:** a manifest declaring its
   settings with what each means, so that ``check`` can name one the
   grants give and no tool reads. **Estimate:** 5-6 h, with 30 min of the
   local model for the live stages.

.. pull_request:: Answer a person's step from standard input and go on in the same run
   :id: PR_148
   :issues: Felix-Ruh/agconflo-issues#54

   **Changed after the approval.** An invoked run's containers are kept
   while it awaits and released once it ends, where any stop released them
   before, so that a step inside one answered in place keeps its copies too
   (``CREQ_RUNNER_KEEPS_AN_AWAITING_INVOKED_RUN``). A run let go removes its
   containers before it frees its record file, the reverse of ``main``'s
   order, measured and pinned by a test. The usage came with commit 2, as
   ``RULE_USAGE_CHANGES_WITH_THE_ENGINE`` asks, as
   ``USE_COMMAND_ANSWERS_FROM_STDIN``, which ``USE_COMMAND_RUN`` and
   ``USE_COMMAND_ANSWER`` name, and the probe's measurement is recorded
   alone (``EVD_HELD_RUN_KEEPS_ITS_COPY_FROM_STDIN``); a commit of its own
   adds a test that checking the records found missing. Settled while
   building: an answer keeps each line's ending, its last included; a dot
   line ending in CRLF, or one the input ends right after, ends it; a
   router's names lose the blanks around them; and input that is not UTF-8
   text holds the run as an ended one does.

   **Scope.** Felix-Ruh/agconflo-issues#54, planned in one batch with
   Felix-Ruh/agconflo-issues#53 (``PR_147``), both before the issue
   workflow's rewrite into one run (Felix-Ruh/agconflo-issues#4), as the
   maintainer asked: "This should probably be added to the graph and be
   built before, too, in engine." A run started, resumed or answered with
   ``--answers-from-stdin`` takes each person's step's answer from its
   standard input and goes on in the same process, its containers and
   copies kept (``DEC_PERSON_ANSWERED_FROM_STANDARD_INPUT``); the step is
   asked on standard error and the answer ends at a line holding only a
   dot (``DEC_ANSWER_ENDS_AT_A_DOT``); an input ending first holds the run
   as today (``DEC_UNANSWERED_STEP_HOLDS_THE_RUN``). A person's step is
   what a workflow already wires, or a model already calls, to ask; this
   adds the asking without ending. Out of scope: the issue workflow's own
   step asking the maintainer, which its rewrite wires; a limit on how
   long a step waits. Cuttable: the flag on ``resume`` and ``answer``,
   leaving it on ``run``.

   **Requirements.** None changes. ``CREQ_COMMAND_RESULT_ON_STDOUT`` and
   ``CREQ_COMMAND_FAILURE_ON_STDERR`` hold: a question goes to standard
   error, and standard output holds the result, or the step where the run
   is held. Added: a stakeholder requirement holding the maintainer's goal
   that a run asks its caller and goes on; a feature for a person's step
   answered from standard input in the same run; and component
   requirements for the runner (a held run handed back, its sandbox kept,
   answered in place and driven on, a refused answer leaving it held) and
   the command line (the flag, the question framed on standard error, the
   answer read to its dot line, a refused answer asked again, an ended
   input holding the run).

   **Build order.**

   1. ``runner.rs``: the run a person's step holds is handed back with its
      sandbox and its keeper, answered in place by text or route and
      driven on as ``answer`` drives a run; ``answer`` is built on it.
      Verified by runner tests with a stand-in container counting the
      containers made, and a Docker test in the shape of
      ``EVD_HELD_RUN_LOSES_ITS_COPY`` in which the copy is kept.
   2. ``agconflo-cli``: ``--answers-from-stdin`` on ``run``, ``resume`` and
      ``answer``, the question framed on standard error, the answer read up
      to its dot line with the added dots taken off, a router's step
      answered by names a line, a refused answer told and asked again, an
      ended input holding the run. Verified by the command line's tests,
      which drive the binary through a pipe.
   3. ``USE_COMMAND_RUN`` and ``USE_COMMAND_ANSWER`` show the flag and how
      an answer is written; ``STKH``, feature and component requirements
      come with the commits that meet them. Verified by the probe of
      ``EVD_HELD_RUN_LOSES_ITS_COPY`` run with the flag and answered
      through a named pipe from a shell, its copy seen after the answer.

   **Pitfalls.**

   1. A model's call to a person's node type answered in place replays the
      activation from its record (``DEC_SCRIPT_REPLAYED_FROM_ITS_RECORD``);
      a request sent to the provider twice would be paid twice. A test
      counts the stand-in model's requests.
   2. A caller that forgets to double a leading dot ends its answer early,
      and the rest is read as the next answer. The line asking for an
      answer says how it ends; a test sends ``..`` and gets ``.``.
   3. A process waiting on a person holds its containers and its memory as
      long as the person takes: accepted, as a held run's record already
      waits; ``USE_COMMAND_RUN`` says so.
   4. Without the flag nothing may change: a run reaching a person's step
      exits 3 as today and reads none of its input, which a test leaves
      unread in a pipe.
   5. A step inside an invoked workflow is named by its path, as
      ``agconflo answer --instance`` names it; a test answers one in place.
   6. Tests that cannot fail: each is proved by taking its wired-in part out
      again.

   **Tests.** Positive: two person's steps answered in one process, the
   result alone on standard output; a router's step routed by a name; a
   resumed and an answered run going on to ask over standard input. Error
   paths, each the way the change fails unseen:

   - input ending mid-answer holds the run, its step on standard output and
     exit 3, and ``agconflo answer`` then completes it: the fallback the
     third decision promises;
   - a route the run refuses is told and asked again, and a good one then
     completes the run: a typo must not cost the run;
   - a copy written before the step is seen after it: the reason for the
     feature;
   - a model's call to a person's node type, answered in place, sends the
     provider no request twice;
   - a line ``..`` in the answer arrives as ``.``, and a line ``.`` alone
     ends it;
   - without the flag the run is held as today and its input left unread;
   - a tool step's command reads none of the caller's input
     (``EVD_TOOL_STEP_TAKES_NO_CALLER_INPUT`` kept true).

   **Most likely wrong:** whether a dot line is the end the maintainer
   wants; a line of JSON is the other form, easier for a program and harder
   for a person. **Cannot be verified here:** dsh's shell answering a
   process it made a background job. **Most likely to grow:** a limit on
   how long a step waits, and a frame a program reads without parsing
   prose. **Estimate:** 4 h.

.. pull_request:: Stop a run asking on standard input cleanly on a signal
   :id: PR_149
   :issues: Felix-Ruh/agconflo-issues#55

   **Changed after the approval.** The waiting side is a library module of
   the command line's crate, ``asking``, rather than part of its binary, so
   that its unit test is one the test-run importer can name: it refuses a
   test inside a binary (``DEC_IMPORT_WHOLE_OR_REFUSED``). The end-to-end
   test of an input ending right after the signal does not force the order
   ``EVD_INPUT_END_OUTRUNS_THE_SIGNAL`` measured: in the binary the signal
   reaches the waiting thread first, so the flag read after an answer is
   held by that unit test, whose revert proof fails it, and not by the
   end-to-end test, whose does not. The probe's measurement is recorded
   alone (``EVD_ASKING_RUN_LEAVES_NOTHING_ON_A_SIGNAL``).

   **Scope.** Felix-Ruh/agconflo-issues#55, found reviewing ``PR_148``. A
   run started, resumed or answered with ``--answers-from-stdin`` and sent
   SIGINT, SIGTERM or SIGHUP while it waits for an answer removes its
   containers, leaves its record awaiting the step, and ends by that signal
   (``DEC_SIGNAL_WHILE_ASKING_LETS_THE_RUN_GO``,
   ``DEC_ASKING_PROCESS_ENDS_BY_ITS_SIGNAL``,
   ``DEC_SIGNALS_THAT_STOP_AN_ASKING_RUN``, ``DEC_SIGNALS_THROUGH_SIGNAL_HOOK``).
   Today all three end it at once with its container and its copy left
   (``EVD_ASKING_RUN_LEFT_ITS_CONTAINERS_ON_A_SIGNAL``). Out of scope: a
   signal while a step runs, which ends the process at once as today, its
   containers cleared by the next command on the record
   (``DEC_LEFTOVER_CONTAINERS_REMOVED``); standard error's failures
   elsewhere (Felix-Ruh/agconflo-issues#57); the connection a slow answer
   leaves idle (Felix-Ruh/agconflo-issues#56). Cuttable: SIGHUP. Also on
   this branch, as ``RULE_RECORD_AS_IT_HAPPENS`` asks: two rulings of the
   maintainer's on how an agent in a chat works, given while this was
   planned (``RULE_START_THROUGH_EVERY_ACTIVITY``,
   ``RULE_OWN_FINDINGS_FIXED_BEFORE_THE_MERGE``).

   **Requirements.** None changes. Added: two component requirements of the
   command line, one letting the run go and ending by the signal while it
   asks, one keeping a signal's default action while a step runs; the
   usage of ``--answers-from-stdin`` says what Ctrl-C does while it asks.

   **Build order.**

   1. ``agconflo-cli``: the answer read on a thread of its own, the waiting
      thread taking it from a channel; nothing else changes. Verified by the
      command line's tests of ``PR_148``, unchanged.
   2. ``agconflo-cli``: signal-hook pinned in the workspace; with the flag,
      the three signals registered, a flag storing the signal first, then
      their default armed outside the wait, then the iterator sending to the
      same channel; on a signal while asking, the run let go, one line told,
      the process ended by the signal. The requirements, test cases and
      usage come with it. Verified by the tests below, each with its revert
      proof.
   3. The probe of ``EVD_ASKING_RUN_LEFT_ITS_CONTAINERS_ON_A_SIGNAL`` run
      again, recorded as evidence: nothing left after each signal.

   **Pitfalls.**

   1. The input's end can reach the waiting thread before the signal does,
      as a pipeline's writer killed by the same Ctrl-C closes it
      (``EVD_INPUT_END_OUTRUNS_THE_SIGNAL``): the run would be held with
      exit 3 and its containers left. The flag stored in the handler is read
      after every answer and every end of input.
   2. A signal while a step runs must still end the process at once: a
      handler without the default kept would swallow it and the run would go
      on. A test sends SIGTERM during a ``sleep`` step and times the end.
   3. A signal as the wait ends: the waiting thread disarms the default
      before it asks and arms it again before it reads the flag, and the
      handler stores the flag before it reads whether to end, so one of the
      two always acts. Reasoned, not testable by timing.
   4. Standard error gone at the signal, with the terminal or with the
      reader of a pipe killed by the same Ctrl-C: ``eprintln!`` would panic
      and end with 101 (Felix-Ruh/agconflo-issues#57). The line is written
      without panicking, and a test closes the reader before the signal.
   5. A second Ctrl-C during the removal must not cut it short: the default
      stays disarmed until the process ends by the signal. Ctrl-\\ ends it at
      once if the container engine hangs.
   6. Containers of an invoked run awaiting inside the run are kept while it
      asks (``CREQ_RUNNER_KEEPS_AN_AWAITING_INVOKED_RUN``) and must go too.
   7. Tests that cannot fail: each is proved by taking its wired-in part out
      again.

   **Tests.** All drive the binary with Docker, as ``PR_148``'s did.
   Positive: SIGINT, SIGTERM and SIGHUP each sent while the run asks end the
   process by that signal, leave no container, network or volume labelled
   with the record, tell the step and ``agconflo answer`` on standard error,
   and ``agconflo answer`` then completes the run. Edge: a step asked inside
   an invoked workflow, whose run's containers go as well; a second SIGINT a
   tenth of a second after the first. Error paths, each the way the change
   fails unseen:

   - SIGINT with the input closed right after it ends by the signal, nothing
     left, where the input's end would hold the run with its containers
     (pitfall 1);
   - SIGTERM while a step runs ``sleep 30``, with the flag and without it,
     ends the process by SIGTERM within seconds (pitfall 2);
   - SIGINT with standard error's reader gone ends by SIGINT, not 101
     (pitfall 4).

   Revert proofs: the run not let go before the end; nothing registered;
   the flag not read after an answer; the default not kept outside the
   wait; exit 3 in place of the signal.

   **Most likely wrong:** whether ending by the signal is what dsh wants
   from a SIGTERM it sends; a caller that must tell an interrupted run from
   a killed one reads the line on standard error. **Cannot be verified
   here:** SIGHUP from a terminal actually closed, rather than sent by a
   test; the race of pitfall 3. **Most likely to grow:** the same cleanup
   for a signal while a step runs, which needs a step the runner can cut
   short. **Estimate:** 3 h.

.. pull_request:: Clear what the asking tests make on Docker, passed or failed
   :id: PR_150
   :issues: Felix-Ruh/agconflo-issues#58

   **Scope.** Felix-Ruh/agconflo-issues#58, a defect of ``PR_149``'s own
   tests found after its merge, built without a plan round, as the
   maintainer asked on 2026-12-18: "you can for this one skip the deep
   analysis and decisions, as you already have the context. still review."
   The helper clearing what ``TEST_COMMAND_SIGNAL_DURING_A_STEP_ENDS_AT_ONCE``
   leaves lists volumes by name, where it listed them by an id they lack and
   removed none; the six Docker tests of ``PR_149`` clear what they made
   when they end, passed or failed. Recorded beside it:
   ``RULE_LOOK_FOR_LEFTOVERS``. No requirement or decision changes.

   **Tests.** The step test asserts that nothing labelled with a record
   file of its own is left. Revert proofs: volumes listed by ``.ID`` again,
   and the guard clearing nothing, each fail it. Two tests made to fail, by
   a run not let go, left nothing, where the same failure left a container
   and a volume for each of them before.

.. pull_request:: Replace the issue and record-goals workflows with one workflow built as the board draws it
   :id: PR_151
   :issues: Felix-Ruh/agconflo-issues#2, Felix-Ruh/agconflo-issues#4, Felix-Ruh/agconflo-issues#35, Felix-Ruh/agconflo-issues#36, Felix-Ruh/agconflo-issues#37, Felix-Ruh/agconflo-issues#38, Felix-Ruh/agconflo-issues#59, Felix-Ruh/agconflo-issues#60, Felix-Ruh/agconflo-issues#61, Felix-Ruh/agconflo-issues#62, Felix-Ruh/agconflo-issues#63, Felix-Ruh/agconflo-issues#64, Felix-Ruh/agconflo-issues#65, Felix-Ruh/agconflo-issues#66, Felix-Ruh/agconflo-issues#69, Felix-Ruh/agconflo-issues#70, Felix-Ruh/agconflo-issues#71, Felix-Ruh/agconflo-issues#72, Felix-Ruh/agconflo-issues#73

   **Scope.** One workflow, ``workflows/agconflo-workflow``, replaces the
   issue workflow's chained stages and the record-goals workflow, built one
   to one as the planning board drawn with the maintainer
   (https://claude.ai/artifact/L4GNe7sCvkFbupgfmLiqQf) draws it. The board
   is the requirement, in the maintainer's words of 2026-12-19: "that board
   is now the requirement. And the engine is built for the requirements. So
   may question was how to make sure that it *doesn't* differ, and to
   validate/test that it doesn't". Where the engine cannot express what the
   board draws, the engine gains the feature; the board is not changed to
   fit the engine. The maintainer's rulings are on
   Felix-Ruh/agconflo-issues#4, entries 1 to 30.

   **How the work is merged.** Every pull request of the work targets this
   one's branch, ``step/agconflo-workflow/integration``, and is merged there
   once checked; this pull request is merged into ``main`` only with the
   maintainer's ok: "don't merge the PR for this whole workflow, unless I
   give the ok, even if it's finished", and "work on this whole
   implementation on a seperate branch, so you can do prs to that and merge
   those automatically, just not into main". Decisions made on the way stay
   proposed until the maintainer accepts them together before that merge,
   which ``RULE_NO_PROPOSED_DECISION_MERGED`` then holds.

   **The ok.** On 2026-12-22 the maintainer, asked whether this may be merged
   into ``main`` and whether the review should get one round to correct a
   change it finds wrong, said "yes to both". The 178 decisions that stood
   proposed are accepted with it. The run on Felix-Ruh/agconflo-issues#41 was
   under way then and is recorded after the merge, and the round for the
   review is built after it, in a pull request of its own.

   **How the build is shown to be the board.** Four checks, each tested by
   making every kind of drift it is to catch:

   1. The board against the graph: each node and each arrow of the board,
      and each text beside them, maps to exactly one need, and each such
      need to one element of the board. The maintainer: "be sure to have a
      script in the end, which for each arrow in the graph and for each
      node, proves there is a 1:1 mapping and everything really got into
      the requirements."
   2. The graph against the structure the engine would run, both ways.
   3. Each model step's question, the rules of its activity, and each
      limit against the decision naming its value.
   4. Model-free runs on a stub model take every arrow and reach every
      ending.

   **Stages**, each a pull request into this branch: the board as
   requirements and check 1 (``PR_153``); the engine features the board
   needs; checks 2 and 3; the workflow, phase by phase; check 4; live runs
   on the local model, the two fixtures and then
   Felix-Ruh/agconflo-issues#41; the old workflows removed.

.. pull_request:: Wait for the step's own container before signalling during a step
   :id: PR_152
   :issues: Felix-Ruh/agconflo-issues#59

   **Scope.** Felix-Ruh/agconflo-issues#59, which blocked commits on this
   work's branches: ``TEST_COMMAND_SIGNAL_DURING_A_STEP_ENDS_AT_ONCE``
   waited for any container labelled with its record, and the short-lived
   container filling a folder's copy bears that label too, so under load
   the signal could end ``agconflo`` before the step's own container was
   made, and the container made afterwards was left running. The test now
   waits for a running container labelled ``agconflo.container`` as well.
   No requirement or decision changes.

   **Tests.** The test binary run 12 at once: with the old wait 1 of 36
   runs failed, leaving the step's container and its copy volume; with the
   new one 0 of 108, and nothing labelled was left after either.

.. pull_request:: Record the planning board as requirements, checked one to one
   :id: PR_153
   :issues: Felix-Ruh/agconflo-issues#4

   **Scope.** Stage 1 of ``PR_151``. Every element of the planning board
   but its legend and headings becomes one need of the graph: its blocks,
   its sections, its arrows and the texts beside them. A normalized
   snapshot of the board is kept in the repository, and a tool of the
   workspace proves the snapshot and those needs map one to one, both
   ways, in the commit hook and CI; run on a fresh export of the board from
   a chat, it proves the board itself. The board is recorded as it stands
   (``DEC_BOARD_RECORDED_AS_IT_STANDS``): what the engine needs to read it
   is the next stage's. Also here, the maintainer's rulings of
   Felix-Ruh/agconflo-issues#4 that the board does not draw, as accepted
   decisions quoting them.

   **Requirements.** None of the engine's changes. The metamodel gains four
   need types, three links and four fields.

   **Build order.**

   1. The metamodel: the types ``step``, ``part``, ``flow`` and ``mark``;
      the links ``within``, ``leaves`` and ``enters``; the fields
      ``step_kind``, ``part_kind``, ``flow_kind`` and ``board``; their
      schema rules, each with a fixture failing without it. Verified by
      ``docs-selftest/`` and ``ubc config``.
   2. The tool ``board-check``: ``normalize`` turns the board's export into
      the snapshot, ``compare`` sets the snapshot against the needs and
      names every element without its need, need without its element, and
      difference of kind, text, section, end or label. Wired into the hook
      and CI by ``scripts/board-check.sh``. Verified by its tests.
   3. The snapshot ``docs/board.json`` and the needs, generated once from
      the export of the board, in ``docs/workflows/agconflo-workflow.rst``
      with ``WORKFLOW_AGCONFLO``. Verified by ``compare`` finding nothing,
      on the snapshot and on a fresh export.

   **Pitfalls.**

   1. The legend's samples counted as steps: everything inside the
      legend's section, and the headings above the graph, are left out by
      rule, and a test holds it.
   2. A section found by geometry: an element belongs to the smallest
      section enclosing it; one straddling two edges belongs to none of
      them and is named as such.
   3. Markup in a block's text: ``**`` and the marker " (new)" are dropped
      from a title, and the rest of the text kept whole.
   4. The board changed by the maintainer between an export and a commit:
      ``compare`` run on a fresh export at the end of every stage, not only
      on the snapshot.
   5. A need's id repeated where two blocks share a title, as the four
      "Write the test" do: qualified by their section.

   **Tests.** Positive: the real snapshot and needs compare clean; a
   normalized export normalized again is unchanged. Error paths, each a
   drift the check exists to catch, made on a copy and expected refused,
   naming both sides: an element without a need; a need without an
   element; two needs for one element; a block's kind or colour changed; a
   title or text changed; an element moved into another section; an
   arrow's end moved; a label changed; an arrow made dashed or pink; a
   text beside a block changed; a legend sample given a need; an export
   missing a field ``normalize`` needs.

   **Most likely wrong:** which element a text beside a block belongs to,
   taken from geometry. **Cannot be verified here:** how the board renders
   what the snapshot holds. **Most likely to grow:** the schema rules'
   fixtures.

   **Changed from the plan.** Two arrows of the board end at a text
   ("ends 0: committed", "then: the run fails"), so an arrow may start or
   end at a mark as well as a step or a part, and the two rules holding its
   ends are named for an element of the board. Before the snapshot was
   taken, the board gained the maintainer's rulings it did not draw yet: a
   seventh hypothesis branch, Cost; the rules and decisions of the change
   in place of the rules linked to the changed files; the gut check on the
   one model. The test that a normalized export normalized again is
   unchanged became one that an export normalizes the same in any order of
   its lines, since a snapshot is not an export. Before the first commit
   of this work could be made, the hook's test run failed on a flaky test
   of ``PR_149``'s, fixed first in ``PR_152``.

.. pull_request:: Map every construct of the board to one construct of the engine
   :id: PR_154
   :issues: Felix-Ruh/agconflo-issues#4, Felix-Ruh/agconflo-issues#60, Felix-Ruh/agconflo-issues#61, Felix-Ruh/agconflo-issues#62, Felix-Ruh/agconflo-issues#63, Felix-Ruh/agconflo-issues#64, Felix-Ruh/agconflo-issues#65, Felix-Ruh/agconflo-issues#66

   **Scope.** Stage 2 of ``PR_151``: for every construct the planning board
   draws, the one construct of the workflow's documents it is built as, so
   that check 2 can hold the built workflow to the board element by
   element; and for each the engine lacks, a feature filed in terms that
   hold for any workflow (``RULE_ENGINE_LIMIT_IS_A_FINDING``), then planned
   and built in a pull request of its own into the integration branch, as
   ``DEC_PLANNING_BOARD_IS_THE_REQUIREMENT`` asks. This pull request holds
   the mapping and its decisions; the features' plans are their own.

   **What the board draws, counted on its needs.** 92 steps: model steps,
   code, tool steps, GitHub steps and persons, 8 model forks, 5 code forks,
   7 asks. 28 parts: 7 phases, 2 groups, 19 loops, 6 of them with an arrow
   back that adds items. 132 flows: 68 between steps of one part, 15
   entering a loop, 20 leaving a section from a step inside it, 7 between
   phases, 8 from phase to phase, 8 that only order; several carry more
   than one thing ("the edit, its diff, the history so far"). 20 marks:
   endings ("ends 4", "then: the run fails"), routes ("no: next", "yes:
   kept for filing") and four notes.

   **The mapping, as far as the engine reaches today.** A model step, code,
   a tool step, a GitHub step, a person: one instance each. A model fork: a
   router whose script asks the model and routes by its answer, one
   instance (measured on 2026-12-19, ``USE_SCRIPT_COMPLETE``). A code fork:
   a router. A loop: an instance taking its list part by part
   (``USE_EACH``), the loop's contents the workflow it invokes once for each
   part where they are more than one step; parts run one after another
   (``DEC_EACH_PART_ON_A_PASS``), and Felix-Ruh/agconflo-issues#11 keeps in
   order the parts writing a shared folder, so the implementation loop
   needs nothing more. An arrow into a loop: a binding of the loop's
   instance, its parameter named for the step it enters
   (``USE_MANIFEST_WORKFLOWS``). An arrow between steps of one document: a
   binding.

   **What the engine lacks, each filed and to be built:** 1 as
   Felix-Ruh/agconflo-issues#60, 2 as #61, 3 as #62, 4 as #63, 5 as #64, 6
   as #65 and 7 as #66.

   1. An ask's default: a person's router takes a declared route where the
      run does not answer from standard input, rather than holding it.
   2. A loop whose parts add parts: one round for the parts each round's
      results name, ending on a round that adds none, within a cap.
   3. Endings of a workflow: an invoked workflow ends at one of several
      named endings, and the instance invoking it routes on which; the top
      workflow's ending is the run's result. An arrow leaving a loop from a
      step inside it, and the board's endings, need it.
   4. A binding that only orders: the instance after it runs once the
      instance before has, taking nothing from it.
   5. Sections of a workflow document: its instances grouped in named
      sections, nested, which the engine reads, checks and prints but does
      not run by, so that a phase or a group of the board is one.
   6. Labels: each instance, binding and section naming the need of the
      board it builds, read and printed by the engine; with it, a key a
      workflow document holds and the engine does not read is refused, as
      ``DEC_UNKNOWN_KEYS_REFUSED`` refuses one in a manifest (an unknown key
      on an instance was accepted without a word on 2026-12-19).
   7. The structure printed: ``agconflo`` printing the instances, bindings,
      routes, sections and labels of a workflow and every workflow it
      invokes, for check 2.

   **Decisions to settle here**, each with alternatives and a probe where a
   measurement can settle it: where a phase is (a section, a document of
   its own, a workflow invoked); how an arrow carrying several things is
   built (one composition, or one binding for each); how an arrow from
   phase to phase is built (the bindings between the two phases' steps
   that carry what its label names); how the board's endings reach the
   caller's exit status (the engine's ending printed, and the launcher
   giving the status, since Agconflo's own 3 means a step awaits a person,
   ``DEC_EXIT_STATUS_PER_ENDING``); whether the arrows that only order
   stay, which changes the board.

   **Build order.** The mapping's decisions recorded and the seven
   features filed. Then each feature in a pull request of its own, its plan
   in its need, in the order the workflow's phases need them: labels and
   the structure printed first, as check 2 rests on them; then sections,
   endings, the ask's default, the growing loop and the binding that only
   orders.

   **Pitfalls.**

   1. A feature shaped for this workflow alone: each is filed and built for
      any workflow (``RULE_ENGINE_KNOWS_NO_WORKFLOW``).
   2. A mapping with exceptions: every construct maps one way, or check 2
      cannot hold it.
   3. An arrow counted twice: an arrow into a loop is one binding of the
      loop's instance, not also one inside it.

   **Most likely wrong:** the count of features; a probe may show one of
   them unnecessary, as for the ordered loop and the model fork.
   **Cannot be verified here:** how the features read together in a
   workflow of 92 steps, until stage 4 builds it. **Most likely to grow:**
   endings, which reach the record, a resume and the command line.

.. pull_request:: Label a workflow's elements and print the structure the engine would run
   :id: PR_155
   :issues: Felix-Ruh/agconflo-issues#65, Felix-Ruh/agconflo-issues#66

   **Scope.** Features 6 and 7 of ``PR_154``, which check 2 rests on. An
   instance and a binding of a workflow document may carry a ``label``, a
   text the engine reads, keeps and prints but runs by nothing
   (``DEC_LABEL_ON_INSTANCES_AND_BINDINGS``); the writer writes it. ``agconflo
   check --structure`` prints, where nothing would refuse a run, the
   structure the engine would run as JSON: every instance with its node
   type, its kind and its label, every binding with its source and label,
   every router's branches, and every invoked workflow nested under the
   instance invoking it (``DEC_STRUCTURE_PRINTED_BY_CHECK``). Out of scope:
   refusing a key a workflow document holds and the engine does not read,
   which Felix-Ruh/agconflo-issues#65 asked; a workflow document passes
   over such keys on purpose, for the writer keeps them for whoever wrote
   them (``DEC_UNKNOWN_KEYS_REFUSED``, ``CREQ_WRITER_KEEPS_UNREAD``), so the
   work is designed around it (``RULE_COLLISION_ON_ITS_OWN_TERMS``): a
   misspelt label is found by check 2 as an element without one. Out of
   scope as well: sections, which ``PR_154``'s feature 5 adds and the
   structure will print then.

   **Requirements.** Added: a goal of labelling a workflow's elements and
   one of showing the structure a run would follow; the features beneath;
   the topology reader reading a label, the topology writer writing it, and
   the command line printing the structure. None changes.

   **Build order.**

   1. ``agconflo-core``: ``label`` on an instance and on a binding, read
      from an instance's table and from a binding's table, which may then
      hold ``from`` and ``label`` alone; written by the writer and removed
      where the definition holds none. Verified by the reader's and the
      writer's tests, a round trip keeping every label.
   2. ``agconflo-cli`` and ``agconflo-runner``: ``check --structure``
      printing the JSON from the projects ``read_projects`` resolves, the
      usage and the requirements with it. Verified by the command line's
      tests on a workflow invoking one holding a loop and a person's
      router.

   **Pitfalls.**

   1. A binding written as a plain name cannot hold a key: labelling it
      needs its table form, ``{ from = "x", label = "..." }``, which today
      means a router's input and needs ``input``; the reader must read
      ``from`` with ``label`` alone as the plain binding it labels.
   2. The writer dropping a key it was not told of, as it once dropped
      ``either``: a round trip of a document holding every kind of labelled
      binding, and a rewrite changing one binding beside a labelled one.
   3. A structure printed for a workflow ``check`` refuses: nothing is
      printed on standard output then, and the refusal is reported as
      ``check`` reports it.
   4. An invoked workflow named by a path a reader cannot follow: each is
      printed with its manifest as the file relative to the top manifest's
      folder, as a failure names it (``PR_144``).
   5. A model step told from code by its document: the engine cannot, both
      are scripts, so the kind printed is what the documents declare
      (script, router, person, person's router, tool, invoked workflow), and
      check 3 tells a model's step by its script.

   **Tests.** Positive: a label on an instance, on a binding by name of its
   source, on a router's input, on a back edge, on a binding taking parts,
   and on ``either``, each read and kept through a round trip; the
   structure of a workflow invoking one holding a loop and a person's
   router, printed as JSON with every label, branch and nested invocation.
   Error paths, at length: a label that is not a text refused at its key; a
   binding table holding ``label`` alone, with no source, refused; the
   writer asked to remove a label removing that key alone, the comment
   beside it kept; ``--structure`` on a workflow ``check`` refuses prints
   nothing on standard output and exits as ``check`` does; a document
   holding a key the engine does not read is still passed over and kept by
   the writer, as before.

   **Most likely wrong:** the JSON's shape, until check 2 reads it; a
   field it needs may be missing. **Cannot be verified here:** a label on
   an element of a workflow some editor wrote. **Most likely to grow:** the
   kinds printed, once sections and endings exist.

   **Changed from the plan.** The command-line test prints a workflow
   invoking one that ends in a person's step, not a router and a loop; a
   test was added for a workflow invoking itself, which ``check`` lets pass
   and whose printout would otherwise never end, so a workflow already on
   the way to itself is named with ``again`` and not printed again. The
   printout also names, under an instance invoking a workflow, the instance
   each parameter fills, which check 2 needs to follow an arrow into a
   loop. ``from_folder`` of the runner became public, so the printout names
   an invoked workflow as a failure does. A writer test for a label on
   ``either`` and on ``failure`` was added in review.

.. pull_request:: Group a workflow document's instances into sections
   :id: PR_156
   :issues: Felix-Ruh/agconflo-issues#64

   **Scope.** Feature 5 of ``PR_154``. A workflow document may declare
   sections, ``[sections.<name>]`` with an optional ``title``, ``within``
   naming the section holding it, and ``label``; an instance names the
   section it lies in with ``section``. The engine reads them apart from
   the definition a run follows (``DEC_SECTIONS_READ_APART``), so a run is
   unchanged by them and the writer keeps them as it keeps any key it does
   not read; ``agconflo check`` refuses an instance or a section naming a
   section that is not there, sections holding one another in a circle, a
   section holding nothing, and a key a section's table does not take; and
   ``check --structure`` prints them, each instance with its section. Out
   of scope: a binding's place, which the instances it joins give.

   **Requirements.** Added: a goal of grouping a workflow's steps as a
   person draws them; the features of sections read and checked, and of
   sections printed; the topology reader reading them, the check refusing
   faulty ones, and the command line printing them. None changes.

   **Build order.**

   1. ``agconflo-core``: ``read_sections`` reading a workflow document's
      sections and each instance's section, every fault at its key, and
      ``section_defects`` naming each faulty section or reference.
      Verified by the reader's tests and the defects' tests, and a writer
      test keeping sections through a change of the definition.
   2. ``agconflo-runner`` and ``agconflo-cli``: the project keeping each
      document's sections, ``check`` reporting their defects for the
      workflow and every workflow it invokes, ``--structure`` printing
      them. Verified by the command line's tests.

   **Pitfalls.**

   1. A section read into the definition would change the run model every
      run, record and resume rests on, for what runs by nothing: read apart.
   2. The writer removing the sections it does not know: it keeps every key
      it does not read (``CREQ_WRITER_KEEPS_UNREAD``), held by a test.
   3. An instance's ``section`` passed over by the definition's reader, as
      every key it does not read is, and read by ``read_sections`` alone:
      the two readings must name the same instances.
   4. Sections in a circle: found by following ``within`` from each, with
      the circle named once.

   **Tests.** Positive: sections nested three deep, titled and labelled,
   instances in each, read and printed; a document with no sections read as
   before. Error paths, at length: an instance naming a section not there;
   a section within one not there; two sections within each other; a
   section holding no instance and no section; a key a section's table does
   not take; a title or a ``within`` of the wrong kind; each refused by
   ``check`` naming the section or instance, in the workflow invoked as in
   the first; and nothing printed by ``--structure`` then.

   **Most likely wrong:** whether a section holding nothing must be
   refused; the board has none, and an editor may want one empty for a
   while. **Cannot be verified here:** sections a person's editor writes.
   **Most likely to grow:** what a section may say beside its title.

.. pull_request:: Let a person's router take a declared default where nobody answers
   :id: PR_157
   :issues: Felix-Ruh/agconflo-issues#60

   **Scope.** Feature 1 of ``PR_154``. The instance of a person's router
   may declare ``default``, the name of one of its branches. A run started,
   resumed or answered without ``--answers-from-stdin`` that reaches such a
   step takes that branch as the person's answer, records it as any route
   answered, and goes on, where today it holds the run with exit 3; a run
   answering from standard input asks as before
   (``DEC_DEFAULT_ROUTE_WHERE_NOBODY_ANSWERS``). The run says which default
   it took: the runner hands back each step answered so, and the command
   line tells it on standard error. ``agconflo check`` refuses a default
   naming no branch of its instance, and one on an instance no person
   answers. Out of scope: a default for a person's step that is not a
   router, which no workflow needs: the board's steps taking a caller's
   words are reached only through an ask's routes.

   **Requirements.** Added: the goal of a run nobody watches going on past
   a step its caller would otherwise be asked; the feature of a default
   taken there; the topology reader and writer reading and writing it, the
   runner taking it and refusing a faulty one, and the command line telling
   it. None changes: ``CREQ_RUNNER_ANSWERS`` and the held run's answer
   stand, the default being answered through them.

   **Build order.**

   1. ``agconflo-core``: ``default`` on an instance, read and written.
      Verified by the reader's and the writer's tests.
   2. ``agconflo-runner``: the start, resume and answer that hold a run
      answering each awaited person's router declaring a default with that
      branch, through the held run, until a step without one or the end;
      the defaults taken handed back; ``check`` refusing a faulty default.
      Verified by the runner's tests, nested inside an invoked workflow too.
   3. ``agconflo-cli``: each default taken told on standard error; usage.
      Verified by the command line's tests, with and without the flag.

   **Pitfalls.**

   1. A default taken in a run answering from standard input, which would
      take the ask away from its caller: only the entry points that do not
      hold the run take it, and a test answers from standard input past a
      step declaring one.
   2. A default answered as text: a router takes a route, the instances of
      the branch, as ``--route`` gives them.
   3. A loop of defaults that never ends: each answer is a step of the run,
      counted against its budget as any.
   4. A default inside an invoked workflow answered at the top: the
      awaited step's path is answered, as ``agconflo answer`` answers it.
   5. A resume taking a default again: the record holds the route, and a
      resume replays it without asking anything.

   **Tests.** Positive: a run without the flag going past a person's router
   on its default to completion, the record holding the route; the same
   inside an invoked workflow; a resume of the record replaying it.
   Error paths, at length: a run with the flag asking at the same step and
   taking the route given, not the default; a router without a default
   still holding the run with exit 3; ``check`` refusing a default naming
   no branch and one on a router no person answers; a default that is not
   a text refused at its key.

   **Most likely wrong:** whether a default should be refused on a script's
   router, where it would never be taken; it is, so a misplaced one is
   found. **Cannot be verified here:** a caller other than the command line
   reading the defaults handed back. **Most likely to grow:** a default for
   a person's step that is not a router, if a workflow needs one.

   **Changed from the plan.** The three steps were built and committed as
   one, the commit hook comparing the committed test runs with the runs of
   every test present. The runner hands back two fields where one was
   planned: the default the awaited step declares, which a run answering
   from standard input offers, and the defaults taken on the way. A test of
   a default taken after an answer was added, its entry point otherwise
   unproven.

.. pull_request:: Order a step after another without handing it anything
   :id: PR_158
   :issues: Felix-Ruh/agconflo-issues#63

   **Scope.** Feature 4 of ``PR_154``. An instance may name, under
   ``after``, instances it comes after. It runs on a pass only once each of
   them has made the pass its own pairs with, as a binding of their output
   would wait: an output; for an instance taking a list part by part, the
   gathering of its parts; for a router, a route naming the instance. It
   is given nothing of theirs (``DEC_ORDER_WAITS_AS_A_BINDING``). The list
   is written on the instance apart from its bindings, each entry a name
   or a table of ``from`` and ``label`` (``DEC_ORDER_WRITTEN_AS_AFTER``).
   The record holds nothing new: its events show the order kept, and a
   resume refuses a record whose events break it
   (``DEC_ORDER_KEPT_BY_THE_EVENTS``). ``agconflo check`` refuses an order
   naming no instance, one naming an instance twice, a cycle an order
   closes that no first context starts, and an instance whose orders and
   inputs share no pass; ``--structure`` prints each instance's orders.
   Today an ``after`` key is passed over without a word and the instance
   may run first (``EVD_AFTER_PASSED_OVER``).

   Of the board's eight arrows that only order, five join two instances,
   one is the route of the fork "any failed?" into the review it names,
   built as an order on the router, and two end at an ending, which is
   Felix-Ruh/agconflo-issues#62's. Out of scope: orders in the definitions
   the property tests generate, whose oracle would have to learn them;
   targeted tests cover each shape instead.

   **Requirements.** Added: the goal of an author ordering two steps that
   share no data; the feature of an order kept; the topology reader and
   writer reading and writing ``after``; the scheduler waiting for an
   instance's orders before its activation and its gathering; the
   validator refusing an order naming no instance or one twice, a cycle an
   order closes, and orders sharing no pass with the inputs; the command
   printing them. None changes. An order is an edge into its instance that
   carries nothing, so the requirements on a router's edges
   (``CREQ_VALIDATOR_BRANCHES``, ``CREQ_RUN_WALKS_ROUTED``) hold of it as
   written, while those on bindings and inputs do not reach it.

   **Build order.**

   1. ``agconflo-core``: ``after`` on an instance, read and written; the
      passes worked out with orders among an instance's edges, and cycles
      followed through them; the scheduler waiting for them; an order
      counted as an edge out of the instance it names; the validator's
      defects; the usage. Verified by the reader's, the writer's, the
      scheduler's, the validator's and the record's tests.
   2. ``agconflo-cli``: ``--structure`` printing each instance's orders; a
      run through the command line keeping an order its document's order
      contradicts; ``check`` naming each defect. Verified by the command
      line's tests.

   **Pitfalls.**

   1. An order passed over where an edge is walked: the routes a router
      may take, both the run's refusal of a route naming an instance no
      edge enters and the routes the runner offers a person; the cycles;
      the pairing. Each has a test.
   2. An empty list gathered before its instance's orders are kept: a
      gathering waits for them as an activation does.
   3. An order handed on as an input: an activation carries one context
      for each parameter, and a test asserts nothing more.
   4. An order kept by any pass: on a loop's second pass the later step
      waits for the earlier one's second, not its first.
   5. An order on a router released by any route: it waits for a route
      naming its instance, which runs on those passes only.
   6. An order on a list taken part by part released by its first part: it
      waits for the gathering.
   7. Orders dropped or left behind when an editor writes a definition
      back into its document.
   8. A defect naming an order as if it were a parameter.

   **Tests.** Positive: the shape measured, run with its instances in the
   document's order and reversed, the later step made after the earlier
   each time; an order inside a loop, paired pass by pass; an order on a
   router; one on a list taken part by part; a resume of the record.
   Error paths, at length: ``check`` refusing an order naming no instance,
   which would otherwise wait for ever and end the run without its output;
   one naming an instance twice; an instance after itself and a cycle of
   two orders, neither of which could ever run; an order whose passes
   share none with the inputs', which would pair contexts of two passes;
   an empty list gathered only once its order is kept; a router's other
   branch never releasing the ordered instance; a record whose earlier
   event is moved after the later one refused on resume, showing the order
   checked and not only kept; an ``after`` that is not an array, and an
   entry that is neither a name nor a table of ``from`` and ``label``,
   refused at its key.

   **Most likely wrong:** that an order after an instance declaring its
   failure waits for its output alone, as a binding of its output does; a
   step ordered after one that may fail might want either. **Cannot be
   verified here:** how check 2 holds the board's six orders, until stage
   3 builds it. **Most likely to grow:** the validator's defects, if an
   order that a binding already implies should be said.

   **Changed from the plan.** An instance after itself is a defect of its
   own: the cycle defect would have said it "reads its own output". Two
   lines written beside an order for symmetry were left out, no test being
   able to fail without them: an order's own check for a cycle no router is
   on, which resolves through the cycle's binding, a cycle of orders alone
   being refused; and an instance stalled where an order's passes never
   start, which is never offered anyway. A test of an order on passes other
   than its instance's own was added, after two revert proofs of the pairing
   passed without it. The unpaired defect says "orders" where an instance
   has orders alone. The record's test resumes a record made without the
   order against the workflow with it, rather than one whose events were
   moved. The body of ``CREQ_COMMAND_PRINTS_STRUCTURE`` and
   ``USE_COMMAND_CHECK`` list the orders printed, the usage also the
   default and the sections it had left out; the introductions of
   ``features/topology`` and ``evidence/repetition`` were brought up to
   date.

.. pull_request:: Run a step again for the items its results name, until none are new
   :id: PR_159
   :issues: Felix-Ruh/agconflo-issues#61

   **Scope.** Feature 2 of ``PR_154``. Six loops of the board are a list
   step, a "for each" over its list and an arrow back into the list step,
   from a step inside the loop or, for research, from the step answering
   after it, with no router. Built as drawn, the arrow back is a binding of
   the list step declaring its first context, and the run never ends
   (``EVD_ROUNDS_NEVER_END``). The binding taking the list part by part
   declares ``rounds = N`` (``DEC_ROUNDS_DECLARED_ON_THE_EACH_BINDING``):
   the cycle through it and its list step is then run in rounds, one a
   pass, ending on a pass after the first whose list has no part, or once
   N rounds have run; what is new is the list step's to say
   (``DEC_ROUNDS_END_ON_AN_EMPTY_LIST``). On each pass the instance gives
   every part's output of every round so far, in order
   (``DEC_ROUNDS_GIVE_EVERY_PART_SO_FAR``). An instance off the cycle
   reading one on it, or ordered after one, runs once the rounds have
   ended, given that instance's last output
   (``DEC_ROUNDS_READ_ONCE_ENDED``). The record holds nothing new
   (``DEC_ROUNDS_KEPT_BY_THE_RECORD_AS_IT_IS``). ``agconflo check``
   refuses ``rounds`` on a binding not taken part by part, and rounds whose
   instance is on no cycle through its list's source that a first context
   starts; the reader refuses a ``rounds`` that is not a positive number;
   ``--structure`` prints it. Out of scope: rounds on a cycle a router is
   on, which no loop of the board is.

   **Requirements.** Added: the goal of a step run again for the items its
   results name; its feature; the reader and writer reading and writing
   ``rounds``; the scheduler ending the rounds, giving every part so far,
   and running what reads them from off the cycle once they have ended;
   the validator's two defects; the command printing it. Changed, each with
   its change record: ``FEAT_EACH_RESULTS_COMPOSED``, wrong for an instance
   in rounds, whose parents (``STKH_EACH_ITEM``, the results given back as
   one list in the items' order) want every round's results, the step
   answering after the loop answering from all of them.

   **Build order.**

   1. ``agconflo-core``: ``rounds`` read and written; the clock giving an
      edge from off the cycle into it the cycle's enclosing passes; the
      scheduler ending the rounds, composing every part so far, and holding
      what reads them from off the cycle until the end; the validator; the
      changed requirement; the usage. Verified by the reader's, writer's,
      run's, validator's and record's tests.
   2. ``agconflo-cli``: ``--structure`` printing the cap; both measured
      shapes run through the binary to their end. Verified by the command
      line's tests.

   **Pitfalls.**

   1. Rounds that never end because a list step lists again what it
      listed: the cap ends them, and the tests hold a list step doing so.
   2. A step off the cycle run on the first round, or starved while the
      cycle runs, the measured faults: it waits for the end, then runs once.
   3. An empty first list: the first pass gathers an empty composition, as
      any list does, and the rounds end on the next pass with nothing new.
   4. The end seen by the steps of the cycle: on the last pass the
      instance makes nothing, so nothing on the cycle runs again.
   5. The cap counting activations or parts rather than rounds.
   6. A failed item in a round kept as its part's output and composed with
      the others.
   7. A resume: the end follows from the record, which holds the rounds'
      gatherings, so a resume of a finished record ends alike and one
      taken mid-round goes on.
   8. An order from off the cycle (Felix-Ruh/agconflo-issues#63) kept by
      the end, not by the first round.

   **Tests.** Positive: the measured shape fed back from inside the loop,
   ``a b``, then ``c``, then ``d``, then nothing: three rounds, ``decide``
   given all four results once; the shape fed back from a step after the
   loop, ended by its cap of two, ``decide`` given the last answer; both in
   the document's order and reversed; a resume of each record. Error paths,
   at length: an empty first list; a list step listing everything again,
   ended by the cap; a failed item in a round; ``check`` refusing rounds on
   a binding not taken part by part and rounds on no cycle; the reader
   refusing a cap of 0, of -1 and of a text; a record whose rounds differ
   refused on resume.

   **Most likely wrong:** leaving what is new to the list step, where an
   engine comparing texts would end rounds a careless list step would not;
   the cap stops them either way. **Cannot be verified here:** how a model
   step lists only what is new, until a live run. **Most likely to grow:**
   the clock, if rounds are ever wanted on a router's branch.

   **Changed from the plan.** ``rounds`` on a binding not taken part by
   part is refused by the reader at its key, as ``failed`` is, rather than
   by the validator; ``check`` still refuses it. The cap ends the rounds
   once every instance of the cycle has run that many passes, not once the
   list's instance has: built so first, the step answering after the loop
   on the cycle had not yet answered the last round, and the instances of
   the cycle are offered no pass past the cap. The review of the first
   build step found three defects, each fixed with a test failing without
   the fix: two lists taken in rounds on one cycle ran under the later cap,
   the earlier one's rounds given back one at a time, and are now a defect
   (``CREQ_VALIDATOR_ROUNDS_ONCE_ON_A_CYCLE``); a reader whose binding from
   the cycle declares its first context was given the rounds' output on
   every pass after their end and ran until the budget was spent, and now
   has its first context on the first pass and the rounds' result on one
   (``DEC_ROUNDS_READ_ONCE_ENDED`` and its requirement say "given once"
   rather than "runs once"); the writer wrote a cap past what a document
   holds as that largest number, and now refuses it. A line of the reader
   no test could fail without was left out. ``USE_LOOP_FIRST`` names the
   rounds beside the budget as what stops a loop no router ends.

.. pull_request:: Let a workflow end in one of several named ways
   :id: PR_160
   :issues: Felix-Ruh/agconflo-issues#62

   **Scope.** Feature 3 of ``PR_154``. The board ends its run at named
   endings ("ends 0: committed" to "ends 8"), most on a fork's route
   inside a phase, each phase a workflow the top one invokes; and three
   forks inside a "for each" leave it by another way than its results.
   Today a workflow ending early fails the step invoking it, and the run
   (``EVD_INVOKED_ENDING_EARLY_FAILS``). Here a workflow declares
   ``endings`` in place of ``output``, each a name and the instance whose
   output, or an invoked instance's named ending, ends a run there
   (``DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW``); a run ends at the first
   made (``DEC_RUN_ENDS_AT_A_NAMED_ENDING``). A node type declares
   ``endings`` beside its output; its instance makes its output and takes
   one of them on each pass, and a binding names the one it takes
   (``DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE``). A part of a list ending
   other than at its node type's first ending stops the list
   (``DEC_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST``). A script returns its
   ending after its output (``DEC_SCRIPT_RETURNS_ITS_ENDING``); an invoked
   run's ending is its invoking step's. The result stays alone on standard
   output, the ending named on standard error and in the record
   (``DEC_ENDING_NAMED_BESIDE_THE_RESULT``), at record version 14.
   ``agconflo check`` refuses ``output`` beside ``endings``, an ending
   naming nothing or a router, a binding by name of an instance with
   endings or naming one its node type lacks, an ending nothing takes
   and the workflow does not pass on, endings on a router's node type, a
   person's step with endings, and a node type invoking a workflow whose
   endings differ from its own. ``--structure`` prints them. Out of
   scope: an ending's exit status, the launcher's
   (``DEC_BOARD_ENDINGS_GIVEN_STATUS_BY_THE_LAUNCHER``).

   **Requirements.** Added: the goal of a workflow ending in one of
   several named ways; its features for the workflow's endings, a node
   type's, and a part's ending stopping its list; the reader, writer,
   validator, clock, scheduler, run, record, script host, runner and
   command line requirements for each. Changed, each with its change
   record: ``CREQ_VALIDATOR_ONE_OUTPUT``, which reports a definition
   designating no output, as one with endings does, and is wrong for its
   parents where a workflow ends in named ways. Superseded:
   ``DEC_SIGNATURE_IS_WHAT_NOTHING_BINDS``, whose "exactly one designated
   output" becomes one designated output or the endings declared, on
   ``EVD_INVOKED_ENDING_EARLY_FAILS``. Kept: ``DEC_RUN_ENDS_ONE_WAY``, an
   ending reached being a completion, and ``CREQ_RUN_COMPLETES``, which
   says what a run with one designated output does.

   **Build order.**

   1. ``agconflo-core``, a workflow's endings: read, written and checked;
      a run ending at the first made, named in ``RunEnding``; the record
      at version 14. Verified by the reader's, writer's, validator's,
      run's and record's tests.
   2. ``agconflo-core``, a node type's endings: read and checked; the
      clock and scheduler routing on them, a binding naming one, an ending
      passed on; a part ending elsewhere stopping its list. Verified by
      the same, and the scheduler's.
   3. ``agconflo-lua`` and ``agconflo-runner``: a script returning its
      ending; an invoked run's ending its invoking step's; ``check``
      holding an invoking node type to its workflow's endings. Verified by
      the host's and runner's tests.
   4. ``agconflo-cli``: the ending told and the structure printed; the
      measured shapes run through the binary. Verified by the command
      line's tests.

   **Pitfalls.**

   1. Two endings made on one pass, or one made after another: the first
      ends the run, and a resume ends at the same.
   2. An ending passed on from an invoked instance completing the run
      only on the passes that instance took it.
   3. A part ending elsewhere: no later part runs, no gathering is made,
      and the record's resume stops the list alike.
   4. A binding by name of an instance with endings, whose reader would
      run on every ending: refused.
   5. Records at version 13 no longer resumed: refused with the version,
      as each move of the version has been.
   6. A workflow without endings changed in any way: its run, record and
      standard output stay as they are, but for the record's version.
   7. An ending's output of another type than the workflow's node type
      declares, through an invocation.
   8. "then: the run fails" taken as an ending: it stays a failure.

   **Tests.** Positive: the measured shapes, a phase ending early and
   its invoking workflow going on along that ending or passing it on as
   its own; a run ending at each of two endings; both in the document's
   order and reversed; a resume of each record; a script returning its
   ending. Error paths, at length: each of ``check``'s refusals above, as
   a person reads it, since each would otherwise end a run quiescent or
   route a reader on an ending it never took; a script returning an
   ending its node type lacks, or none, failing its step; a part ending
   elsewhere, no later part run; a record of another version, or whose
   recorded ending the run would not reach, refused on resume; a
   workflow without endings giving the same standard output as before.

   **Most likely wrong:** a part ending elsewhere stopping its list,
   where a loop might want every part run first; the board's three such
   loops want the first. **Cannot be verified here:** a launcher reading
   the ending and giving the status, until stage 4 builds it. **Most
   likely to grow:** the record and the runner, as endings cross an
   invocation and a resume.

   **Changed from the plan.** The command line's line telling the ending
   and the runner's check of an ending's output type came in build step 1,
   which needed both to compile and to be checked. Three requirements the
   plan did not name changed, each with its record:
   ``FEAT_WIRING_ONE_DESIGNATED_OUTPUT`` (step 1), and
   ``FEAT_BEHAVIOUR_ONE_CONTEXT`` and ``CREQ_HOST_ONE_CONTEXT`` (step 3), a
   name after the one context being no second output; step 1's own
   ``FEAT_RUN_ENDS_AT_A_NAMED_ENDING``, ``CREQ_RUN_ENDS_AT_AN_ENDING`` and
   ``CREQ_VALIDATOR_ENDINGS_RESOLVE`` were restated in step 2 for an ending
   passed on, two endings passing on two endings of one instance being no
   defect, a shape the board's top workflow needs. Refused beyond the
   plan, each found while building and tested: an ending beside a router's
   input, which nothing read; one beside an input or a failure, which the
   writer would drop; an instance with endings as the workflow's output,
   reported before with a false sentence. The record holds each output's
   ending on its event besides the run's at its top. A finished record
   naming at its top an ending its events do not reach resumes to the one
   they reach rather than being refused, the top read as a string and
   written again. ``rounds`` stays refused on a loop through a step with
   endings, a fork of them; the board's failed-tests loop goes back
   through "any failed?", so it is a routed loop and needs none.
   Measured through the binary, the shape of
   ``EVD_INVOKED_ENDING_EARLY_FAILS`` runs: invoked once for each of
   ``go stop go``, the list stops at "stop" and the run ends at the ending
   passing it on. Cost on a 400-step chain without endings: ``check`` +3%,
   ``run`` +2%. Build step 1's commit message counts seven new tests where
   there are six.

.. pull_request:: Check the built workflow against its board, element by element
   :id: PR_161
   :issues: Felix-Ruh/agconflo-issues#4

   **Scope.** Stage 3 of ``PR_151``, check 2: the structure ``agconflo
   check --structure`` prints of ``workflows/agconflo-workflow`` held to
   the needs recording its planning board, both ways, by ``board-check
   built`` (``DEC_BUILT_CHECKED_BY_THE_BOARD_TOOL``), in the commit hook
   and CI. Every element of the build is labelled with the needs it builds
   (``DEC_BOARD_ELEMENTS_LABELLED_BY_THEIR_NEEDS``); the check names each
   need nothing builds, each element no need names, and each built
   otherwise than its need says: a step's kind, a part's form, what holds
   it, an arrow's ends and route. A phase's needs are held once its section
   is declared, all of them with ``--complete``
   (``DEC_BUILT_CHECKED_PHASE_BY_PHASE``), so the hook holds stage 4's
   phases as they come and, today, names all seven not built. Out of
   scope: check 3, each model step's question, the rules it is given and
   each limit, a pull request of its own after this one, with what reaches
   a model step undrawn ("the issue's text reaches most model steps and is
   not drawn each time", the board's description); the engine's behaviour
   along each arrow, check 4's.

   **Decisions.** How three constructs are built, settled on the board's
   needs where ``PR_154`` left them open: every loop an instance invoking
   a workflow of its contents (``DEC_BOARD_LOOP_IS_AN_INVOKED_WORKFLOW``),
   since 11 of the 19 hold one step and two of those a fork; a fork a
   router or a step with endings (``DEC_BOARD_FORK_ROUTES_OR_ENDS``); a
   GitHub step a tool naming a secret (``DEC_BOARD_GITHUB_STEP_HOLDS_A_SECRET``).
   And how an arrow is held: by its ends, not by a count of its things
   (``DEC_BUILT_ARROW_JOINS_ITS_ENDS``), which 16 of the 27 labels leaving a
   fork do not give; the bodies of ``DEC_BOARD_ARROW_IS_ITS_BINDINGS`` and
   ``DEC_BOARD_PHASE_ARROW_IS_ITS_BINDINGS``, which said check 2 counts
   them, say so.

   **Requirements.** ``CREQ_COMMAND_PRINTS_STRUCTURE``'s body and
   ``USE_COMMAND_CHECK`` gain a tool's secrets and network, printed so a
   GitHub step is told from a tool step; its statement stands.

   **Build order.**

   1. The plan and its decisions.
   2. ``agconflo-cli``: each tool instance printed with its secrets and
      whether it asks for the network. Verified by the command line's
      structure test.
   3. ``board-check built NEEDS STRUCTURE [--complete]``: the
      correspondence ``NOTE_BUILT_CHECK_EXPECTED`` sets out, both ways.
      Verified by its tests, each damaging a sound sample of the board's
      shapes.
   4. ``scripts/built-check.sh``, in the hook and CI's docs job beside the
      board check: the needs queried, the workflow's structure printed
      where its manifest exists and empty where not. Verified by its run
      on the real needs, every phase named not built, and on a damaged
      copy.

   **Pitfalls.**

   1. A label naming a need of the wrong kind, a binding labelled with a
      step: refused as built otherwise than its need.
   2. A step inside a loop's workflow placed by its section alone: with
      none, the instance invoking that workflow holds it.
   3. A workflow invoking itself, printed with ``again``: followed once.
   4. A need named in two labels where it may be built once, a step or a
      part: refused as built twice.
   5. A whole phase removed passing as not built: ``--complete`` holds it
      once stage 4 ends, and each phase's own pull request holds it until
      then.
   6. A note taken for a route: a mark beginning "**Net:**" is built by
      nothing, and one labelled is refused.

   **Tests.** Positive: a sample of every construct sound, both ways
   clean; an empty structure naming every phase not built and passing;
   the same failing with ``--complete``. Error paths, each a drift the
   check exists to catch, made on the sample and expected refused naming
   the need and the element: a step missing from a built phase; an
   instance unlabelled, or labelled with no need or a note; a step built
   twice; each kind changed, a script for a tool, a tool without its
   secret for a GitHub step, an ask without its default, a fork that
   routes nothing; a step in another section; a loop not invoking a
   workflow or taking no list part by part; an arrow built by nothing, one
   joining other ends, one leaving a fork by no route; an order built as a
   binding; a mark built by nothing; a structure that is not one.

   **Most likely wrong:** the rules for routes and marks, which stage 4's
   first phase with a fork meets first. **Cannot be verified here:** that
   stage 4's build fits them, nor which grants ``check`` is given there.
   **Most likely to grow:** the kinds table, as the engine gains forms.

   **Changed from the plan.** With the workflow's manifest present,
   ``scripts/built-check.sh`` stops with exit 2 saying it is not wired
   yet, rather than printing the structure: the models and grants
   ``check`` is given are stage 4's to settle, and nothing exists to test
   them on. An arrow is held to enter its end only where the phases of
   both its ends are built: building the tests' sample showed an arrow
   passed out of a loop by its workflow's ending existing before the phase
   it enters, which would otherwise be refused. A need not built waits on
   the first phase of its ends not built. Tests beyond the plan: an
   instance labelled with an arrow, a workflow printed ``again``, a part
   built twice, a step named by an ending alone, and an invoked workflow
   followed to what makes its output, which the board's snowball loops
   need. Measured through the binary on the real graph: the seven phases
   wait, 268 needs, the 272 less the four notes, in 4 ms; the script adds
   0.14 s to a commit.

.. pull_request:: Check each model step's question and the rules it is given
   :id: PR_162
   :issues: Felix-Ruh/agconflo-issues#4

   **Scope.** Stage 3 of ``PR_151``, check 3's first half: each model step
   of the one workflow asks the question the graph records for it word for
   word, and is given the rules of its activity. A question is a need of
   its own, linked to its step and its activity
   (``DEC_BOARD_QUESTION_IS_A_NEED``); the step's script holds it
   (``DEC_BOARD_QUESTION_ASKED_WORD_FOR_WORD``); the rules come as a global
   context the step's node type reads (``DEC_BOARD_RULES_GIVEN_AS_GLOBALS``),
   and so does the issue's text, which the board's description says reaches
   most model steps undrawn (``DEC_BOARD_ISSUE_TEXT_A_GLOBAL``). ``board-check
   built`` holds both, phase by phase, beside check 2
   (``DEC_BUILT_CONTENT_CHECKED_WITH_THE_STRUCTURE``), and tells a model step
   from a code step by whether its script asks a model. Out of scope: each
   limit against its decision, check 3's second half, a pull request of
   its own; supplying globals to a run, which nothing does today, measured
   and filed as Felix-Ruh/agconflo-issues#69 and built before stage 4.

   **Requirements.** ``CREQ_COMMAND_PRINTS_STRUCTURE``'s body and
   ``USE_COMMAND_CHECK`` gain each instance's script and its node type's
   globals; its statement stands. The metamodel gains the type
   ``question``, the link ``asked_at`` and ``during`` from a question.

   **Build order.**

   1. The plan and its decisions.
   2. The metamodel: ``question``, ``asked_at``, ``during`` for a
      question, their schema rules, each with a fixture failing without
      it. Verified by ``docs-selftest/``.
   3. ``agconflo-cli``: each instance printed with its script's file and
      its node type's globals. Verified by the command line's test.
   4. ``board-check built --root DIR``: the questions read with the
      needs, each script read from the top manifest's folder, and the
      checks. Verified by its tests, each damaging the sample.
   5. ``scripts/built-check.sh`` querying the questions too. Verified by
      its run on the real graph.

   **Pitfalls.**

   1. A question wrapped otherwise in the script than in the graph:
      compared with every run of blanks taken as one.
   2. A question asked at a code step, or at two steps: refused by the
      schema rules.
   3. A model step whose phase is not built yet held to a question: it
      waits, as check 2's needs do.
   4. A script naming the question's text in a comment only, so the model
      is never asked it: not caught here; check 4's stub runs see the
      prompt sent.
   5. A global's name for an activity spelt otherwise: one rule makes it,
      ``rules_`` and the activity's id without ``ACT_`` in lower case.

   **Tests.** Positive: the sample with questions, scripts and globals
   clean; a question wrapped across lines matching. Error paths, each a
   drift the check exists to catch: a question reworded in the script; a
   model step no question is asked at, or two; a node type reading no
   global of its activity's rules, or another activity's; a model step
   whose script asks no model, and a code step whose script asks one; a
   script the structure names that cannot be read; each schema rule's
   offender.

   **Most likely wrong:** telling a script that asks a model by
   ``host.complete`` and ``host.decide`` in its text, which a module
   required by it could do instead. **Cannot be verified here:** the
   globals given to a run, until Felix-Ruh/agconflo-issues#69. **Most
   likely to grow:** the questions themselves, one for each of the 48
   model steps, written in stage 4.

   **Changed from the plan.** The review found the top workflow's scripts
   looked for in its manifest's folder a second time where the top
   manifest is given with its folder, since the printout names the top
   manifest as given and an invoked one from the top manifest's folder;
   the top workflow's scripts are read at ``--root`` itself, with a test
   that failed before the fix. Refused beyond the plan: a label naming a
   question, and a model step whose instance names no script. A question
   is no need to build, so it neither waits nor is refused as unbuilt.
   Measured through the script on the real graph: no question is recorded
   yet, every phase waits, and a structure building one real model step
   with a script refuses it as one no question is asked at.

.. pull_request:: Run the issue workflow at the local model's native context of 1048576 tokens
   :id: PR_163

   **Scope.** The maintainer moved the machine's Strata preset from 409600
   tokens to 1048576, the local model's native length, on 2026-12-20 and
   asked for every client to follow it. The issue workflow's mapping still
   gives ``local`` 409600, and a model call whose request and answer have
   taken as many tokens as its model holds sends no further request
   (``DEC_FIRST_MODEL_NOT_KNOWN_TOO_SMALL``), so a step would stop at 40 %
   of what the server holds. ``DEC_ISSUE_WORKFLOW_AT_NATIVE_CONTEXT``
   supersedes ``DEC_ISSUE_WORKFLOW_ON_STRATA`` with 1048576, on
   ``EVD_LOCAL_MODEL_NATIVE_CONTEXT`` and
   ``EVD_STRATA_WHOLE_CONTEXT_MEASURED``. Rejected: keeping 409600, which
   cuts steps off short of the server; 614400, the maintainer's fallback
   should the machine stutter, which the mapping would then follow. The
   ceiling of 131072 stays (``DEC_ISSUE_WORKFLOW_CEILING``). Out of scope:
   the cause of the call that failed during a start
   (Felix-Ruh/agconflo-issues#47), which a longer start may meet again; a
   run on the model's whole window, minutes a request. Cuttable: the live
   check from a stopped server.

   **Requirements.** None changes.

   **Build order.**

   1. This plan, the decision proposed and its two evidence needs.
   2. The decision accepted with the maintainer's approval, the one it
      supersedes marked so.
   3. ``workflows/issue/models.toml`` at 1048576; the needs naming the old
      decision pointed at the new one; the issue workflow's page saying how
      long a start takes now; the stub reporting the tokens it is told; the
      tests below with their test cases and test runs.
   4. The live check, recorded as evidence.

   **Pitfalls.**

   1. A start of the server at 1048576 takes 34 to 140 s instead of 24 to
      30 (``EVD_STRATA_WHOLE_CONTEXT_MEASURED``), and a call that met a start
      once failed after 31 s (``EVD_MODEL_CALL_FAILED_DURING_A_START``): the
      live check sends its first call to a stopped server.
   2. A test reading a copy of the mapping would pass with 409600 left in
      the file: the tests read the repository's own, its one endpoint
      replaced by the stub's, and assert that the replacement happened.
   3. The stub reports one token each way today; usage it reports must
      reach what the step knows, or the tests prove nothing. The mapping
      reverted to 409600 must fail the positive and the defect-catching
      test, and one larger than the window the error-path test.
   4. Strata takes a request whose prompt and answer fit in all but 8 tokens
      of its window and shortens a longer answer to the room left: a step
      known in those last 8 tokens is still sent on, and refused, as before.
   5. Should the machine fall back to 614400, the mapping must follow, or a
      step between the two is refused by the server instead of cut off by
      the roster.

   **Tests.** In ``model_map``, on the repository's own mapping, its
   endpoint the stub's. Positive: it reads, the role worker mapped to
   ``local`` alone, holding 1048576 with a ceiling of 131072.
   Defect-catching: a call whose first answer, a tool call, reports 500,000
   tokens sends its second request to ``local``; with 409600 it fails as
   outgrown. Error path: a call whose first answer reports 1048576 tokens
   sends no second request and fails as outgrown, naming the role and
   1048576, the stub having been sent one request: the roster keeps a step
   from sending the server a request it has no room for. Revert proof: the
   mapping at 409600 fails the first two.

   **Most likely wrong:** a slowdown the measurements missed under the
   maintainer's other use of the machine. **Cannot be verified here:** a
   step that really grows past 409600 tokens, a run of minutes a request.
   **Most likely to grow:** the 614400 fallback. **Estimate:** 1.5 h.

.. pull_request:: Run loops one after another, gone back to from several forks, their exits joined
   :id: PR_167
   :issues: Felix-Ruh/agconflo-issues#70

   **Scope.** Four shapes a workflow needs in one document are refused as
   defects of its wiring (``EVD_LOOPS_IN_A_ROW_REFUSED``): a loop entered
   from another loop's exit, rounds among them; a loop gone back to from
   several forks; a step after the exits of several forks; and an input only
   one of several ways back makes. A route out of a loop is taken at most
   once, so what follows it is read as what was made once is, and so is
   what the ended loop made on its last pass
   (``DEC_LOOP_EXIT_COMES_ONCE``). An instance's passes are held as those of
   one loop on which its routers took certain routes
   (``DEC_PASSES_ARE_A_LOOPS_ROUTES``), those routes as decision diagrams
   (``DEC_ROUTES_AS_DECISION_DIAGRAMS``). ``either`` takes sources that
   leave a branch uncovered, where the run can still end once it is taken,
   and ``first`` beside it (``DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON``). A
   binding may say what is read on a pass its source is not made on
   (``DEC_OTHERWISE_DECLARED_ON_THE_BINDING``,
   ``DEC_OTHERWISE_RECORDED_AS_A_FIRST``). Refused still: a loop inside
   another in one graph, and inputs no pass takes together
   (``DEC_NEVER_TOGETHER_IS_WIRING``). Cuttable: ``otherwise``, a commit of
   its own.

   **Requirements.** Added: features and component requirements for an
   ended loop read by what follows it, a loop gone round by several ways,
   and a text read where nothing is made. Changed, each with its change
   record: ``FEAT_ALTERNATIVES_CHECKED`` and
   ``CREQ_VALIDATOR_REPORTS_SHARED_SOURCES``, which reject a binding for any
   branch making none of its sources. Their parent wants a workflow to go on
   from alternative branches in one node and says nothing of a branch
   beside them; "it waits for ever", their reason, was the engine's own way
   of counting passes. Superseded: ``DEC_UNPAIRED_IS_WIRING`` and
   ``DEC_ALTERNATIVES_IN_ONE_BINDING``.

   **Build order.**

   1. This plan, its decisions proposed, its evidence.
   2. ``agconflo-core``: the clock and the scheduler on the new form;
      ``either`` with branches uncovered; the changed requirements; the
      usage. Verified by the core's tests, by whole runs of the shapes
      below, and by a property over generated workflows.
   3. ``either`` beside ``first`` read and written; the usage.
   4. ``otherwise`` read, written, checked, given, recorded and printed; the
      usage.
   5. The measured shapes run through the command line, and the costs.

   **Pitfalls.**

   1. A step given the context of another pass, silently: the invariant
      below is tested over generated workflows from each run's own
      activations, without asking the clock.
   2. A workflow accepted until now refused, or run otherwise: random
      workflows are run by the engine before and after, outside the
      repository, and compared activation by activation.
   3. A loop's exit read on passes the loop itself drives, one too many.
   4. An exit taken for one while another way back still leads round.
   5. ``first`` read on the first pass of the reader rather than of the
      loop, by a step on a branch or off the loop.
   6. A refusal that blames no router the author can see: each names every
      input's passes.
   7. The text read otherwise given while the context is still to come.
   8. Sets of routes growing with every choice: held once each, bounded by
      a test.

   **Tests.** Positive: the shapes measured; four loops in rounds side by
   side after one exit, read by a step itself on a loop; three loops in a
   row whose last exit is read beside the first's; an edit gone back to
   from two routers and from a step behind a third; a loop whose body takes
   a list part by part; an order across an exit; a step reading a fork's
   exit and each pass of a later loop. Each written in both orders and
   resumed from every record of its run. The property, over generated
   workflows: no activation is made from two passes of one step but across
   a first context, and a run whose routers leave their loops ends. Error
   paths, at length, as an author reads them: a loop inside a loop; two
   inputs parted at a router two loops up; an exit beside passes its loop
   drives; two ways back one pass could both take; a branch forgotten in
   an ``either``, named; a hint made on a way back its reader is not on;
   a record whose text read otherwise is not the workflow's.

   **Most likely wrong:** a pairing no test shape reaches; the comparison
   with the engine before covers only what that one accepted. **Cannot be
   verified here:** the one workflow's own loops, not built yet. **Most
   likely to grow:** the refusals, as authors meet them.

   **Changed from the plan.** The comparison with the engine before found
   what the shapes did not (``EVD_PASSES_COMPARED_ON_RANDOM_WORKFLOWS``): a
   first context given on the reader's first pass rather than the loop's,
   silently; a step after an exit no alternative to one on the loop; and,
   with ``otherwise``, a step gone round for ever on passes nothing came
   back on. Each was fixed in the commit it belongs to, with a test. Twenty
   of 103,308 runs differ from the old engine's, where that one held a step
   for ever or gave it a later pass's context, and one workflow of 8,610 is
   refused that it passed or refused by the order its steps are written in;
   so the second pitfall is met but for those. A loop's exit beside a history
   that loop drives, which the first build took, stays refused. Two forks of
   one pass are read together where one route of each makes both, inside a
   loop as outside one, which the plan did not say. A refusal names the
   router its inputs part at, where one does. Three conditions no test could
   fail without were left out, among them a check of whether a loop is a
   step's own, which the order the loops are worked out in already answers. A
   fourth passed ``either`` read otherwise though a branch of its routers
   leads to no end; a run taking it could only stop, so it is refused as any
   is. The feature planned for a loop gone round by several ways was not
   needed: a first context beside several sources is what
   ``FEAT_FIRST_CONTEXT_DECLARED`` and ``FEAT_BINDING_TAKES_WHICHEVER``
   already say. ``agconflo check`` and ``run`` on a chain of 400 steps take
   less time than before (``EVD_LOOPS_IN_A_ROW_RUN``).

   Merged with ``PR_165``, a global's supplier still runs on the run's one
   pass and waits for no route; one behind an exit is refused, though it runs
   once at most, as it may never run. With ``PR_168``, a list no ending stops
   is no fork here either, an order after an ending and a branch the run ends
   on are told as routes are, and an ending a list goes on at may be read
   otherwise. The record's version is ``PR_169``'s: the table of the texts
   read otherwise stands only in the record of a workflow declaring one. The
   comparison run again with lists going on, between the integration branch
   and the merge, found no difference of another kind
   (``EVD_PASSES_COMPARED_ON_RANDOM_WORKFLOWS``).

.. pull_request:: Let a workflow go on from what a tool did, and a script call one
   :id: PR_169
   :issues: Felix-Ruh/agconflo-issues#72

   **Scope.** What one block of the one development workflow does with a
   tool takes three instances today (``EVD_TOOL_RESULTS_NOT_GONE_ON_FROM``).
   Four things, each usable alone and each cuttable: a run tool with a fixed
   command ends its step at the first of two endings where it exits 0 and at
   the second otherwise (``DEC_TOOL_ENDS_BY_EXIT_STATUS``); ``must_succeed``
   fails the step where it does not (``DEC_TOOL_MUST_SUCCEED``); ``list``
   makes what it prints a list of items (``DEC_TOOL_PRINTS_A_LIST``); and a
   script calls the node types its instance names under ``uses`` with
   ``host.call`` (``DEC_USES_APART_FROM_CALLS``,
   ``DEC_SCRIPT_CALL_IS_AN_ACTIVATION``). A command that never ran or was
   stopped at its time limit is no answer
   (``DEC_COMMAND_WITHOUT_AN_ANSWER_FAILS``), nor is a list that was cut
   (``DEC_CUT_LIST_FAILS_ITS_STEP``). A model's call is answered as before
   (``DEC_MODELS_CALL_ANSWERED_AS_ANY``). Out of scope: a list handed to an
   invoked workflow, whose inputs are texts
   (Felix-Ruh/agconflo-issues#73); more than two ways out of a command.

   **Requirements.** Added: four goals, and below them the project reader
   reading and refusing what a tool's entry says; the sandbox telling a
   command stopped and an output not whole; the runner answering the step;
   the topology reader, writer and validator for ``uses``; the run and its
   record taking a script's call; the script host making it. Changed, with a
   change record: ``FEAT_TOOL_STATUS_APART``, which has the output of every
   step that ran a command hold its status as a part, more than its parent
   asks of one that has an output only where the status is 0. In its body
   alone: ``CREQ_HOST_TAKES_THE_ENDING_RETURNED``, whose "a call's step has
   no ending" ends with a script's call.

   **Build order.**

   1. The plan: goals, evidence and decisions.
   2. ``agconflo-runner`` and ``agconflo-lua``: a stopped command told apart;
      a tool's step ending by its status or failing as ``must_succeed``;
      ``check`` refusing what no run could do. Verified by the sandbox's,
      performer's and runner's tests and through the binary.
   3. The printed list. Verified the same way.
   4. ``agconflo-core``: ``uses`` read, written and checked; a script's call
      taken, given its ending and recorded. Verified by the core's tests.
   5. ``agconflo-lua``, ``agconflo-runner`` and ``agconflo-cli``:
      ``host.call`` and ``host.uses``; the structure printed. Verified by
      the script host's tests and through the binary, resumed at every
      record.

   **Pitfalls.**

   1. A command that exits 137 itself, killed for its memory, taken for one
      stopped at its limit: the wrapper says that the command ended.
   2. A model's call to a tool with endings refused by the run, which gives a
      call none: the ending goes only with a step's own and a script's call.
   3. A list whose last line end makes an empty item, or an empty list one
      item: a blank piece is none.
   4. A warning taken for an item: the list is standard output alone.
   5. A script run again after a call calling again: its calls answered from
      the record in order, before anything is performed.
   6. A script's inputs in another order each process: taken in the order
      the node type declares its parameters.
   7. A provider naming a model's call as a script's is named: the record
      says which made it, and each is looked for among its own.
   8. ``return host.call(...)`` refused as a context the run holds: what a
      call gave is held with the calling step until that is done.
   9. A step answered by hand after the engine failed, where a text can name
      no ending and is no list: refused, the run left as it was.

   **Tests.** Positive: a tool at each ending, in a loop, an item of a list
   ending elsewhere; a list of none, one and many, blank lines and another
   separator; a script calling a tool, an invoked workflow and a scripted
   type, before and after a model, in a router's script. Error paths, at
   length: a command stopped at its limit, one that killed its wrapper, one
   handed a NUL, for each of the three; a list cut and one that filled
   ``/tmp``; another status than 0, its failure kept as the pass's result; a
   call failing in the middle of three, alone and kept; every record of a
   run of calls resumed, no command run twice; a record whose call differs;
   a script calling what its instance does not name, with a parameter
   missing, unknown, of another type and of no context; a secret tool under
   ``uses`` beside a model that is not offered it, and under both keys;
   ``check``'s refusals, each read as a sentence.

   **Most likely wrong:** a blank piece as no item, where a list some day
   means one. **Cannot be verified here:** a command killed for its memory.
   **Most likely to grow:** the ways out of a command, should a workflow draw
   a third.

   **Changed from the plan.** A list's entry was first to name the type of
   its items beside their separator; ``list`` is the separator alone, since
   ``check`` refuses a list read part by part whose type is not the
   parameter's, so the key could hold one value only
   (``DEC_TOOL_PRINTS_A_LIST``). A step whose command had to succeed gives
   back only what was printed, asked for while it was built
   (``DEC_SUCCEEDED_GIVES_WHAT_WAS_PRINTED``), so ``FEAT_TOOL_STATUS_APART``
   changed in build step 2 and not with the list. Added beyond the plan:
   ``each = true`` over a tool that prints no list is refused before a run
   (``DEC_PARTS_OF_A_TOOL_NEED_ITS_LIST``); the wrapper says that a command
   ended and what of its output was lost (``DEC_COMMAND_END_TOLD``); and a
   model's call to a scripted node type or a workflow with endings takes its
   output, where the ending failed the model's step before. What the issue
   counted as one run of a list's reader was two, one on the status line
   (``EVD_TOOL_RESULTS_NOT_GONE_ON_FROM``).

   Measured: a tool's step takes as long as before, 98 ms against 96, the
   median of 40 each, and over 16 commands in two images its output and its
   status are the same bytes. Going through a list of 1500 items takes 39 s
   in a debug build, as it did before: the record is written whole after
   each step.

   Merged with ``PR_165``, an instance reads as its own the globals of what
   its script may call, as it does those of what its model may: it waits for
   them, a run not given one is refused, and what a run does not provide
   under ``uses`` is withheld as under ``calls``. With ``PR_168``, a list a
   tool judges goes on past its second ending where the binding says so, and
   the record moves to version 16.

.. pull_request:: Let endings keep a list going, end a workflow on a branch, and order a step
   :id: PR_168
   :issues: Felix-Ruh/agconflo-issues#71

   **Scope.** What ``PR_160``'s endings cannot say, each measured. A list
   stops at the first part ending otherwise
   (``EVD_LIST_STOPS_AT_A_JUDGED_ITEM``): beside ``each = true``, ``goes_on
   = ["broken"]`` names the endings the list goes on past
   (``DEC_LIST_GOES_ON_AT_NAMED_ENDINGS``), and once it was gone through the
   readers of each are given the parts that ended there, all on one pass
   (``DEC_LIST_GONE_THROUGH_ENDS_TOGETHER``). A workflow cannot end where a
   router takes a branch (``EVD_NO_ENDING_ON_A_BRANCH``): an ending names a
   router, its branch and the input that is the result
   (``DEC_WORKFLOW_ENDS_ON_A_BRANCH``), the branch naming no instance
   (``DEC_ENDING_BRANCH_NAMES_NO_INSTANCE``), and a script, a person and a
   default take a branch by its name (``DEC_BRANCH_TAKEN_BY_ITS_NAME``). An
   order names the ending it is kept on (``EVD_ORDER_KEPT_AT_EVERY_ENDING``,
   ``DEC_ORDER_AFTER_AN_ENDING``). ``most = 3`` takes a list no further than
   its first three parts, said in the record and on standard error
   (``DEC_LIST_TAKEN_SHORT_BY_ITS_BINDING``,
   ``DEC_SHORT_LIST_TOLD_WHERE_THE_RUN_STOPS``). The record moves to
   version 15 (``DEC_RECORD_HOLDS_WHAT_A_LIST_CAME_TO``). One defect met
   while measuring is put right first: a text made at one ending refused for
   the reader of another (``EVD_TEXT_REFUSED_FOR_ANOTHER_ENDINGS_READER``).
   Out of scope: one ending of a workflow reached two ways; a list with
   endings taken in rounds, refused as before; a tool's step with endings.
   Cuttable: the default naming no instance beside another such branch.

   **Requirements.** Added: two goals, a list whose items are told apart by
   how each ended and one taken no further than a number the workflow sets;
   their features, those of a run ending on a branch, a branch taken by its
   name and an order after an ending; the reader's, writer's, validator's,
   scheduler's, run's, record's, script host's, runner's and command line's
   requirements for each. Changed, each with its change record:
   ``FEAT_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST`` and
   ``CREQ_SCHEDULER_PART_ENDING_ELSEWHERE``, which say by an ending's place
   that it stops the list and are wrong for their goal, that the workflow
   goes on according to the way reached, the second justification; and
   ``CREQ_VALIDATOR_ENDINGS_RESOLVE``, which reports every ending naming a
   router, because a feature it answers to is new, the first. Superseded:
   ``DEC_PART_ENDING_ELSEWHERE_STOPS_ITS_LIST``. Kept:
   ``DEC_ROUTER_BRANCHES_DECLARED``, a route of instances still one of the
   declared sets, and ``CREQ_VALIDATOR_BRANCHES``, whose body says when two
   branches naming none repeat one another.

   **Build order.**

   1. ``agconflo-core``: an output held to its readers' lists only by the
      readers taking the ending it was made at. Verified by the run's test.
   2. An order after an ending: read, written, checked, paired, kept and
      printed. Verified by the reader's, writer's, validator's and run's
      tests.
   3. A workflow ending on a branch and a branch taken by its name, from the
      reader to the command line, the record at version 15. Verified by
      tests at each, and through the binary.
   4. A list going on at named endings. Verified by the same, and by a
      property over lists of any endings.
   5. A list taken short, told by the runner and the command line.
   6. One workflow holding all four through the binary, the cost measured,
      and what the whole review finds.

   **Pitfalls.**

   1. Two endings gone on at on passes of their own: a step reading both
      refused or waiting for ever, and ``either`` of them accepted.
   2. A list stopped on one pass of a loop and gone through on the next:
      each pass's compositions read from another's.
   3. A resume from a record cut between the last part and the gathering, or
      after it, giving the compositions other identifiers.
   4. ``route = []`` replayed as going nowhere where it took a branch.
   5. A workflow ending on two endings of one list, made at once: refused,
      as a run could not tell which.
   6. A person answering nothing where two branches name nothing: refused,
      the run held, not taken as the first.
   7. A branch naming no instance called as an instance another names: a
      person's answer would take the other.
   8. An order after an ending nobody else takes: ``check`` still calling
      that ending untaken.
   9. A nested list's going on lost on the way up: an invoked workflow's
      ending passed on is its step's, and only the invoking binding says
      whether its own list goes on.
   10. A list cut at ``most`` told twice, or told where a part stopped it
       before.
   11. A workflow using none of this changed in any way but its record's
       version.

   **Tests.** Positive: a list of three whose second part ends at an ending
   gone on at, at a stopping one, and at both in turn; no part ending at one
   gone on at, its reader given an empty list and a reader taking it part by
   part running for none; both one workflow within another; a branch ending
   a workflow invoked for each item; a default reaching such an ending; a
   list of five taken to three. A property: over lists of any endings, what
   each reader is given is what a plain sort of the parts gives. Error
   paths, at length, since each would otherwise end a run stuck or route it
   where nobody said: every refusal, naming which it is; an order after an
   ending never reached, its instance never run; a branch no instance
   declares, by a script and by a person, who answers again; nothing named
   where two branches name nothing; a record whose compositions, counts or
   branch are not the run's. Each run resumed from every record it handed
   over. A workflow of ``PR_160`` giving the same results as before.

   **Most likely wrong:** the readers of an ending gone on at running where
   no part ended there, which a workflow may want skipped; it can say so
   with a router reading the empty list. **Cannot be verified here:** the
   four merged with the three features built beside them. **Most likely to
   grow:** the record and the runner, as before.

   **Changed from the plan.** A list whose every ending goes on may be taken
   in rounds, asked for while this was built, as the drafted documents of a
   workflow needed it: nothing it does leaves the loop, so it is left out of
   the clock's forks (``DEC_LIST_NEVER_STOPPING_IS_NO_FORK``). With an ending
   that stops it, rounds stay refused. Three defects of the engine as it was
   were met and put right, each with a test failing without it. A part that
   stops a list, a text its reader takes part by part, gave that reader an
   empty list and is refused now, beside the text refused for the reader of
   another ending the plan names. A run whose output or ending is made in
   rounds ended after the first round
   (``EVD_ROUNDS_CUT_SHORT_BY_THE_OUTPUT``,
   ``CREQ_RUN_ENDS_ONCE_ROUNDS_HAVE``). The writer wrote a binding holding a
   number anew whatever had changed. An empty ``goes_on`` is refused, which
   the plan did not say, as is a branch naming none called as an instance
   beside it. The list a step keeping its items' failures gives back stays
   refused to a reader taking it part by part
   (``CREQ_VALIDATOR_EACH_NOT_OF_FAILED``), also at an ending no failed item
   can reach: that would be a requirement changed for work not asked. Merged
   with ``PR_165``: a step behind an ending may supply a global only where the
   ending is of a list going on at every one, as it then runs exactly once,
   which ``USE_GLOBALS`` now says. Cost on a 400-step chain using none of
   this, debug builds, least of nine: ``check`` 6.7 s before and 6.5 s after,
   ``run`` 9.4 s and 9.1 s; a list of 300 parts 1.4 s and 1.4 s.

.. pull_request:: Supply a run with the global contexts its node types read
   :id: PR_165
   :issues: Felix-Ruh/agconflo-issues#69

   **Scope.** A node type may declare the global context types it reads, and
   nothing supplies them: every step reading one runs without it and nobody
   is told (``EVD_GLOBAL_READ_AS_NOTHING``). Here a workflow document's
   ``[globals]`` table names the instance whose output supplies a type, and
   each other global its nodes read is an argument of its run
   (``DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT``), given with ``--global``
   and ``--global-file`` (``DEC_GLOBAL_GIVEN_BY_ITS_TYPE``). An invoked
   workflow that does not supply one it needs is handed the invoking run's,
   through any depth, without its being written at each level
   (``DEC_GLOBAL_HANDED_ON_BY_THE_INVOKING_RUN``). A global has one context
   for a run, so what supplies it makes one output
   (``DEC_GLOBAL_ONE_CONTEXT_A_RUN``), and its readers wait for it
   (``DEC_GLOBAL_WAITED_FOR``). A step is given it as an input named by its
   type, recorded as one (``DEC_GLOBAL_GIVEN_AS_AN_INPUT``); the record holds
   those given to the run (``DEC_GLOBAL_ARGUMENTS_RECORDED_APART``). Scripts,
   persons, routers, tools fixing their command and steps a model calls read
   globals alike; a tool whose command is not handed one its node type reads
   is refused. ``agconflo check`` names what a run must be given, and
   ``--structure`` where each global comes from
   (``DEC_GLOBAL_NEEDS_TOLD_BY_CHECK``). Out of scope: a supplier on a loop,
   on a router's branch or with endings, which is refused.

   **Refused before anything runs.** By ``check`` and ``run``: a ``[globals]``
   entry naming no instance, an instance making another type or a router, or
   a type nothing in the workflow reads; a supplier that could make no output
   or more than one; one that waits on a reader of its own global; a node type
   two of whose inputs would share a name; a node type invoking a workflow and
   declaring a global that workflow does not need; a tool not handed a global
   its node type reads. By ``run``: a global not given and supplied by
   nothing, one given that nothing reads, one an instance supplies given too,
   and one given twice.

   **Requirements.** Added: the goal of a context many steps read without a
   wire to each; its features for a global given, handed on, refused and
   told; the reader, writer, validator, scheduler, run, record, project
   reader, runner and command line requirements for each. No statement
   changes. Three bodies say nothing supplies a global and are brought up to
   date: ``ARCH_RUN``, ``CREQ_SCHEDULER_ACTIVATION_CARRIES`` and
   ``CREQ_COMMAND_PRINTS_STRUCTURE``; ``TEST_SCHEDULER_GLOBALS_ARE_NOT_GIVEN``,
   which holds that an activation carries no global, gives way to one holding
   that it carries each it reads.

   **Build order.**

   1. This plan, its decisions and the measurement.
   2. ``agconflo-core``: ``[globals]`` read, written and checked. Verified by
      the reader's, writer's and validator's tests.
   3. ``agconflo-core``: readers waiting for a global and given it, a called
      step too; a run's global arguments held to its signature; the record.
      Verified by the scheduler's, run's, record's and script host's tests.
   4. ``agconflo-runner``: what an invoked workflow needs read into the node
      type invoking it, and given to its run; tools. Verified by the project
      reader's and runner's tests.
   5. ``agconflo-cli``: the flags, what ``check`` names, the structure; the
      measured shapes run through the binary; the cost. Verified by the
      command line's tests.

   **Pitfalls.**

   1. An empty list gathered before the global its instance reads is there:
      a gathering waits as an activation does.
   2. A supplier waiting on a reader through an order, a list in rounds, an
      invoked workflow or a call: the run would stop with nothing to do. Each
      is followed.
   3. A supplier on the run's one pass that is still a fork, by a failure or
      endings of its own: the run's one pass alone does not refuse it.
   4. A router handing on its inputs: a global among them is no input a
      binding may take from it.
   5. Two inputs of one name in a script's table and a record's, the second
      written over the first: refused, for an invoking node type too, whose
      parameters are named by instances of the invoked workflow.
   6. A workflow invoking itself: what it needs is worked out until nothing
      more is found, not by following it for ever.
   7. A model's call dropped where a setting is empty taking the only reader
      of a global with it: a run given that global would be refused on one
      project and not on another.
   8. An invoked run resumed from its record: it is given nothing anew, and
      its record holds what it was given.
   9. A workflow without globals changed in its run, record or cost.

   **Tests.** Positive: a global from an argument and from an instance, read
   on every pass of a loop, in rounds, by each part of a list, by a called
   step and two workflows deep, the supplier written after its readers; one
   context under one identifier in each; a run resumed from every record it
   kept, the invoked runs' among them; a fixed tool, a person and a router
   given one. Error paths, at length, since each was silent: every refusal
   above, as a person reads it, naming the type and where it is read; a
   record given another global, or none, refused on resume. Through the
   binary: the measured shapes run, checked, printed and refused.

   **Most likely wrong:** refusing a supplier on a branch every path of
   which makes it, which clocks do not tell from one left out. **Cannot be
   verified here:** a model reading one, until a live run. **Most likely to
   grow:** which instances may supply a global, as the clocks learn more of
   loops and forks.

   **Changed from the plan.** A parameter spelt as a global the invoked
   workflow needs is refused by the project reader, at the manifest, and not
   by the validator alone: such a parameter is named by an instance of the
   invoked workflow, which is what has to be renamed. A call a run does not
   provide is kept on its instance apart from the others
   (``CREQ_RUNNER_WITHHELD_CALLS_COUNTED``), so that a run is given the same
   globals whatever its grants. Refused beyond the plan's list: one given
   under an empty name, and one sharing its identifier with another argument,
   which only a caller in Rust can give. The architecture is four needs, one
   for each build step after the plan, and the bodies of
   ``DEC_SIGNATURE_WITH_ENDINGS``,
   ``CREQ_RUNNER_REFUSES_UNGRANTED``, ``CREQ_RUNNER_REFUSES_UNPASSED_PARAMETER``
   and ``CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION`` were brought up to date
   beside the three named. ``--global`` takes no text beginning with ``-``, as
   ``--arg`` takes none, so its usage points to ``--global-file``. Through the
   binary: a loop, rounds, lists two workflows deep and a workflow invoking
   itself read globals of both sources; an invoked workflow edited between a
   stop and its resume, so that it needs another, is refused naming it. Cost
   on a 400-step chain without globals: ``check`` 780 ms before and 790 ms
   after, ``run`` 1400 ms and 1340 ms, both within their spread.

.. pull_request:: Hold the built workflow's limits, questions and handed-on contexts to its board
   :id: PR_166

   **Scope.** Stage 3 of ``PR_151``, check 3's second half: each limit the
   board writes, "3 tries" or "a generous top N", is built at the value the
   decision setting it names. A limit is a decision with a ``value``, linked
   by ``bounds`` to the element of the board it limits
   (``DEC_LIMIT_VALUE_ON_ITS_DECISION``), and ``board-check built`` finds
   the value in the build (``DEC_BUILT_LIMIT_HELD_TO_ITS_DECISION``). With
   it, what walking all 92 steps and 132 arrows against checks 2 and 3 on
   2026-12-21 showed they would refuse though the board draws it: a block
   asking several questions (``DEC_BOARD_BLOCK_OF_SEVERAL_QUESTIONS``), or
   one that other blocks ask too (``DEC_BOARD_QUESTION_SHARED``); a question
   asked through a module (``DEC_BUILT_SCRIPT_READ_WITH_ITS_MODULES``); a context a step
   needs from further back than the arrow into it
   (``DEC_BOARD_CONTEXT_HANDED_ALONG_ITS_ARROWS``); and a route only a
   step's text names, "or again" (``DEC_BOARD_ROUTE_IN_A_STEPS_TEXT``). Out
   of scope: what the engine lacks for the board, found on the same walk,
   filed as Felix-Ruh/agconflo-issues#70 to #73 and built beside this;
   the build itself.

   **Requirements.** ``CREQ_COMMAND_PRINTS_STRUCTURE``'s body and
   ``USE_COMMAND_CHECK`` gain each workflow's modules, its statement
   stands. ``DEC_BUILT_ARROW_JOINS_ITS_ENDS``, proposed in ``PR_161``, is
   restated for a path of arrows. The metamodel gains the field ``value``
   and the link ``bounds``, and loses the rule holding a question to one
   step.

   **Build order.**

   1. This plan and its decisions.
   2. The metamodel: ``value``, ``bounds``, their schema rules, each with a
      fixture failing without it; a question at several steps conformant.
      Verified by ``docs-selftest/`` and ``ubc config``.
   3. ``agconflo-cli``: each workflow printed with its modules. Verified by
      the command line's test.
   4. ``board-check built``: a step's script read with the modules it
      requires; every question asked at it held, as many as its text
      counts. Verified by its tests.
   5. ``board-check built``: a binding followed to the maker of an input it
      reads; one labelled with a path of arrows held to the path's ends;
      one labelled with a fork whose text names its route. Verified by its
      tests.
   6. ``board-check built``: each limit, both ways, and the decisions
      setting the board's ten. Verified by its tests, and by the script on
      the real graph.

   **Pitfalls.**

   1. A path of arrows that lets a step read anything: every arrow on it
      is named, each starts where the one before ends, none only orders,
      and each is still built by an element joining its own two ends.
   2. A limit written in a script's comment and not in its code: the line
      naming the decision has to set the value before the comment.
   3. The board's number changed and the decision's not: the value has to
      be among the numbers the bounded element's text writes, where it
      writes any.
   4. A cap built that no decision sets: every ``rounds`` and ``most`` of
      a loop needs a decision bounding the loop or a part holding it.
   5. A module required by a code step that asks a model: the step is then
      refused as asking one, so what code steps share is a module of its
      own.
   6. A module looked for beside the wrong manifest: each is read from the
      folder of the manifest naming it, as a script is.

   **Tests.** Positive: the sample with a limit of each kind, a step of two
   questions, one question at two steps, a question in a module required by
   a module, and a binding along three arrows, clean. Error paths, each a
   drift the check exists to catch, made on the sample: a value other than
   the decision's in a script, in ``rounds`` and in ``most``; the line
   missing, or there twice; a cap no decision sets; a step whose text
   limits it and no decision does; a decision whose value its element's text
   does not write; more or fewer questions than the text counts; one of two
   questions not asked; a path with a gap, one along an arrow that only
   orders, one whose element starts or ends elsewhere, an arrow built by a
   path alone; a route labelled with a step an arrow leaves for the same
   reader; each schema rule's offender.

   **Most likely wrong:** where a limit's line may stand, which stage 4's
   scripts settle. **Cannot be verified here:** the values of the caps the
   board leaves open, until runs are measured. **Most likely to grow:** the
   forms a route takes, as Felix-Ruh/agconflo-issues#71 to #73 add some.
   **Estimate:** 45 min, by ``PR_161`` (30 min) and ``PR_162`` (28 min).

   **Changed from the plan.** A block of several questions was first to be
   one script asking them all. Before that was committed, a search of the
   graph for the wording it changed found it against ``STKH_SMALL_STEPS`` and
   ``DEC_ONE_QUESTION_PER_MODEL_STEP``; it is an instance invoking a workflow
   now, whose model steps ask one question each, and what is inside a block
   is labelled by its questions alone (``DEC_BOARD_BLOCK_DRAWN_CLOSED``). A
   code step may be built so too. The board's limits are ten, bounding
   thirteen of its elements. Beyond the plan's tests: a cap inside a block, a
   phase's limit beside a loop's own, a module two workflows share, a binding
   reading whichever of two was made labelled with both arrows. Three proofs
   were hollow at first and each got the case it lacked. Build steps 4 to 6
   are one commit: one file of code, whose parts rest on each other.

.. pull_request:: Record every question the workflow asks, and read what the engine gains for its board
   :id: PR_171

   **Scope.** The first piece of stage 4 of ``PR_151``, what its phases
   share: each question the 48 model steps of the board ask is a need of
   its own, 67 of them, written together so that they fit one another, most
   of the first phase's and the experiment's worded as the issue workflow
   measured them; and ``board-check built`` reads what the engine gains for
   the board in Felix-Ruh/agconflo-issues#70 to #73, found by holding the
   whole workflow's drafted documents, seven phases and 19 loops, to the
   board with ``--complete``. Out of scope: those documents and their
   scripts, which go in once the engine reads them.

   **Requirements.** None changes, and no decision is new:
   ``DEC_BOARD_QUESTION_IS_A_NEED``, ``DEC_BUILT_ARROW_JOINS_ITS_ENDS`` and
   ``DEC_BOARD_CONTEXT_HANDED_ALONG_ITS_ARROWS`` hold.

   **Build order.**

   1. ``docs/workflows/agconflo-questions``. Verified by the graph's checks
      and by counting: each model step asks one at least, and as many as its
      text writes ("3 model steps").
   2. ``board-check built``: an order naming the ending it is kept on, or
      entering a loop on the loop's instance; an ending of a workflow
      passing on what a router was given; an argument taken inside a loop
      followed out of it; a path of arrows past a fork by no route of the
      fork's, of two arrows or more. Verified by its tests and proofs, and
      by the drafted documents passing.

   **Pitfalls.**

   1. A question that carries its answer's form, which the script adds: the
      two would drift. A question says what is asked and nothing of how the
      answer looks.
   2. A path of one arrow letting a wrong route pass: two are needed.
   3. The field names the engine will print guessed wrong: ``ending`` on an
      order, ``input`` on an ending, no source on a binding of an argument.
      Checked against the engine's printout when its features are merged.

   **Tests.** Positive: each new shape on the sample. Error paths: an order
   without the ending, or after another step; an ending passing on another
   input; an argument labelled with an arrow it does not take; what a fork
   was given labelled with the fork's arrow alone.

   **Most likely wrong:** the questions' wording, which only runs on the
   local model judge. **Cannot be verified here:** the field names, until
   the engine prints them. **Most likely to grow:** the questions, as runs
   show which are answered badly. **Estimate:** 30 min, by ``PR_162``.

.. pull_request:: Build the one workflow's documents and scripts as its board draws them
   :id: PR_172

   **Scope.** Stage 4 of ``PR_151``: ``workflows/agconflo-workflow``, whole.
   Its documents were drafted first and all at once, the top workflow of
   seven phases and a workflow for each of the 19 loops, and held to the
   board with ``--complete`` before any script was written: every need of
   the board but its four notes is named, each step and part built once,
   each arrow joined at both ends. Drafting them showed what the engine
   lacks, built in Felix-Ruh/agconflo-issues#69 to #73; until those are
   merged this branch has the flows and the shared modules and no manifest,
   which ``scripts/built-check.sh`` would refuse. Then the manifests, types,
   scripts and commands go in phase by phase, each held by the checks as its
   section comes. Out of scope: check 4's stub runs (stage 5), live runs.

   **How it is laid out.** The top workflow at the folder's root, each loop
   in a folder of its own, a block asking several questions in
   ``blocks/<name>``. ``lib/`` holds what scripts share: ``ask`` (one
   question, its answer read in a form, asked again up to five times),
   ``forms``, ``sheet`` (named fields handed on as one context, read field
   by field from its parts, and lists). ``commands/`` holds what tools run,
   granted read-only as ``workflow``, a tool's command being ``sh
   workflow/<name>.sh "$1"``. Every context is of the type ``text`` but the
   globals ``issue`` and ``rules_<activity>``.

   **What holds for every step.**

   - A model step's script holds its question in one ``[[...]]`` text and
     calls ``ask.step`` or ``ask.ask`` with the form, ``rules =
     given.rules_<activity>``, ``issue = given.issue`` where it needs it, and
     its facts, those that change least first. Nothing about the form stands
     in the question.
   - A fork is a script with endings returning its reason and the ending; its
     answer has the form ``verdict``, a word and why. An ask is a person's
     router with a default, and a branch naming no instance ends its
     workflow. A person's step shows what it is given and takes text.
   - A step reads what was made further back by a binding labelled with every
     arrow on the way, mostly as an input of the step before.
   - A tool that checks or tests works on a copy made fresh for that run,
     since a container's copy is made once and would hold old code. A tool's
     output is cut at the grants' limit: what must be whole says so and
     fails.
   - An edit is applied to the run's clone by code, committed there unsigned,
     and reaches GitHub only by the commands holding the app's key.

   **Phase 1.** ``understand`` is a block of eight questions (what is asked,
   the kind, the files, how it behaves, the claim, callers, tests, texts)
   giving a sheet. ``candidates`` lists the files, callers, tests and texts
   of the sheet and, by ``names_in``, the files naming what ``how`` names;
   later rounds list what the items turned up and was not yet listed.
   ``what_matters_here`` is a block of two: what matters, what else to look
   at. ``baseline`` and ``gate`` run the project's GATE. The experiment is
   one block, ``blocks/experiment``, used by five steps: a command found (or
   given, for ``base_n`` and a fixed experiment), what it should show, the
   run in a throwaway copy, whether it was carried out, what it showed, what
   was seen; up to three attempts while nothing is settled; its result a
   sheet of claim, command, expected, observed, verdict. ``repro`` wraps it
   with the endings shown and not shown.

   **Phase 2.** ``decisions_to_make`` is a block: the decisions, then the
   alternatives of each, so that each decision's item is the list of its
   alternatives, each naming its decision. ``research_online`` names queries
   and searches them itself, so that an item is one page for one query;
   ``what_does_it_say`` is given the page's text. ``record_the_evidence``
   writes an evidence need. ``write_the_plan`` is a block of five:
   approach, changes, requirements, tests, pitfalls. ``correct_the_plan`` is
   a block asking of each part of the plan a result contradicts, and passes
   the plan on where none does. ``requirements_changed`` holds the plan's
   list to the graph, which a model once named a decision in, and adds those
   the changed files' markers name. ``parent_or_wrong`` also answers that a
   requirement's wording does not change. ``the_work_list``: the record of
   each changed requirement first, then each change, then each text made
   untrue.

   **Phase 3.** ``edit`` answers in the form ``workflow-edit file`` applies,
   or NONE where it changed the graph with its tools or nothing is left to
   do. ``passed`` reads the statuses of applying and checking, and hands on
   the history with this try added. ``approved`` commits. ``four_branches``
   gives each kind the diff and the intent. Writing a test is a block of
   three: the edit, applied by its script; the command running that test
   alone; a case noticed. ``run_it_twice`` runs that command with the change
   and with its commits taken out. ``proves_it`` takes the test out where it
   gives up. ``all_new_tests_run`` runs each test's command and prints a
   result for each. ``any_failed`` lists the failed ones with how often each
   was fixed, and ``test_or_code`` takes the code as wrong after three.

   **Phase 4.** Each of the seven kinds lists hypotheses, as many as found.
   ``rules_and_decisions_of_the_change`` queries the rules of the activities
   the change went through, less what the gate checks, and the decisions the
   nearest markers name. ``all_hypotheses`` drops one said twice in the same
   words. ``score_it`` is a block of two, ``sort`` multiplies them.
   ``base_n`` runs the same command on the code before the change;
   ``older_and_not_asked_for`` asks only where it held there too.

   **Phases 5, 6 and the other exit.** ``seek_n`` is a block of two,
   ``section_n_i`` one asking for each part of the profile's form,
   ``message`` one of three. ``revert_label`` takes one commit out in a copy
   and runs the gate, which must fail; commits of tests, records and the
   graph alone are passed over, and a run that broke down counts as broken,
   not as caught. ``one_commit`` puts the work on the plan's commit.
   ``record_what_went_wrong`` writes a new kind of evidence in a pull
   request of its own.

   **The launcher** makes the clone and the grants, asks the graph for the
   rules of each activity (audience ``all`` or ``workflow``) and hands them
   to the run as globals, starts the search service, refuses an issue that
   has a branch or a pull request already, maps the endings to the board's
   statuses, and tells a draft whose run ended early.

   **Build order.** 1. The flows and the modules. 2. The manifests, types
   and a stub script for each step, the check wired to ``check
   --structure`` in ``scripts/built-check.sh``. 3. The commands and the
   launcher. 4. Each phase's scripts, the first as the pattern for the
   others. 5. ``--complete``.

   **Pitfalls.**

   1. A new Rust test makes Agconflo's own gate fail until
      ``docs/test-runs.json`` is written again, which no step of the board
      does: the profile's GATE has to do it.
   2. A test's commit and a change's touching the same lines, so that the
      change cannot be taken out alone: said as not shown, never as caught.
   3. Prompts holding a tool's "exit status 0" line: such a tool has to
      succeed, and gives back only what it printed.
   4. The review saying one thing eight times in other words, measured as 5
      of 20 before: seen in runs first, since the board draws no step for it.

   **Tests.** The two checks, phase by phase; the modules by a run of their
   own on a stub model, each form read rightly, wrongly and asked again; the
   commands by their own test script.

   **Most likely wrong:** how much one block should hold, which runs show.
   **Cannot be verified here:** quality on the local model. **Most likely to
   grow:** the commands of phase 3. **Estimate:** none yet; no past work is
   like it. To be made from phase 1's own time.

   **Changed from the plan.** The manifests and types went in last and all at
   once, written by a program from the flows and the scripts, once the engine
   took every shape the flows have. The eleven runs of stage 5 came with
   them, as they showed what no reading had: the evidence on an alternative
   did not say which alternative it was on, so no decision could be made; a
   test set right by an edit of one line was run by a command guessed from
   that line; a case noticed while a test was written was lost once the test
   was written again; and one new test failing made the project's gate a
   second failed test (``DEC_BOARD_GATE_AMONG_THE_RESULTS``). The check of
   what the runs took read lists as they were recorded before ``PR_168``.
   The second pitfall stands as written: no run has met it yet.

.. pull_request:: Read an input where it is needed, in a step, a list and an invoked workflow
   :id: PR_174
   :issues: Felix-Ruh/agconflo-issues#73

   **Scope.** A step whose only work is passing something along stands in
   today for each of three things (``EVD_INPUTS_NOT_READ_WHERE_NEEDED``),
   each usable alone and each cuttable. A binding reads an input of any step,
   not of a router alone, on the passes its output would be read on
   (``DEC_INPUT_OF_ANY_STEP``), the whole list where that step takes it part
   by part (``DEC_INPUT_TAKEN_BY_PARTS_IS_ITS_LIST``), and so does a
   workflow's ending (``DEC_ENDING_GIVES_AN_INPUT``). A parameter nothing
   binds takes its argument part by part
   (``DEC_ARGUMENT_TAKEN_PART_BY_PART``), each ``--arg`` for it one item
   (``DEC_EACH_ARGUMENT_TEXT_AN_ITEM``). And a manifest's ``[workflows]``
   entry says which inner parameter each parameter fills, where its name does
   not (``DEC_FILLS_SAID_WHERE_NAMES_DO_NOT``). It stands on ``PR_169``. Out
   of scope: a list handed into an invoked workflow keeping its parts, which
   is Felix-Ruh/agconflo-issues#74's and needed before this is merged; an
   input of another step taken part by part, which no workflow draws.

   **Requirements.** Added: three goals, and below them the topology reader
   and writer reading and writing an argument binding and an ending's input;
   the validator refusing what no run could do with either; the clock and
   the scheduler giving a step's input to its reader; the run refusing an
   argument that is no list; the runner making a list of the texts given; the
   project reader reading and holding ``fills``; the command line printing
   each. Changed, each with its change record:
   ``CREQ_VALIDATOR_ROUTED_INPUT``, which has an input of a step that does
   not route a defect, more than its parents, about routers, ask; and
   ``FEAT_EACH_WIRING_CHECKED``, which rejects every list that is no node's
   output, the workflow's argument among them, where its parents ask that an
   invalid workflow be rejected and this one can be run. Superseded:
   ``DEC_EACH_ONCE_OF_A_NODE_OUTPUT`` and ``DEC_PARAMETER_NAMES_ITS_INSTANCE``,
   the second by its own condition.

   **Build order.**

   1. This plan, its goals, decisions and measurement.
   2. ``agconflo-runner``: ``fills`` read, held to both sides and used.
      Verified by the project reader's and runner's tests and through the
      binary.
   3. ``agconflo-core``, ``agconflo-runner`` and ``agconflo-cli``: an argument
      taken part by part. Verified by the reader's, writer's, validator's,
      run's, record's and runner's tests and through the binary.
   4. ``agconflo-core``: an input of any step read, in a binding, in
      ``either`` and in a workflow's ending, once the branches changing how
      passes are worked out are merged. Verified by the same, in a loop, in
      rounds, resumed, and through the binary two workflows deep.

   **Pitfalls.**

   1. An argument binding counted as binding its parameter: the workflow then
      asks for no argument, and waits for ever. Every place asking what is
      bound is found by hand, and a test asks each.
   2. An argument that is a text taken as a list of nothing: refused at the
      start, and a text from the command line made an item.
   3. Two parameters filling one, or none: the run given an argument twice, or
      refused after every step before it was paid for. Each is refused as the
      manifest is read.
   4. A dotted name read as the wrong pair: looked up among the pairs there
      are.
   5. An input read before its step has run, as it could be: the reader waits,
      or a loop would read the pass before.
   6. An input read through a chain of steps, a first context, whichever of
      several sources, or an argument: each step's own wiring is asked.
   7. The part given in place of the list, for a step taking it part by part.
   8. A cycle closed through an input: found as one through an output is, or
      the run ends able to make no further progress.
   9. A router's input changed by any of it: read as before, its tests
      untouched.

   **Tests.** Positive: each shape alone; an input in a loop, in rounds, of a
   gathered list, through three steps, beside an ending, in ``either`` and as
   a workflow's result; a list given by ``--arg`` once, twice and from a file;
   a list within a list two workflows deep, the inner gone through for each
   part of the outer; ``fills`` for two parameters of one step beside a third
   named by the short form; each resumed from every record. Error paths, at
   length, since each was silent or would be: every refusal of ``check``, as a
   person reads it; a composition of another type's parts given for a list; an
   inner step failing for one part; an argument binding with ``from`` or
   ``rounds`` or ``first`` beside it; ``fills`` naming a parameter there is
   none of, on either side, one bound inside, and one filled twice.

   **Most likely wrong:** each ``--arg`` as one item, where a person may
   expect one text to be split. **Cannot be verified here:** the one
   workflow's own documents, until its branch reads them. **Most likely to
   grow:** what is taken part by part, should a workflow draw a step going
   through what another went through. **Estimate:** 1.5 h, by ``PR_169``.

   **Changed from the plan.** A step handing in what is no list where the
   workflow it invokes takes one fails, saying so, and its ``failed`` may keep
   that; as planned, the whole run was refused in its middle, as one that
   could not start (``CREQ_RUNNER_FAILS_A_STEP_HANDING_NO_LIST``). It showed when
   ``PR_173`` was tried beside this one. An argument also takes ``goes_on`` and
   ``most``, which came with ``PR_168``. Two refusals of before say what to
   write under ``fills``: an instance with several parameters nothing binds,
   and a parameter named as a global.

   ``PR_169``, ``PR_168``, ``PR_167``, ``PR_170`` and ``PR_173`` were merged in as
   they came. ``PR_167`` works out passes anew, so what the fourth step had
   built on the old way was fitted to it: an argument makes no edge, an input
   is an edge as its step's output is, and it is read on the pass of its own
   its step made it on. Five runs try that, each in both orders of writing and
   from every record: an argument in the second of two loops, an input of a
   step on every other pass, one beside ``first`` and ``otherwise``, one at an
   ending, and rounds whose way back is an input. With ``PR_173`` a list of
   lists goes through two workflows deep, the case the plan had wait for it.

   **Changed from the plan, of its fourth build step.** What each step was given
   is held beside what it made, pass by pass, for the steps something reads an
   input of, where the plan had each step's wiring asked again: a chain, a first
   context, whichever of several sources and an argument then need nothing of
   their own, and a router's inputs were held so already. A binding of an input
   may name no ending of a step with endings, since what the step was given
   does not turn on how it ended. Four requirements more than the plan named
   are restated, each with its record: those having the reader and the writer
   refuse an ending beside any input, the reader an ending's input without a
   branch, and the validator every binding naming no ending. A router's input
   beside an ending is refused by the validator, which knows a router.

.. pull_request:: Keep a composition's parts across an invocation
   :id: PR_173

   **Scope.** What a step hands to a workflow it invokes, and what that
   workflow gives back, crosses as the text it renders to: a list made inside
   is refused where it is taken part by part outside, and a script reading
   the parts of what it was handed finds none and is told nothing
   (``EVD_PARTS_GONE_ACROSS_AN_INVOCATION``). Here each context crosses with
   its parts, parts of parts included, each of the type it had
   (``DEC_PARTS_ACROSS_AN_INVOCATION``): an input for a parameter, a global
   handed on, and the result, at an ending or not. It renders to the text
   that crossed before. The branch stands on ``PR_165``, whose handing on of
   globals it changes, and is merged after it. Out of scope: a person's
   answer and what the command line takes, which are texts; a failure, which
   is its reason; an argument taken part by part inside, which is
   Felix-Ruh/agconflo-issues#73's; and a context coming back to the run it
   came from taken as that run's own (``EVD_CROSSING_COST``).

   **Requirements.** Added: the feature of parts kept across an invocation,
   its architecture, and three component requirements: the context value
   makes a context anew from another source, the script host makes the output
   of a step performed elsewhere so, and the runner carries contexts both
   ways. No statement changes. ``CREQ_RUNNER_PERFORMS_INVOKED``,
   ``CREQ_RUNNER_HANDS_ON_GLOBALS`` and ``FEAT_GLOBAL_HANDED_ON`` say that
   text crosses, and it does; their bodies, and every other naming the
   decision superseded, are brought up to date.

   **Build order.**

   1. This plan, its decision and the measurements.
   2. ``agconflo-core``: a context made anew from another source. Verified by
      the context value's tests.
   3. ``agconflo-lua`` and ``agconflo-runner``: a step settled with the
      context the invoked run made, so that its list is taken part by part.
      Verified by the script host's and the runner's tests.
   4. ``agconflo-runner``: inputs and globals handed on so. Verified by the
      runner's and the command line's tests, the measured shapes through the
      binary, and the cost again.

   **Pitfalls.**

   1. A context held at two places made anew at each: one whose parts each
      hold the one below twice, thirty deep, is thirty-one contexts and would
      become a billion. Each is made once.
   2. A nesting followed through the call stack: 100,000 levels end the
      process (``NOTE_CONTEXT_NO_RECURSION``).
   3. The result reported as the invoked run made it: its identifiers are
      ones the invoking run holds, and it is refused, or ones that run's
      source issues later, and the step after is.
   4. Contexts told apart by identifier while made anew: a composition of two
      sources' contexts would lose one of them.
   5. A run stopped between the invoked run's end and the invoking run's
      record of it: the result is made anew a second time, and has to come
      out under the same identifiers.
   6. A record of an invoked run begun before this change, holding a text
      where the invoking step has a composition: resumed as it is.
   7. A result with no part taken for a text: an empty list runs nothing and
      is refused nowhere.
   8. A source running out part way through a composition: the step fails
      saying so, and nothing half made is reported.
   9. A workflow handing only texts across changed in its records or cost.

   **Tests.** Positive: any composition, its types and separators drawn at
   random, handed through an invoked workflow and compared part by part, its
   text byte for byte; a list of lists made inside, each item handed to a
   workflow that takes its parts part by part; a composition handed two
   workflows deep, as an input and as a global; a result at an ending; an
   empty list; a call a model makes, which is answered with the text. Resumed
   from every record a run kept, the invoked runs' as they then stood, each
   reaching the same record. Error paths: a text where a list is taken is
   refused as before; a part of another type than the reader takes is refused
   naming the reader; a source with too few identifiers left fails the step
   and leaves the record as it was; a router's step settled with a context is
   refused with nothing spent. Through the binary: the measured shapes run.

   **Most likely wrong:** leaving a context that comes back a new one, should
   a loop hand many short parts through a workflow on many passes. **Cannot be
   verified here:** a model's lists crossing, until a live run. **Most likely
   to grow:** what ``check`` says of a list that crosses: one holding failed
   items, taken part by part outside, is refused only when it is reported.

   **Changed from the plan.** The plan had every context cross under its own
   type. A step's failure read in place of its output is of another type than
   the parameter or the output it stands for, and crossed as text before:
   handed in, it had the invoked run refused, which an existing test showed,
   and given back by a router's branch, the invoking step, which a test
   written for that showed. Both cross as a text of the declared type
   (``DEC_PARTS_ACROSS_AN_INVOCATION``), so a script on the other side cannot
   tell one from an output, as it could not before. The runner's requirement
   was written with step 4, not step 3, where half of it was not yet true.

   ``PR_168``, ``PR_169``, ``PR_167`` and ``PR_170`` were merged in after step
   4. Three shapes the first two brought are held by tests of their own: a
   script calling a workflow, a list going on past a named ending, and a
   workflow ended by a router's branch with what the router was given.

   Measured again on the merged branch against the integration branch:
   workflows handing only texts across leave the same records byte for byte,
   and those handing compositions records of the sizes ``EVD_CROSSING_COST``
   gives. All 33 revert proofs hold there.

.. pull_request:: Reach GitHub and the web from the one workflow's own commands
   :id: PR_170

   **Scope.** What the one workflow does outside itself, before any manifest
   is written: the commands behind the board's six GitHub steps and the
   comment on a draft whose run ended early, the two behind research
   online, the image they run in, and the start of the search service, all
   under ``workflows/agconflo-workflow``. Each is a file a tool of the
   manifest runs as ``sh workflow/<name>.sh "$1"``
   (``USE_MANIFEST_TOOL_COMMAND``), the folder ``commands/`` granted
   read-only as ``workflow``. GitHub is reached from the container
   (``DEC_GITHUB_REACHED_FROM_A_CONTAINER``) by a token made for the
   command (``DEC_APP_TOKEN_NARROWED_TO_ITS_COMMAND``), the web by a search
   service at the bridge (``DEC_SEARCH_AT_THE_BRIDGES_GATEWAY``) and by a
   command that reaches public addresses alone
   (``DEC_PAGE_FROM_A_CHECKED_ADDRESS``). Out of scope: the manifests, the
   launcher and the session-start hook, which come with the workflow
   itself; the engine, which nothing here changes. Cuttable: the CI job,
   if a runner cannot build the image.

   **Requirements.** None added or changed.

   **Commands.** ``read-issue`` gives an issue and all its comments as
   text; ``open-pull-request`` makes the branch and its draft pull request;
   ``push-plan`` writes the plan into the pull request's need and pushes
   it; ``push-work`` pushes the work and marks the pull request ready;
   ``search-issues`` gives the issues holding any of six words, a list;
   ``file-issue`` files one and gives its number; ``comment`` comments on
   the draft of a run that ended; ``search-web`` gives the title, address
   and excerpt of each result, a list; ``read-page`` gives one page as
   text.

   **Build order.**

   1. This plan, its decisions and the evidence they rest on.
   2. The image and ``prepare.sh``; the start of the search service.
   3. The GitHub commands, and ``test.sh`` proving them against a stub of
      GitHub's API.
   4. The web commands and their tests; the search measured on ten
      questions; one live read of an issue through the container.
   5. The CI job running ``test.sh``.

   **Pitfalls.**

   1. The token in a process list, a file or an answer printed: the stub
      hands out a token the tests look for in all three.
   2. A pull request opened or an issue filed twice after a lost answer:
      only a call GitHub did not take is made again.
   3. A push over somebody else's commit: the branch is only moved forward,
      from the commit GitHub says it is at.
   4. A pull request of another branch retitled through a mixed-up number:
      each push checks that the pull request is the branch's.
   5. An executable bit, a link, a deletion or a binary file lost on the
      way: the tree GitHub makes must have the clone's id.
   6. An issue handed on cut or empty: comments past the first hundred are
      fetched, and what could not be read is said.
   7. A page's address leading into this machine by another spelling, a
      name, a redirect or a second lookup.
   8. A stub that takes anything: it computes ids as git does, checks the
      signature, the dates and the permissions, and answers as GitHub's
      own description of its API says.
   9. A test of a refusal passing because the network was missing: each is
      paired with a plain request that does get through.

   **Tests.** ``commands/test.sh``, through the shell a tool step uses, in a
   container made as the engine makes one. Positive: each command once,
   from the issue read to the pull request ready, with a file executable,
   one deleted, one binary, a link, and a message of quotes and several
   lines. Error paths, at length, each asserting what is said and what was
   left on GitHub: the token refused, the key missing, each status an
   answer may have, an answer that never comes, one lost after GitHub took
   the call, an answer that is no JSON, a rate limit; the base not on
   GitHub, a branch or a pull request there already, a branch moved by
   somebody else, an empty diff; an issue without a text, one that is a
   pull request, one with 230 comments; a separator inside an issue; for a
   page every private range, by number, by name, by redirect and by
   another spelling, a page too long, too slow, without text, not there;
   for the search no result, no engine answering and no service.

   **Most likely wrong:** a permission a narrowed token turns out to lack,
   since only the reading of an issue is tried on the real GitHub.
   **Cannot be verified here:** the pushes, the pull request and the filing
   against the real GitHub. **Most likely to grow:** the reading of pages,
   whose shapes are strangers'.

   **Changed from the plan.** The stub is a crate of the workspace,
   ``workflow-stub``: a first one in Python was never pushed, since the
   repository holds none (``DEC_NO_PYTHON_IN_THE_REPOSITORY``). It serves TLS
   by ``openssl``, so the commands are tested unchanged. The push commands
   take no number of a pull request, as the board hands them none, and find
   it by the run's branch, which is what pitfall 4 comes to. ``push-plan``
   marks the plan's commit in the clone, at the word of whoever builds the
   manifests (``DEC_PLAN_COMMIT_MARKED_IN_THE_CLONE``).

   The review found, each fixed with a case or a trial that failed before:
   ``git`` running a program named in the clone's settings beside the app's
   key (``EVD_CLONE_SETTING_READ_THE_KEY``); the tool image taken away by
   another checkout's build (``EVD_IMAGE_GONE_WITH_ITS_TAG``); a search
   service that never came up again once the checkout it was started from
   was gone, and two of three started at once failing; a page whose main
   element never closes costing 20 s and its text; ``test.sh`` leaving its
   containers behind when its output was closed. Five proofs were hollow at
   first, and their cases were mended.

   Measured: 74 cases in 68 to 73 s on this machine while others used it,
   66 s on a runner of GitHub's, whose job takes two minutes; 90 revert
   proofs, all run again on the merged branch. Known and left: the search rests on two
   engines, one of which stopped within the hour
   (``EVD_OWN_SEARCH_LEFT_WITH_ONE_ENGINE``), and no page of Stack Overflow
   can be read.

.. pull_request:: Run the one workflow on the local model, and put right what the runs show
   :id: PR_175

   **Scope.** Stage 6 of ``PR_151``: whole runs on the local model, on the
   fixtures ``rotate`` and ``wrap`` and then on
   Felix-Ruh/agconflo-issues#41, the maintainer's choice of a first real
   task, each measured and recorded as evidence. What a run shows to be wrong
   in the workflow is put right here. Changed besides: what a run on Agconflo
   needs and a fixture does not. Out of scope: making a run shorter, since
   quality comes first (``DEC_QUALITY_BEFORE_RUNTIME``); what costs time
   without bringing anything is recorded as a flaw.

   **Build order.**

   1. ``--into BRANCH``, and Agconflo's own gate passing inside a tool step.
   2. ``rotate``, judged against its issue and against the run of the issue
      workflow it had: 3 h 56 min, three of its four review fixes changing
      what nobody asked for (``EVD_FIRST_FULL_RUN``).
   3. ``wrap`` likewise: 52 to 81 min.
   4. The issue, on the integration branch, its pull request into that branch.
      The draft of the issue workflow's run on it, Felix-Ruh/agconflo#145, is
      closed and its branch deleted first, as the maintainer ruled on
      2026-12-18.

   **How a run is judged.** By its ending and the commit, read as a
   stranger's: does it do what the issue asks, and nothing else? By each
   phase: what was found that is not so, what was missed that a reader of the
   code sees. By its costs: time, requests, tries refused for their form.

   **Pitfalls.**

   1. A fault put right while a run is under way does not reach it: a run
      works on its own copy of the workflow.
   2. Tests run beside a run slow its model, which works on the processor
      too, so times are upper bounds where work went on beside.
   3. One run is one sample of a model that answers otherwise the next time.
      Nothing is changed for a single bad answer, only for what the wiring or
      a question lets through.

   **Most likely wrong:** how long a run on Agconflo takes. **Cannot be
   verified here:** a run with a person at the asks, which the scenario
   ``whole`` stands in for. **Estimate:** ``rotate`` 1.5 to 3 h from its
   first 30 minutes; ``wrap`` 1 to 2 h; the issue 5 to 9 h, from the issue
   workflow's 1.5 h for understanding and planning alone.

   **Changed from the plan.** ``wrap`` ran before the issue: one experiment
   on Agconflo had taken the issue workflow 40 min, so a fault was cheaper to
   meet on a fixture. ``rotate`` ran twice, since its first run threw a right
   change away (``EVD_FIRST_LIVE_RUN``); the second committed it
   (``EVD_THIRD_LIVE_RUN``). The issue is run after this is merged, from the
   integration branch as planned, and measured in a pull request of its own.

   The runs asked for more of the workflow than the plan foresaw. A test or a
   hypothesis may show what is
   older than the change or what is intended, and the board's two ways were
   each time given a word for it (``DEC_OLDER_DEFECT_A_TEST_MET``,
   ``DEC_TRUE_AND_INTENDED_IS_NO_DEFECT``). A case whose test stands gets no
   second one (``DEC_STANDING_TEST_TAKEN``), and an answer that ends in NONE
   after its reasons is read for what it is (``DEC_NONE_AFTER_OTHER_WORDS``).
   A part of a plan can be left as it is
   (``DEC_UNCHANGED_PART_SAID_IN_ONE_WORD``), and the texts a run leaves are
   held to the length of the project's (``DEC_TEXTS_AS_SHORT_AS_THE_PROJECTS``).
   What costs time without bringing anything was put right where a run
   showed it, not only recorded: an engine only for the tools that ask for
   one (``DEC_ENGINE_ASKED_BY_THE_TOOL``) and the cheap checks after each edit
   (``DEC_EDIT_HELD_TO_THE_CHEAP_CHECKS``).

.. pull_request:: Take the issue and record-goals workflows away
   :id: PR_176

   **Scope.** Stage 7 of ``PR_151``: ``workflows/issue`` and
   ``workflows/record-goals`` are removed, now that ``WORKFLOW_AGCONFLO``
   does their work (``DEC_ONE_WORKFLOW_REPLACES_TWO``). What named them is
   pointed at the one workflow: the session-start hook prepares its image,
   the runner's test of a workflow's model mapping reads its mapping, the
   rules' examples ask of it. Out of scope: ``main``, which gets all of this
   with ``PR_151`` and the maintainer's ok, and the caches and images of the
   old workflows on a machine, which ``main`` uses until then.

   **Their needs.** Their decisions and evidence stay
   (``DEC_ISSUE_WORKFLOW_DECISIONS_KEPT``,
   ``DEC_REPLACED_WORKFLOW_KEPT_AS_A_NEED``). Three stopgaps go with what
   they stood in for; the fourth, steps run one after another, is the
   engine's and stays, now of the one workflow.

   **Build order.** 1. The metamodel: ``replaces``, and a flaw ``gone``,
   each with its fixture. 2. The folders, and what names them in code,
   scripts and the hook. 3. The needs.

   **Pitfalls.** 1. A session on ``main`` and one here share a machine: each
   prepares its own image, and neither takes the other's away. 2. A rule's
   example naming a workflow that is gone: every need's text is searched for
   the two folders and ids.

   **Merged only** once the one workflow has passed its runs (``PR_175``).

.. pull_request:: Run the one workflow on its first issue, and put right what the runs show
   :id: PR_177

   **Scope.** What ``PR_175`` left of stage 6 of ``PR_151``: a whole run of
   the one workflow on Felix-Ruh/agconflo-issues#41, the first on Agconflo
   itself, from the integration branch and into it; and before it one on the
   ``wrap`` fixture with the wrong turn standing in the project that the last
   run there recorded (``EVD_SECOND_LIVE_RUN``). Each is measured and
   recorded, and what it shows to be wrong in the workflow is put right here.
   Out of scope: the work of the issue itself, which its run opens a pull
   request of its own for, and whether the review gets a round to correct the
   change, which is the maintainer's to decide.

   **Build order.**

   1. ``wrap`` with the wrong turn: does the next run plan past it?
   2. The draft Felix-Ruh/agconflo#145 closed and its branch deleted, as the
      maintainer ruled on 2026-12-18, then the issue's run.
   3. The run judged as ``PR_175`` says: its ending, the commit read as a
      stranger's, each phase, its costs.

   **Changed from the plan.** The maintainer gave the ok to merge ``PR_151``
   while the issue's run was in its first phase. What the runs had shown by
   then to be wrong is merged with it, as no defect known is left in what goes
   into ``main`` (``RULE_OWN_FINDINGS_FIXED_BEFORE_THE_MERGE``): an answer's
   length counted in bytes, which had ended a run, and two questions that made
   the issue's first phase more than twice as long, 5.5 min an item where the
   36 items since took 2.1. Judging the issue's run goes into a later pull
   request.

   **Pitfalls.**

   1. The run takes a night, and what is changed here does not reach it. It
      can be stopped, given the changed workflow and gone on with, its record
      answering for what was done; a step whose questions changed after it
      had begun is done again.
   2. Tests run beside it slow its model.
   3. A run ending in a failure of form is not helped by a resume, which is
      answered from the record (``EVD_RUN_ENDED_OVER_A_LENGTH``).

   **Most likely wrong:** how long it takes. **Cannot be verified here:**
   what a second run on the same issue would do. **Estimate:** the issue 8 to
   12 h, from one experiment on Agconflo having taken the issue workflow
   40 min and a run on a fixture 60 to 70 min.

.. pull_request:: Let a run set its change right once before it gives the work up
   :id: PR_178
   :issues: Felix-Ruh/agconflo-issues#77

   **Scope.** The one workflow's way back from "the change is wrong", asked
   for by the maintainer on 2026-12-22 ("yes to both") and approved as
   planned the same day: "I'll take a closer look later at the board, but yes
   that looks right and good". On the board one step, "Corrected already?",
   its four arrows, and a frame "For each attempt". Out of scope: a resume
   that asks a failed step's model anew (Felix-Ruh/agconflo-issues#76).

   **As approved.** A change found wrong goes back to the plan, not to the
   edit alone; once; the second attempt is tested and reviewed whole, with
   the tests that stand; a test showing the change wrong goes the same way as
   the review; and the judge of a hypothesis no longer takes the run's own
   plan as what the project asks for.

   **Build order.**

   1. The board, its snapshot and its needs, and the two checks taught a
      frame that goes round by its own ending.
   2. The flow cut where the plan is written: what follows is the workflow
      ``attempt``, its steps' scripts with it.
   3. The second attempt: the plan written with what was found, what was made
      kept with its commit, the plan's commit beside the work.
   4. Scenarios: wrong twice, and wrong once with its correction.
   5. A run on the local model that goes round, once the run on
      Felix-Ruh/agconflo-issues#41 has left the model free.

   **Pitfalls.**

   1. The commands count the work from the plan's commit on: a second plan on
      top of the work would hide the first attempt from its review and proof.
   2. What a step reads of an earlier phase crosses into the invoked workflow
      as an argument, and one argument fills one input.
   3. A change of the first attempt left out of the second's list would never
      be taken out to prove it.

   **Changed from the plan.** It goes back to "Write the plan" and not, as
   first shown, to "Correct the plan": the board's other way back enters
   there, and what the new plan claims is measured before it is built. The
   frame reaches to the end and not to the end of the review, since the
   findings and the proof read what is made inside it
   (``DEC_BOARD_LOOP_BY_A_LIST_OR_AN_ENDING``). The maintainer has looked at
   the board so changed: "it looks good". It is merged on their word ("yes,
   that can go in") while the first run on the local model that may go round
   is still under way, ahead of the one on Felix-Ruh/agconflo-issues#41: what
   that run shows goes into a later pull request.

   **Most likely wrong:** how a model writes a plan with a first one in
   sight, which no stand-in shows. **Estimate:** 2 to 3 h to build, from the
   day's steps; built in half an hour.

.. pull_request:: The Agconflo workflow's work on issue 41
   :id: PR_183
   :issues: Felix-Ruh/agconflo-issues#41

   The plan its run made, as its steps wrote it::

     APPROACH:
     On its own branch, the issue workflow's run building it. First the record: `Happened::Failed` and `Event::Failed` in `crates/agconflo-core` gain an optional `model` and `tokens`; `refailed` still takes only plain text of the declared type, so the keys ride the event and `refailed` carries them into the re-taken one. The `failed` writer puts `model` and `tokens` beside the event's keys, either left out where not known, the values coming from `ModelFailure::Ceiling`, which already holds them, handed by `scripted.rs`'s `taken_as_declared` to the widened `Run::fail_item`, while `host.rs` keeps charging before failing; a token-less cut writes the model alone, never a guessed count. The reader's `only` allow-list admits the keys, `tokens_in` lists a `Failed` event's pair beside its exchanges, and `VERSION` moves 16 to 17, so an older engine refuses rather than misreads. Next the runner: `counted` takes the record path its callers hold, prices the top text with every record under `invoked_folder(record)` at any depth, the unlocked keeper-free walk of `taken_short` and `spent_by`, `DEC_SPEND_LIMIT_PER_RUN` making take-up the one place recorded calls are costed; an unreadable file there refuses the resume or answer naming it, before anything is sent; the top text still adding nothing unread. Every named model, record or kept failure alike, meets `roster.defines`, `Refusal::UnknownModel` raised before any charge, then the whole total charged once by `roster.spend`; its doc and marker updated. Counted once holds: a cut call leaves no exchange, `spent_by` sums activations not money, and a run-ending failure leaves no record after the failed activation, the re-performed step charged live once; `DEC_RUN_ENDING_FAILURE_UNRECORDED`'s ground rewritten to that. The first attempt's wrong turns are walled off by tests: nothing folds exchanges into the top record (it made `tokens_in` give `Err(MissingKey)`, resume refuse under both caps) and no run-level total is stored (it made `unknown_recorded_model_refused` fail, resume returning `Awaiting` not `Err(UnknownModel)`); refusal tests pin that error, nothing sent, records byte-identical. Tests: `recorded_spend_counted` and the cap tests extended to the invoked tree (cap 2 refused, cap 3 completing), a kept ceiling failure listed and priced; error paths: unreadable invoked record refused by name, unknown model refused in an invoked record or a kept failure; the failed-run and strata evidence re-taken first. Last, graph and docs: `CREQ_RUNNER_COUNTS_RECORDED_SPEND`'s "not counted here" clause corrected against `FEAT_PRICED_CALLS_BOUNDED`, `DEC_CEILING_REACHED_FAILS`'s clause as ruled, the crate's code doc updated.

     DECISIONS:
     DECISION:
     Which of the two is to hold, what the project's text says or what its code does, and what does this change do about it? DEC_SPEND_LIMIT_PER_RUN says a call answered from the record costs nothing again because what the record's calls cost is counted when the run is taken up, and CREQ_HOST_SPEND_LIMIT says each call made adds what it cost, its tokens at its model's price, to what the roster holds as spent, while take-up (runner.rs:577–578, 676–677) counts only the top record's calls, so the invoked records' calls are added neither by the runner nor by the host and enter the meter nowhere: the issue's reproduction, an invoked record holding the run's spent 2 while the top record's `tokens_in` gives `Ok([])`, is resumed without those 2 counted.

     DECIDED:
     Build the first: `counted` prices the top record together with every record under `<record>.invoked/` at any depth, each named model checked against the mapping and an undefined one refused with nothing sent and every record left as it was, and the kept `failed` event widened to carry a ceiling-cut call's charged model and tokens for `tokens_in` to list, under a version past 16. This is what the project's texts promise: FEAT_PRICED_CALLS_BOUNDED's budget covers the whole tree, DEC_SPEND_LIMIT_PER_RUN makes take-up the one place recorded calls are costed, CREQ_HOST_SPEND_LIMIT leaves the host to add nothing for a call answered from the record, and CREQ_RUNNER_REFUSES_UNKNOWN_RECORDED_MODEL then guards every summed record rather than the top one. It was measured: substituted at runner.rs:578 and 677, the interrupted-then-resumed shape ends `NodeFailed{SpendLimit}` with 0 requests under `spend = 2` and completes with 1 under `spend = 3`, exactly the live 2 — not today's 0 and not a doubled figure — with `unknown_recorded_model_refused`, `priced_run_not_counted`, `resumes_inside_invoked` and `invoked_record_beside` still passing. It builds nothing unasked: records stay scoped and untouched (the byte-identical resume in `command.rs` holds), the keeper stays spend-agnostic, no per-invocation budget appears, and the kept-failure widening is the clause the maintainer ruled on, not an addition. Cases nobody tried are handled by what it copies rather than invented: a run-ending failure leaves no record after the failed activation (DEC_RUN_ENDING_FAILURE_UNRECORDED), so the re-performed step is costed live once and the sum cannot double it; a cut call's charge cannot double either, since it leaves no exchange and `spent_by` sums activations, not money. Its one known residual is inherited and told, not new: an invoked record whose write failed holds older text, so its spend is missed and `CREQ_KEEPER_TELLS_WHICH_IS_KEPT`/`DEC_RECORD_NOT_KEPT_TOLD` name it. Against the other, the record carrying its run's spend: measured false — folding invoked exchange `model`/`tokens` into the top record text made its `tokens_in` return `Err(MissingKey{["event","3","exchange","window"]})` and `resume` refused under both `spend = 2` and `3`, so the run could not be taken up at all, worse than today's silent undercount; and it would leave wrong even if readable, by moving exchanges into a record that does not own them against FEAT_INVOKED_RECORD_SCOPED and CREQ_RUNNER_INVOKED_RECORD, by leaving an invoked record answered as its own run with its own spend still uncounted, and by making the keeper a reader of cost against CREQ_KEEPER_REPLACES_WHOLE's opaque whole text, while rewriting the top record on every handover that `command.rs` pins byte-identical.

     EVIDENCE:
     EVD_ISSUE_41_1, EVD_ISSUE_41_2

     DECISION:
     Which of the two is to hold, what the project's text says or what its code does, and what does this change do about it? CREQ_RUNNER_REFUSES_UNKNOWN_RECORDED_MODEL says a record naming a model the mapping does not define is refused, with the failure modes counted at nothing and a dearer model renamed between start and resume spending the limit again, while the refusal (runner.rs:926–928) runs only over the models the top record's `tokens_in` names, so an invoked record under `<record>.invoked/` naming a model the mapping does not define — e.g. `model = "dear"` with no such model in the mapping — is neither refused nor counted and `agconflo resume` goes on charging 0.0 for it.

     DECIDED:
     Take the first alternative: widen the refusal to the whole tree — `counted` reads the top record and every record under `<record>.invoked/` at any depth, and refuses with `Refusal::UnknownModel` naming any model there the mapping does not define, before charging anything, nothing sent and every record file byte for byte as it was. CREQ_RUNNER_REFUSES_UNKNOWN_RECORDED_MODEL says "a record naming a model the mapping does not define is refused" with no top-record scope, and names as its failure modes exactly what the second alternative does: "counted at nothing" and "a dearer model renamed between start and resume spending the limit again"; CREQ_RECORD_HOLDS_THE_MODEL repeats the mode ("counting a dearer model's calls at no price"), and FEAT_PRICED_CALLS_BOUNDED with DEC_ONE_BUDGET_OR_NONE_FOR_AN_INVOCATION puts one budget over the whole tree, so charging 0.0 for a model with no price is the issue's own undercount in new dress — the harm the change exists to close. EVD_ISSUE_41_3 measures the widened refusal giving `Err(UnknownModel { model: "dear" })` on both resume and answer, requests unchanged at 2, both record trees identical afterwards, and `recorded_spend_counted`, `unknown_recorded_model_refused`, `resumed_run_counts_its_spend` and `answered_run_counts_its_spend` still passing; it needs no correction to any text and builds nothing the plan does not ask (the maintainer's ruling widened what is counted, never narrowed what is refused). The second alternative would leave wrong the requirement's named failure mode — a dearer model renamed inside an invoked record, or named by a kept ceiling-cut failure, counted at nothing so the limit never sees it — and would build unasked a second, weaker scope of refusal beside the top one, plus an invented rule for an undefined model on a kept failure, and would oblige correcting CREQ_RUNNER_REFUSES_UNKNOWN_RECORDED_MODEL, a requirement nothing rules changes. Nor does the smaller size argue for it: EVD_ISSUE_41_4 shows the widening and the skipping differing in only one place, the refusal, and that skipping fails the control test the project already holds. What the widening does leave for later, honestly: a run that once resumed may now be refused where its mapping has since lost a model — which is the requirement's own promise ("a mapping defining it again lets the record go on") — and the unpriced mapping and priced end-to-end CLI fixtures still show nothing, so a priced resume over an invoked tree needs a cost table before it proves the count end to end.

     EVIDENCE:
     EVD_ISSUE_41_3, EVD_ISSUE_41_4

     DECISION:
     Which of the two is to hold, what the project's text says or what its code does, and what does this change do about it? DEC_RUN_ENDING_FAILURE_UNRECORDED says the ending holding where the run failed and what the whole tree spent was lost for now while nothing reads records for what runs cost, and that a reader of records for cost is what would reopen it, while `counted` (runner.rs:918–935) is exactly such a reader of records for cost, charging the roster's money meter from record text on every resume and answer, so the decision's stated ground no longer matches what the code does.

     DECIDED:
     Take the first: leave the code as it stands — a run ended by a failure hands its record over before the failed activation (runner.rs ~1780), a resume performs the step again and its cost is counted live once — and rewrite `DEC_RUN_ENDING_FAILURE_UNRECORDED`'s ground. Held to what the issue asks, this leaves nothing wrong: the money is not lost by the omission, because the re-performed step is priced live, and the issue's own gap is closed by `counted` summing every record under `<record>.invoked/` and the kept failure's model and tokens, which need no record after a failure. Held to the texts, the decision's promise — "a resume performs the failed step again, counting what the runner counts for a failed invocation" — stands, and only its stated reason goes: "nothing reads records for what a run cost" is false, since `counted` (918–935, from `resume_live_in` 578 and `answer_live_in` 677) is exactly such a reader, charging the roster from record text. One thing was measured against this alternative and must not be carried into the new text: EVD_ISSUE_41_5's claim was false — a record handed over after the failure read `spent_in` 2 where today 1, and the resume still completed under cap 2 with the request count 1→2, so "counted twice and refused at a cap the unrecorded run completes under" is not what happens; the ground has to be stated as what `CREQ_HOST_FAILS_ANSWERED_STEP`, `DEC_CHANGE_HOST_FAILS_ANSWERED_STEP` and `CREQ_HOST_ENDS_ANSWERED_OVER_BUDGET` already promise: no record after the failure, because the step is performed again and its live cost counted, so a record there would pay for the same call twice over. The second alternative also leaves nothing wrong — EVD_ISSUE_41_6 was true, the probe passed after its patch and the follow-ups were green — but it builds much that nothing asks for: it reopens the alternative this decision set aside, needs three accepted requirements about endings and records-after-failure corrected, which the maintainer's 2026-12-18 ruling did not cover, so it would have to stop and ask (RULE_ASK_WHAT_NOTHING_SETTLES, RULE_CHANGE_NAMED_IN_THE_PLAN), plus a new write path for endings, a record version past 16, `EVD_FAILED_RUN_RECORDS_REMEASURED` retaken, and the untried corners — an ending not taken as a failure, an unkept invoked record whose older text would be summed, the byte-identical resumes in `command.rs` 2521/2641. That it is measured to work, or comes close to the first, is no reason to take it. Left for later: the ground above is worth remeasuring once a priced run-ending failure exists, since EVD_ISSUE_41_5 showed the double count does not bite as feared.

     EVIDENCE:
     EVD_ISSUE_41_5, EVD_ISSUE_41_6

     DECISION:
     How does a resumed or answered run come to count what its invoked runs spent — does the runner's `counted` read and price every record under `<record>.invoked/` at any depth itself, or do the records themselves carry what their tree spent so that the top record's reading alone suffices, or is a run-level spend total kept somewhere for the resume to charge, given that opening invoked records inside record loading and a single shared spend file were weighed against the record-tree layout?

     DECIDED:
     Take the first: `counted` in `crates/agconflo-runner/src/runner.rs` reads and prices every record under `<record>.invoked/` at any depth besides the top one, taking `tokens_in` from each, refusing any model the mapping does not define before anything is sent, and charging the whole total to the roster's one meter — together with the kept failure of a ceiling-cut call carrying the model and the tokens it was charged, so `tokens_in` lists them. It is the only one measured true (EVD_ISSUE_41_7): with the 2 held only in the invoked record and the top naming `[]`, the run as it stands resumes, sends one request and completes, the altered one is refused `SpendLimit` with 0 requests, and `recorded_spend_counted`, `resumed_run_counts_its_spend`, `answered_run_counts_its_spend` each still pass. The second is measured false: `spent_elsewhere` writes an `elsewhere` event only when a step settles (run.rs:1917-1931), so a record stopped mid-invocation carries that spend however the event is widened — probe A's top record held `[]` before and after, charged 0, completed with the stub asked once, and only the settled control changed (EVD_ISSUE_41_8); beyond that it would rewrite every record's format, breaking the version discipline `DEC_RECORD_HOLDS_TOKENS`, `DEC_RECORD_HOLDS_THE_MODEL` and `DEC_PASS_FAILURE_RECORDED` set and the CLI fixtures' byte-identical resume, and it would carry money in the top record's `elsewhere`, which `CREQ_RECORD_HOLDS_ELSEWHERE` and `CREQ_RUN_COUNTS_ELSEWHERE` fix as activation counts for the budget. The third is measured false too: a stored total carries no model names, so the probe's control `unknown_recorded_model_refused` went from passing to failing and the resume returned `Awaiting` instead of `Err(UnknownModel{helping})` — exactly `CREQ_RUNNER_REFUSES_UNKNOWN_RECORDED_MODEL`'s failure mode "a dearer model renamed between start and resume spending the limit again" — and it would invent a run-level money figure and a second key no decision asks for, against `DEC_PRICES_PER_MODEL`'s per-model pricing and `DEC_RECORD_WRITTEN_WHOLE`. What the taken one leaves for later, not worked around: the second gap's recording (model and tokens on the kept failure, with the version bump that carries them), the corrected text of `CREQ_RUNNER_COUNTS_RECORDED_SPEND`'s "not counted here" clause, `counted`'s doc comment, the re-taken `EVD_FAILED_RUN_RECORDS_REMEASURED`/`EVD_STRATA_CUTS_AT_MAX_TOKENS`, and the widened tests. It builds nothing unasked: the walk is read-only and precedented by `spent_by` and `taken_short`, takes no lock, moves no exchange, adds no key or total, and keeps the cut call's charge counted once because such a call leaves no exchange.

     EVIDENCE:
     EVD_ISSUE_41_7, EVD_ISSUE_41_8, EVD_ISSUE_41_9

     DECISION:
     Where a call stopped at its model's ceiling reported no tokens, what does its kept failure record — the model alone, which `tokens_in` would list with no tokens and the unknown-model refusal would then cover, or nothing at all, leaving a resumed run to count nothing for that call?

     DECIDED:
     Build the model-alone alternative: on a ceiling-cut call that reported no tokens, write the model on the kept `failed` event and leave the tokens key out as not known. The money is not what decides this — EVD_ISSUE_41_11 measured `ModelFailure::Ceiling { model: "openai::m", tokens: None }` charging the roster 0 and sending one request, so a resumed run counting nothing for that call matches live under either choice. What decides it is what the record must hold and what the refusal must cover. DEC_CEILING_REACHED_FAILS as ruled says the kept failure carries the model and the tokens it was charged, and only the tokens are conditional on there being any; CREQ_RECORD_HOLDS_TOKENS already settles "either left out where it is not known", and `tokens_in` already lists a model with no tokens for outgrown refusals (CREQ_RECORD_HOLDS_THE_OUTGROWN), so the tokenless entry is the record's own existing shape, not a new one. EVD_ISSUE_41_10 measured that shape working end to end: with the key allowed, the record reads `Ok([("helping", None)])`, the failure still re-takes as plain text so `refailed` and the item/pass-failure tests stand, and writing it again leaves the model standing. Against: writing nothing at all leaves one concrete thing wrong — the model of that call is nowhere in the record, so a cut call naming a model the mapping does not define escapes `CREQ_RUNNER_REFUSES_UNKNOWN_RECORDED_MODEL` at exactly the point where the plan widens that refusal over every summed record under `<record>.invoked/` and the top one; a dearer model renamed between start and resume is counted at nothing, the need's own failure mode. It also makes kept failures heterogeneous, some naming their model and some not, which is what DEC_RECORD_HOLDS_THE_MODEL's "the model dropped on reading" guards against. What it builds that nobody asked for is nothing: it is today's four keys and no version change. What model-alone builds beyond the minimum is one key on the `failed` event, its place in the reader's `only` allow-list, a version bump past 16 on the DEC_PASS_FAILURE_RECORDED pattern so an older engine refuses rather than misreads (EVD_OLDER_ENGINE_ON_A_PASS_FAILURE), and the doc-comment/marker updates in `tokens_in`, `Happened::Failed` and docs/code/agconflo-core.rst. Left for later, named: nothing here starts costing a free or unpriced call (FEAT_FREE_CALLS_UNBOUNDED, CREQ_HOST_UNPRICEABLE_CALL) and nothing here reads the missing count as zero — it stays unknown, never guessed, per CREQ_ROSTER_REPORTS_TOKENS.

     EVIDENCE:
     EVD_ISSUE_41_10, EVD_ISSUE_41_11

     DECISION:
     When `counted` walks the invoked tree, what does a record under `<record>.invoked/` that cannot be read do — add nothing to the counted spend, as an unreadable top record does today, or refuse the resume or answer, naming the record?

     DECIDED:
     Take the refusal: a record under `<record>.invoked/` that cannot be read refuses the resume or answer, naming that file, before anything is sent and with every record byte for byte as it was — the shape `counted` already gives `Refusal::UnknownModel` and the keeper gives an unreadable top record (`Refusal::Record`), and it is the only alternative that leaves nothing wrong. EVD_ISSUE_41_13 measured exactly that outcome: the resume came out refused naming `.../run.toml.invoked/3-beside.toml`, "the resume sent: 0", every record file unchanged, the readable record under the folder shown to hold its priced tokens, and `recorded_spend_counted`, `resumed_run_counts_its_spend`, `answered_run_counts_its_spend` and `unknown_recorded_model_refused` all still passing — so the top record's own text still adds nothing as today and nothing already promised is disturbed. Skipping (EVD_ISSUE_41_12) leaves the issue's defect in place under a new name: a torn, truncated or older-version invoked record is read as holding no spend, which is precisely the failure mode DEC_RECORD_HOLDS_TOKENS and CREQ_RECORD_HOLDS_THE_MODEL forbid ("tokens dropped on reading, a resumed run counting nothing spent"), so the run again overshoots its limit unseen and nobody is told; it also works around, rather than follows, `spent_by` and `taken_short`, where a missing record costs one activation count, not money, and where DEC_RECORD_WRITTEN_WHOLE, CREQ_KEEPER_REPLACES_WHOLE and DEC_RECORD_REPLACED_BY_RENAME mean an unreadable record is a fault, not an ordinary state. Warning (EVD_ISSUE_41_14) leaves the same overshoot — measured: exit 0, the run completing — and builds what nobody asks for: it speaks through the unkept-record channel ("agconflo: the record was not kept: …"), which DEC_RECORD_NOT_KEPT_TOLD, CREQ_COMMAND_UNKEPT_RECORD_TOLD and the NOT_KEPT status tie to a failed write, so it tells the person a keeper failed when none was ever involved. Untried cases the refusal covers and must be stated in the plan: only `.toml` entries are read, never a stray `.new`; a refusal names one file and changes no record; and the top record's behaviour is untouched.

     EVIDENCE:
     EVD_ISSUE_41_12, EVD_ISSUE_41_13, EVD_ISSUE_41_14

     CHANGES:
     crates/agconflo-core/src/run.rs: Widen the failure event: `Event::Failed` gains optional `model` and `tokens`; `fail_item` takes the pair, still keeping plain text of the declared fail type from `source`; `take_failure` carries the pair into the event it pushes; `refailed` still takes only a text of the declared type with no separator under an id the run does not hold, but now carries the recorded `model` and `tokens` into the re-taken event, so a record written again after the resume keeps the charge.
     crates/agconflo-core/src/record.rs: Widen the record side: `Happened::Failed` gains optional `model` and `tokens`; the `failed` writer puts `model` and `tokens` beside `instance`, `performing`, `failed` and `inputs`, each left out where not known, tokens as two numbers as text exactly as an exchange's `tokens` are, a token-less cut writing the model alone, never a guessed count; the reader's `only` allow-list admits both keys, read through the same `tokens` helper the exchange reading uses; resume replay passes the pair to `Run::refailed`; `tokens_in` lists a `Failed` event's model and tokens beside its exchanges in the events' order, doc comment updated; `VERSION` moves `"16"` to `"17"`, the version marker gaining the decision that moves it, older engines refusing rather than misreading, and a record written before the move, lying on disk at version 16, refused by this engine's resume and answer alike, so nothing runs and the record stays unreadable until the run is performed again.
     crates/agconflo-lua/src/scripted.rs: Hand the charge to the widened failure: `taken_as_declared`, where the failure is a `ModelFailure::Ceiling`, passes its `model` and the tokens the call was charged into `fail_item` — the model alone where the cut reported no tokens — and none for every other failure; `ModelFailure::Ceiling` already carries the mapping's model name and the provider's tokens, and the host keeps charging before failing, so nothing else in the crate changes.
     crates/agconflo-runner/src/runner.rs: Make take-up count the whole tree: `counted` takes the record's path beside its text, as `resume_live_in` and `answer_live_in` already hold it, pricing the top text with every `.toml` record under `invoked_folder(record)` at any depth in the unlocked, keeper-free walk `spent_by` and `taken_short` make, never a stray `.new`; an unreadable record under the folder refuses the resume or answer naming that file — a new `Refusal` variant with its `Display` — before anything is sent and with every record as it was, the top text still adding nothing unread as today; every named model, from any summed record or kept failure, meets `roster.defines`, `Refusal::UnknownModel` raised before any charge, then the whole total charged once by `roster.spend`, a cut call counted from its kept failure once, a record-answered call not counted again at the host; doc comment and `IMPL_RUNNER_COUNTED` marker updated to say what `counted` counts.

     REQUIREMENTS:
     CREQ_RUNNER_COUNTS_RECORDED_SPEND: The clause "an invoked run keeps its exchanges in its own record, and those are not counted here" must go, its wording to read: a resumed or answered run counts as spent what its record says it spent — its own exchanges together with those of every record under `<record>.invoked/` at any depth, and a ceiling-cut call's kept failure carrying its model and charged tokens among them; calls of earlier starts, resumes and answers of the same run are its own; each counts at the price the mapping given gives the model it names, and a model the mapping does not define is refused before anything is sent. Its failure modes stand, the spending of the invoked tree now covered as well as the top record's.
     DEC_CEILING_REACHED_FAILS: The clause "the call leaves no exchange, so a resumed run does not count it again where an item's failure was kept (Felix-Ruh/agconflo-issues#41)" must go, as the maintainer ruled on 2026-12-18, its wording to read: the call leaves no exchange, but where its item's failure is kept, that kept failure carries the model and the tokens it was charged — the model alone where no tokens were reported, never a guessed count — and a resumed run counts them from the kept failure, `tokens_in` listing them beside the record's exchanges at the mapping's price of the model named, an undefined model there refused like any other. The rest stands: the cut is read from the stop reason, a stop under the ceiling by another limit fails the same saying it stopped under the ceiling, an unceilinged model's answer is handed on.
     DEC_RUN_ENDING_FAILURE_UNRECORDED: The stated ground "nothing reads records for what runs cost" is no longer true — `counted` is such a reader, charging the roster from record text on every resume and answer — so the wording must change to the ground `CREQ_HOST_FAILS_ANSWERED_STEP`, `DEC_CHANGE_HOST_FAILS_ANSWERED_STEP` and `CREQ_HOST_ENDS_ANSWERED_OVER_BUDGET` already promise: no record is written after a failure that ends the run, because a resume performs the failed step again and its cost is counted live once, so a record holding that spending there would pay for the same call twice over. The decision itself stands unchanged: a resume performs the failed step again; a failure a list keeps, and a step's declared failure, are recorded with what they spent, since the item or pass is never performed again.

     TESTS:
     A run stopped mid-invocation, its top record's `tokens_in` giving `Ok([])` while an invoked record under `<record>.invoked/` holds priced tokens, resumed under a spending cap that covers the top record's own spend but not the invoked spend, is refused at the spending limit with no request sent — shown by the issue's reproduction shape, which today completes (cap 2, `spent_in Ok(2)` in the invoked record, top `Ok([])`, run completed) and must now end `SpendLimit` with 0 requests, as measured for the intended change.
     The same tree resumed under a cap covering the whole tree completes, sending the remaining call, with the counted figure exactly the tree's spend — neither today's 0 nor a doubled amount — shown by the interrupted-then-resumed measurement ending `NodeFailed{SpendLimit}` with 0 requests under `spend = 2` and completing with 1 under `spend = 3`.
     The answer path holds the same bound: an answered run whose record sits beside invoked records is refused under a cap the tree's spend exceeds with no request sent, and completes under one that covers it — shown by the answered-run cap shape extended over an invoked tree, since `answer_live_in` calls `counted` beside `resume_live_in`.
     Records at any depth are summed, not only the first level: a nested tree (`<record>.invoked/<n>.toml.invoked/<m>.toml`) whose priced tokens sit below the first folder counts into the total — shown by a nested invoked tree under a cap the deeper spend breaches, refused, and under a cap covering it, completing.
     Every call is counted exactly once: a call answered from the record adds nothing at the host because the runner counted it, and a priced call before and after a person's step answered in place is charged once — shown by the in-place answer completing under cap 3 and the second call being refused under cap 2, the shape `answered_in_place_counts_its_spend_once` pins.
     A ceiling-cut call's charge is counted once and not missed: it leaves no exchange and rides only on its kept failure, so a resume after the kept failure counts it from the failure and not again from any record, and the failed item is never performed or spent a second time — shown by a kept ceiling failure priced on resume and the item not re-offered.
     A kept failure of a ceiling-cut call carries the model and the tokens the call was charged, written beside `instance`, `performing`, `failed` and `inputs`, tokens as two numbers as text exactly as an exchange's are — shown by a record of a cut call reading back those keys, and by the record written again after a resume keeping the charge standing.
     `tokens_in` lists a kept failure's model and tokens beside the record's exchanges in the events' order — shown by a record with no exchanges but a kept ceiling failure listing that pair, where today's top record of the reproduction gave `Ok([])`, and by the exchange-only tests (`tokens_kept`, `model_kept`) still passing unchanged.
     A ceiling cut that reported no tokens records the model alone, the tokens key left out as not known — shown by such a record reading back the model with no tokens (`Ok([("helping", None)])`), the shape the record already gives an outgrown refusal, with nothing read as zero or guessed.
     The version gate holds: a record at version 16 is refused rather than read as holding no charge on its failures, the module writes 17, and an older engine meeting a failure event carrying model and tokens fails closed instead of misreading it — shown by the version-refusal test in the pattern `EVD_OLDER_ENGINE_ON_A_PASS_FAILURE` settled.
     A record under `<record>.invoked/` that cannot be read — torn, truncated or another version — refuses the resume or answer naming that one file, before anything is sent and with every record byte for byte as it was; the top record's own unreadable text still adds nothing — shown by a planted unreadable invoked record under a folder holding priced tokens, the resume refused by name with 0 requests sent and both record trees unchanged.
     An unreadable invoked record is not skipped as holding no spend, which would leave the issue's defect under a new name (tokens dropped on reading, a resumed run counting nothing spent), and not warned through the unkept-record channel, which speaks only of a failed write — both alternatives are measured to let the run complete (exit 0), so the refusal is what a test must pin.
     The unknown-model refusal covers the whole tree: a model named only in an invoked record, or by a kept ceiling-cut failure, that the mapping does not define refuses with `Refusal::UnknownModel` naming the model before any charge, nothing sent and every record unchanged; a mapping defining it again lets the record go on — shown by the widened `unknown_recorded_model_refused` shape over an invoked record and a kept failure.
     The refusal precedes charging: where any summed record names an undefined model, nothing is charged and no request is sent — shown by the roster's spent figure standing at 0 and the request count unchanged after a refused resume.
     The existing controls stay green: `recorded_spend_counted`, `resumed_run_counts_its_spend`, `answered_run_counts_its_spend`, `unknown_recorded_model_refused`, `priced_run_not_counted` and `answered_in_place_counts_its_spend_once` pass as they stand, extended only where they name the tree.
     Free models stay free across the tree: summing invoked records and kept failures adds nothing for a model priced at nothing, and a model priced at nothing stays apart from a model with no price — shown by the free case of `recorded_spend_counted` passing over deeper records too, and an unpriced run proceeding under its manifest's budget with `--models` still optional.
     A refused invocation is charged nothing: an exchange naming a model that refused a request is listed with no tokens and costs nothing, and the budget handdown stays on activations, not money — shown by the budget tests (`budget_handed_on`, `recursion_stops_at_budget`) passing unchanged.
     The record-keeping is read-only: the count reads only `.toml` files under the invoked folder, never a stray `.new`, takes no lock and touches no keeper — shown by the CLI's kept-failure end-to-end fixtures (`failed_items_run_end_to_end`, `failed_pass_run_end_to_end`) still resuming byte-identically, with one `failed = ` line, the `spent` activation counts (8, 17) unchanged and the invoked record where the fixtures pin it.
     A failure not from a ceiling carries no model or tokens: a kept script or person failure's record gains no false charge keys — shown by the item- and pass-failure fixtures and tests still holding exactly their four keys and no tokens.
     The kept-failure discipline is unchanged: a failure that is not plain text of the declared type, carries a separator, or names an id the run holds is still refused as diverged, and the failed item is never offered again — shown by `item_failure_otherwise_refused`, `pass_failure_otherwise_refused` and the recorded-and-resumed failures passing.
     The host's live behaviour is unchanged: a cut call is charged to the roster before its activation fails, the failure names the model and the ceiling and still tells a reached ceiling from a stop under it, and no second request is sent — shown by `cut_call_counted_then_failed` and `answer_at_its_ceiling_fails` passing.
     A run-ending failure is not double-counted: no record is handed over after the failed activation, the resumed run performs the step again and its cost is charged live exactly once, and the resume completes under the cap the unrecorded run completed under — shown by that shape measured after the change (the feared double count of `EVD_ISSUE_41_5` was measured false: request count 1→2, completion under cap 2), with `DEC_RUN_ENDING_FAILURE_UNRECORDED`'s ground rewritten to it.
     An unkept invoked record is told and its older text is what the count sums: `CREQ_KEEPER_TELLS_WHICH_IS_KEPT` still names the file the record holds, and the summed figure is of what the files hold — shown by the unkept tests still passing with a priced invoked tree, the residual reported, not silently missed.
     The first wrong turn is walled off: nothing folds an invoked run's exchanges into the top record — the first attempt's probe made `tokens_in` return `Err(MissingKey)` and the resume refused under both caps, so the run could not be taken up at all; a test must show the mid-invocation record resuming and completing under a cap that covers the tree, and the top record unchanged.
     The second wrong turn is walled off: no run-level spend total is stored — the first attempt's probe made `unknown_recorded_model_refused` fail with the resume returning `Awaiting` instead of `Err(UnknownModel)`; a test must show the refusal firing with the model named on any summed record.
     The ceiling evidence is re-taken over the recording path with a positive control that the cut fired: a call cut at its ceiling with reported tokens (reasoning counted in) is charged live, those tokens reach the kept failure and the record, and a resume counts them once — the re-taking of `EVD_STRATA_CUTS_AT_MAX_TOKENS` and `EVD_FAILED_RUN_RECORDS_REMEASURED` that the change builds on.
     The count is proven end to end through the CLI, which today shows nothing because its fixtures price no model: a priced end-to-end run invoking another priced model, resumed under a cap the tree's spend breaches, stops at the limit — shown by a fixture given a cost table (`spend` being a mapping key, the run and its resume both given it with `--models`, a run calling a model with `--models` left out stopping at the role mapped to no model), since the unpriced fixtures cannot see the count either way.

     PITFALLS:
     A resumed run's walk over `<record>.invoked/` reads a record twice — once at its own depth and again through a nested folder, or a stray `.new` left by the keeper's write-then-rename (keeper.rs:136–152) — charging the same spend twice so a run is refused at a cap the live run completed under. Prevent: the walk reads only regular `*.toml` files, each exactly once at its own depth, as the `records_of` helper (runner.rs:7776) does; pin with a nested-invocation cap test (spend 2 refused, spend 3 completing, at depth two) and one with a stray `.new` present that the total is unchanged.
     `counted` charges the roster as it iterates and only later meets an unknown model or an unreadable record, leaving a partial charge behind against "refused before anything is sent". Prevent: collect every `(model, tokens)` pair from the top text and every summed record first, check every named model against `roster.defines`, and only then call `roster.spend` once with the whole total; an error-path test asserts after refusal that nothing was sent and the roster and every record are as they were.
     An unreadable record under `<record>.invoked/` is skipped (`unwrap_or_default()`, as today's top text gets) or merely warned about, so a torn, truncated or older-version invoked record reads as holding no spend and the run again overshoots its limit unseen — the issue's defect under a new name. Prevent: the decided refusal — a new `Refusal` variant naming that one file, raised before anything is sent, every record byte for byte as it was, mapped to a CLI exit status; error-path test with a corrupted invoked record asserting the refusal names the file, 0 requests sent, and the readable sibling's priced tokens shown to be the sum that would have been missed.
     The unknown-model refusal stays scoped to the top record, so a model named only in an invoked record or only on a kept ceiling failure — e.g. a dearer model renamed between start and resume — is charged 0.0 and the limit never sees it, exactly CREQ_RUNNER_REFUSES_UNKNOWN_RECORDED_MODEL's failure mode. Prevent: `roster.defines` is met by every named model of every summed record and kept failure, `Refusal::UnknownModel` raised before any charge; widen `unknown_recorded_model_refused` to cover an undefined model inside an invoked record and on a kept failure, per EVD_ISSUE_41_3.
     `VERSION` moving 16→17 makes every record written at 16 unreadable, so runs stopped before the change can no longer be resumed, and a version marker that does not gain the decision moving it fails the marker gate. Prevent: follow the DEC_PASS_FAILURE_RECORDED pattern — the version marker names the decision that moves it — pin a test that a version-16 record is refused rather than read as holding no charge, and state in the plan that records written before the bump are refused until re-run, as every version change before it was.
     Widening `Event::Failed`/`Happened::Failed` breaks `refailed` (run.rs:1797–1811), which takes only a plain text of the declared fail type with no separator under an unheld id: if the model and tokens ride inside the failure's text or change its shape, resume refuses `FailedOtherwise`, the failed item is offered again and spent a second time. Prevent: the new keys sit beside `instance`/`performing`/`failed`/`inputs` on the event and the `failed` value stays `id(failure)`; the reader's `only` allow-list admits them; keep the item_failure_/pass_failure_ record-and-resume tests green and add one where a resumed run hands its record over again with the charge standing.
     `taken_as_declared` (scripted.rs:981–990) hands the pair for failures that never incurred one — script errors, person failures, run-ending failures — so a kept failure records a charge nobody spent and `tokens_in` lists a model the call never named. Prevent: only a `ModelFailure::Ceiling` failure passes its `model` and charged tokens, and only where tokens were reported; a test that a kept script failure (`failed = "unchecked"`, command.rs:2469) lists nothing in `tokens_in`, spends nothing on resume, and the CLI fixtures' byte-identical resumes hold.
     A ceiling-cut call that reported no tokens is written with a guessed zero count, or its missing count is priced as free, so the record lies about what was spent or a free call starts being costed against FEAT_FREE_CALLS_UNBOUNDED. Prevent: the token-less cut writes the model alone with the `tokens` key left out as not known (CREQ_RECORD_HOLDS_TOKENS's "left out where it is not known"), `tokens_in` lists `(model, None)`, `counted` checks the model against the roster but charges nothing for `None`; a test matching EVD_ISSUE_41_11's measured shape.
     The kept failure carries the provider's model name rather than the mapping's own (DEC_RECORD_HOLDS_THE_MODEL), so `counted` refuses a model the mapping does define or prices a recorded call at nothing. Prevent: take the pair from `ModelFailure::Ceiling`, which holds the mapping's name as admitted at host.rs:1140–1141 and built at models.rs:1230–1239; a test that a cut call's kept failure is priced at the mapping's price for that name and refused when the mapping loses it.
     A record is handed over after a run-ending failure, so the resume both sums that record and re-performs the failed step, charging the same call twice — CREQ_HOST_FAILS_ANSWERED_STEP's named failure mode, and EVD_ISSUE_41_5's false claim shows the fear is real in shape even where the measurement differed. Prevent: a run ended by a failure keeps leaving no record after the failed activation (DEC_RUN_ENDING_FAILURE_UNRECORDED), the re-performed step is charged live exactly once; a test pins that the sum after such a resume equals the live figure, and the decision's ground is rewritten to the once-not-twice wording the decided plan chose.
     The widened `counted` or the widened failure write rewrites a record that must stay byte-identical — the CLI fixtures pin `resume` output and record unchanged (command.rs:2520–2521, 2640–2641) — breaking those tests or, worse, silently changing what a resume reads. Prevent: `counted` is strictly read-only — no keeper, no lock, no write — the walk uses plain `fs::read_to_string` as `spent_by` (runner.rs:1813) and `taken_short` do, and the new keys are written only where a ceiling cut was charged; keep those fixtures green.
     The walk opens invoked records the way a run does — `RecordKeeper::resume`, taking their locks — so a resume refuses a run legitimately answering an invoked step as its own run (USE_COMMAND_ANSWER, TEST_KEEPER_HELD_FILE_REFUSED), against CREQ_KEEPER_ONE_HOLDER and the rejected "records in record loading" alternative. Prevent: the walk never touches the keeper or any lock, staying read-only; a test that an invoked record held by another process still refuses under its own keeper unchanged while the walk reads the last kept text.
     The build rests on stale evidence: EVD_FAILED_RUN_RECORDS_REMEASURED and EVD_STRATA_CUTS_AT_MAX_TOKENS predate the widening, and no measurement yet shows a cut call's tokens reaching the failure and then the record. Prevent: re-take both over the wider shape before the build commits, with a positive control that the cut fired (RULE_MEASURE_AGAIN_BEFORE_BUILDING), and record the results as the evidence the widened tests cite.
     `counted`'s call sites drift after the first request is sent, so the widened total no longer binds first and a resumed run sends a call before the cap sees the tree's spend. Prevent: `counted` stays called from `resume_live_in` (runner.rs:578) and `answer_live_in` (runner.rs:677) before any request; the cap test asserts 0 requests sent under the binding cap, and `answered_in_place_counts_its_spend_once` stays green so record-answered calls are not charged twice.
     The graph and docs drift from the code: CREQ_RUNNER_COUNTS_RECORDED_SPEND still says invoked exchanges "are not counted here", DEC_CEILING_REACHED_FAILS still says a resumed run does not count a kept cut call, `counted`'s doc comment and IMPL_RUNNER_COUNTED marker still say top record alone, and docs/code/agconflo-core.rst still documents the narrow shapes — the marker gate refusing stale or dead ids. Prevent: correct the need's clause against FEAT_PRICED_CALLS_BOUNDED, the decision's clause as ruled, both doc comments and the crate's code doc in the same change, and run the marker gate over the touched files.
     The build runs before the precondition the maintainer set: draft PR #145 is still open and branch `workflow/issue-41` still exists, so a new run of the issue workflow collides with the parked one. Prevent: close #145 and delete `workflow/issue-41` first, then build by re-running the issue workflow (ruling A), not by hand.

     MEASURED:
     true: A run whose middle step invokes a workflow that in turn invokes a third, walked today by the activation-counting walk the plan copies (`spent_by`/`taken_short`), reaches and counts the record two folders deep, so a walk that descends at any depth is already precedented. Seen: The probe passed (`1 passed; 0 failed`), printing a record short list of `[ShortList { instance: "work", taken: 2, of: 3 }]`, which `taken_short` over top→mid→low also returned as `[ShortList { instance: "mid/low/work", taken: 2, of: 3 }]`, and which the low record alone returned as `[ShortList { instance: "work", taken: 2, of: 3 }]`. EVD_ISSUE_41_15
     true: A stopped run resumed today beside an invoked record naming a model the mapping does not define raises no refusal, sends its remaining request and charges nothing for that record's calls. Seen: The probe test passed ("test result: ok. 1 passed; ... cargo exit status: 0") printing that the interrupted top record named "[]" while the invoked record beside it named [("helping", Some(Tokens { input: 1, output: 1 }))], that counting against the top record under the mapping lacking that model gave "no refusal, the roster spent 0", that the resume "sent 1 request(s) to the stub" and "completed with M+b, its limit of 2 untouched by the invoked record's calls costing 2", whereas the uninterrupted whole run "completed with M+b" and resuming that record under the same lacking mapping was "refused: the record names the model helping, which the model mapping does not define; define it to go on with the run" after "sent 0 request(s) to the stub". EVD_ISSUE_41_16
     true: A keeper write to an invoked record that fails leaves that record still holding its older text, so a later count of the tree would sum that older text and the command names the file as not kept. Seen: With the invoked record named not kept ("holds none of the 1 records this run handed over: Is a directory (os error 21)"), left "byte-identical after the failed writes: true" still holding [("helping", Some(Tokens { input: 1, output: 1 }))], the later answer under cap 2 came out "Completed" with "requests during the later answer: 1" on the project as it stands, and "NodeFailed fourth SpendLimit" with "requests during the later answer: 0" after counted was changed to walk the texts under <record>.invoked/. EVD_ISSUE_41_17
     true: An invoked record can be read with an ordinary file read while another process holds that record's keeper lock, so a read-only walk over the invoked folder is not blocked by a held invoked record. Seen: The run printed "PROBE: holder signalled it holds the lock = true", then the control "PROBE: positive control, a new keeper for the held record = Err(Held { lock: \"/tmp/agconflo-probe-lock-read-37/run.toml.invoked/1-invoked.toml.lock\" })" with "positive control fired (lock held by another process) = true", then "PROBE: ordinary read of 1-invoked.toml gave \"invoked record text\"" and "PROBE: ordinary reads over the invoked folder: 1 read, 0 failed", ending with "PROBE RESULT: TRUE - an ordinary file read of an invoked record is not blocked while its keeper lock is held" and "=== cargo exit: 0 ===". EVD_ISSUE_41_18
     false: The CLI can be driven end to end with a mapping that prices a model and sets a spending limit and with `--models` left out, and such a run proceeds with its calls charged at that model's price. Seen: The build finished and the control with `--models priced.toml` ran clean — "run exit: 0", 2 record exchanges naming the model, 2 requests served — while `tight.toml` stopped at "exit: 5" with "the run has spent its spending limit" after 1 exchange and 3 total served requests, the run with `--models` left out stopped at "run exit: 5" with "the role helping is mapped to no model", serving "0 more than before" and leaving "exchanges the record holds naming the model: 0", and the resume of the priced record stopped at "resume exit: 4" with "refused: the record names the model helping, which the model mapping does not define". EVD_ISSUE_41_19
     true: Neither the issue nor a decision asks for this change of outcome: A run record written before the change, lying on disk at version 16 — a stopped run's `spent.toml`, say — taken up by `resume` or `answer`: today the engine reads it and the run goes on; after the change the version gate refuses it, "version '16', where this reads version 17", so nothing runs and the record stays unreadable until the run is performed again. Seen: The probe showed that a run record this engine wrote and stopped with, saying `version = "16"`, was taken up before the change by `resume` (`Ok, the run goes on: Awaiting(...)`) and by `answer` (`Ended(Completed(Context { ... text: "fine+c" }))`), and that after `const VERSION` in `crates/agconflo-core/src/record.rs` was changed from `"16"` to `"17"`, the same saved record, still reading `version = "16"`, was refused by both calls with `not a run record: 1:11: version '16', where this reads version 17`, leaving the file afterwards still saying `version = "16"`. EVD_ISSUE_41_20

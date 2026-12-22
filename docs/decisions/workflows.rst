=====================================
Decisions about development workflows
=====================================

How the development workflows Agconflo runs on itself are built
(``STKH_SELF_HOSTING``). The first records stakeholder goals the maintainer
has approved, in ``workflows/record-goals``. These decisions were measured on
it (``evidence/workflows``); the ones not bound to that task are meant for the
workflows that follow.

A workflow here is the structure a weak model works inside: which question
each step asks, what a script checks, where a step is sent back to. The
decisions below are about that structure. The engine's own decisions are
elsewhere, and none of these changes them.

.. dec:: Development workflows are measured on a weak model
   :id: DEC_WORKFLOWS_ON_A_WEAK_MODEL
   :dec_status: superseded
   :decided_on: 2026-09-27
   :decided_in: PR_71
   :supported_by: EVD_JUDGE_WEIGHS_WHAT_WAS_RAISED
   :statement: Agconflo's development workflows shall be built and measured with deepseek-v4.1-flash for every model step, the judge's included.

   The maintainer's decision: a workflow is there to make a weak model do
   what it could not do in one call, so its worth is measured with one. A
   stronger model in any step hides whether the structure did the work.
   Versions 5 to 7 judged with ``deepseek/deepseek-v4-pro-0813``, and version
   7 was then accepted on its first pass with defects no step had raised
   (``EVD_JUDGE_WEIGHS_WHAT_WAS_RAISED``): the stronger judge gained nothing
   the review had not given it. A stronger model is for when a workflow is
   used for real work, not while it is being built.

.. dec:: A development workflow serves one kind of pull request, any of that kind
   :id: DEC_WORKFLOW_PER_KIND_OF_CHANGE
   :dec_status: accepted
   :decided_on: 2026-09-27
   :decided_in: PR_71
   :supported_by: EVD_RECORD_GOALS_ON_TWO_PULL_REQUESTS
   :statement: Each development workflow shall serve one kind of pull request and be run unchanged on at least two past pull requests of that kind before it is relied on.

   A workflow fitted to one pull request learns its answer: versions 3 to 7
   had its two goals, its file and its topics written into them. The
   record-goals workflow takes any number of goals from its brief and
   chooses a file for each, and it was checked on #55 and #29, which differ
   in both (``EVD_RECORD_GOALS_ON_TWO_PULL_REQUESTS``). Each past pull
   request is run from its parent commit, and what it merged is the answer
   the run is compared with. Other kinds of change, such as code or a
   decision with its evidence, get workflows of their own.

.. dec:: Each model step asks one question, in a form a script checks
   :id: DEC_ONE_QUESTION_PER_MODEL_STEP
   :dec_status: accepted
   :decided_on: 2026-09-27
   :decided_in: PR_71
   :statement: Each model step of a development workflow shall ask one question and take its answer in a fixed form that a script checks before the answer is used.

   A weak model given several things to decide at once answered some of
   them: version 4's step deciding seven questions first answered three. One
   question per step makes the form small enough to check - one line naming
   a file, one naming an id, four lines naming a goal - and a check that
   fails says exactly what to correct. Where the answer must come from what
   the step was shown, the check holds it to that: an id must be one the
   graph returned, and a sentence said to be quoted must be found where it
   was quoted from.

.. dec:: File and command work is done by scripts and wired tool steps
   :id: DEC_NO_TOOLS_FOR_MODEL_STEPS
   :dec_status: accepted
   :decided_on: 2026-09-27
   :decided_in: PR_71
   :supported_by: EVD_WEAK_MODEL_WRITES_CALL_MARKUP, EVD_NO_TOOLS_NO_MARKUP
   :statement: A development workflow shall read, write and run through scripts and wired tool steps rather than through tools offered to a model.

   Offered tools, the weak model called one that was not offered, and the
   run failed; offered none, it wrote its calls out as its answer
   (``EVD_WEAK_MODEL_WRITES_CALL_MARKUP``). With the work moved into command
   steps whose command a script writes, and a script splicing a model's
   answer into the file, neither happened again in 406 answers
   (``EVD_NO_TOOLS_NO_MARKUP``). A model then answers questions and never
   acts; what it may change is what a script lets its answer change.

.. dec:: Every prompt names its tools or says it has none
   :id: DEC_PROMPT_NAMES_ITS_TOOLS
   :dec_status: accepted
   :decided_on: 2026-09-27
   :decided_in: PR_71
   :supported_by: EVD_WEAK_MODEL_WRITES_CALL_MARKUP, EVD_NO_TOOLS_NO_MARKUP
   :statement: Every prompt of a development workflow shall name each tool its step offers and say that no other exists, or say that the step offers none.

   The tools a step offers already reach the model as function definitions,
   well formed (``EVD_NO_TOOLS_NO_MARKUP``), and the weak model still reached
   for a shell it was not offered. The prompt says it again in words, with
   each parameter, because the definitions alone did not stop it.

.. dec:: A model looks at the work only through nodes of one kind each
   :id: DEC_MODEL_LOOKS_THROUGH_NARROW_NODES
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_131
   :supported_by: EVD_SHELL_CALLS_COUNTED
   :statement: A development workflow shall let a model look at the work only through nodes its step declares that each give one kind of context.

   The maintainer's rulings of 2026-12-17 on Felix-Ruh/agconflo-issues#42,
   whose words ``STKH_TOOL_COMMAND_FIXED`` holds: no pure shell, more
   context asked for while a step runs only from another node, and narrower
   nodes, such as one that takes a Cypher query and returns the rows. On
   the plan, the same day: "in some nodes it might keep the full abilities,
   but each node should specify which tools are allowed in it and the shell
   one should be denied in most (if not practically all)".

   It narrows ``DEC_NO_TOOLS_FOR_MODEL_STEPS`` for looking. A model may
   still ask for context while its step runs (``STKH_MODEL_YIELDS``),
   through a node its step declares and the run records
   (``STKH_TOOLS_AS_NODES``): a file read, a search, a list of files, a
   query, each a command the workflow fixes (``STKH_TOOL_COMMAND_FIXED``),
   and never a command the model writes. Writing and running stay as that
   decision has them. Offered a shell, the issue workflow's model used it
   mostly to read, list and search, and to try things out in its edits and
   experiments (``EVD_SHELL_CALLS_COUNTED``).

   A step that keeps the full abilities does so on a copy thrown away with
   its run: as a wired step running a command a model answered with, as the
   issue workflow's experiments are, and for the experiment also as a node
   it may call to try that command first
   (``DEC_ISSUE_WORKFLOW_EXPERIMENT_TRIES``).

   Lost: keeping the shell under a decision of its own, which was
   recommended while 2 of 110 requests went wrong with it
   (Felix-Ruh/agconflo-issues#40), and which the maintainer ruled out; and
   superseding ``DEC_NO_TOOLS_FOR_MODEL_STEPS``, whose evidence and whose
   writing and running still hold.

.. dec:: The issue workflow's looking steps read, search and list through commands its manifests fix
   :id: DEC_ISSUE_WORKFLOW_LOOKING_NODES
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_131
   :supported_by: EVD_SHELL_CALLS_COUNTED, EVD_NARROW_NODES_ON_A_FIXTURE
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall offer each step that looks at the project read, search and list, each a command its stage's manifest fixes, name them in the step's first asking, and offer a shell to none of them but the experiment.

   The nine steps that were offered a shell look at the project: understand's
   ``files``, ``how``, ``users``, ``tests`` and ``docs``, plan's
   ``approach`` and ``changes``, check's ``experiment`` and edit's ``edit``.
   Each of them offers three nodes (``lib/look.toml``):

   - ``read`` takes a path and a range: the file's lines numbered by
     ``nl -ba``, all of them or ``FIRST-LAST``, and a missing file said so.
   - ``search`` takes a pattern and a folder: ripgrep's matching lines as
     ``path:line:text``, a line longer than 300 characters shown only as
     a note that it was left out, and "no line matches" where none does.
   - ``list`` takes a folder: the files git tracks there and those it would
     track, one path a line.

   A node sees the project as its stage's other tools do: read-only in
   understand and plan, the check's copy, the edit's clone. Its answer is
   cut past the grants' 12,000 bytes, so ``list`` of the whole project, at
   14,786 bytes for Agconflo, asks for a folder. The first asking names
   the step's tools with their parameters and says no other exists
   (``DEC_PROMPT_NAMES_ITS_TOOLS``); a retry names none
   (``DEC_RETRY_RESTATES_THE_ANSWER``); every other step says it offers
   none. A step's prompt names the nodes its step offers in the run
   (``DEC_SCRIPT_READS_ITS_CALLS``).

   No step but the experiment tries things out. An edit learns from its
   attempts, each applied, built and checked by wired steps. The
   experiment's answer is still a command, run once by itself on the
   check's copy: an experiment has to run code. Measured on a fixture with
   no step trying anything, a whole run committed in 71 min where it had
   taken 81, all its fixes made, while its checks took 31 attempts where 17
   had taken one each and 2 of 16 settled nothing
   (``EVD_NARROW_NODES_ON_A_FIXTURE``). So the experiment may try its
   command first (``DEC_ISSUE_WORKFLOW_EXPERIMENT_TRIES``); this decision's
   statement ended "offer no step a shell" until then.

   A profile naming a graph adds a fourth node to all nine
   (``DEC_ISSUE_WORKFLOW_GRAPH_NODE``).

   Lost: a node for git's history, when 32 of the 68 calls that used git
   came from edits that are given the whole change as a diff
   (``EVD_SHELL_CALLS_COUNTED``); a node that applies a candidate edit to a
   copy and builds it, which is the edit's wired attempts again inside the
   step; and offering the nodes to every step, which invites looking where
   a step's question needs only what it is shown.

.. dec:: The issue workflow's looking steps may query a graph where the profile names a command for it
   :id: DEC_ISSUE_WORKFLOW_GRAPH_NODE
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_131
   :supported_by: EVD_UBC_QUERY_WITHOUT_ITS_CACHE, EVD_GRAPH_NODE_ON_AGCONFLO
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall offer its looking steps a node running a Cypher query by the command its profile names under GRAPH, and offer it nowhere when the profile names none.

   The maintainer asked for it in so many words: "a node that gets the
   cypher and returns the info for example would bee good"
   (``STKH_TOOL_COMMAND_FIXED``). Most projects the workflow is run on have
   no requirements graph, and a node that can only answer that it has none
   still costs a request each time a model tries it, so the profile says
   whether there is one.

   Each looking step's calls name ``graph``, its node type from
   ``lib/graph.toml``, and each looking stage's manifest a tool running
   ``sh -c "$graph" graph "$1"`` in a container of its own that sees the
   project read-only, ``run.sh`` handing it the profile's ``GRAPH`` as the
   grants' setting ``graph`` (``DEC_TOOL_SETTINGS_IN_THE_GRANTS``). It is
   offered only where that setting is set
   (``DEC_TOOL_PROVIDED_WHEN_ITS_SETTING_IS_SET``), and a prompt names it
   only then (``DEC_SCRIPT_READS_ITS_CALLS``). Every stage is checked with
   ``agconflo check`` under the run's grants before anything runs.

   Agconflo's profile names ``cd project && tools/ubc query cypher
   --project docs --strict --no-cache "$1"``. ``--no-cache`` because the
   project is read-only and ubc would otherwise begin each answer with a
   warning about its cache (``EVD_UBC_QUERY_WITHOUT_ITS_CACHE``). The query
   needs the network the profile already grants, for ubc's licence
   (``EVD_UBC_CACHE_DOES_NOT_TRAVEL``), and the origin the profile sets
   (``EVD_UBC_NO_GRANT_FOR_A_LOCAL_ORIGIN``). On Agconflo the understanding
   stage put 8 queries to it, each answered, and still read the graph's
   documents as files 32 times (``EVD_GRAPH_NODE_ON_AGCONFLO``).

   Lost: the node in every stage, answering that there is no graph; stage
   documents of their own for each profile, copies that drift apart; and a
   wired step putting one query to the graph before a stage looks, chosen
   before the model has read anything. ``run.sh`` refusing a profile that
   names a graph without the network was planned and not built: that need
   is ubc's, and another profile's command may need none.

.. dec:: The issue workflow's experiment may try a command on its throwaway copy before it answers
   :id: DEC_ISSUE_WORKFLOW_EXPERIMENT_TRIES
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_134
   :supported_by: EVD_NARROW_NODES_ON_A_FIXTURE, EVD_TRY_NODE_ON_A_FIXTURE
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall offer its experiment step, and no other step, a node that runs a command the step writes on the check's throwaway copy of the project.

   The maintainer's choice of 2026-12-17 (Felix-Ruh/agconflo-issues#43),
   between giving the experiment alone such a node, five attempts in place
   of three, and leaving it: "\"Give just that step a try node\" yes, pls".
   It is the exception the ruling of ``DEC_MODEL_LOOKS_THROUGH_NARROW_NODES``
   left room for: "in some nodes it might keep the full abilities".

   Without it, an experiment learned only from its wired attempts. On a
   fixture the checks took 31 attempts where 17 had taken one each, and one
   probe whose braces did not close failed to compile in all three, never
   run before it was given as the answer (``EVD_NARROW_NODES_ON_A_FIXTURE``).

   The node is ``try``: a ``run`` tool taking ``command``, in the check
   stage's one container, so it works on the same copy the experiment's
   answer then runs on, and what it writes goes with the copy. The step's
   first asking names it with the three looking nodes, and the graph where
   the profile names one, and asks for a command to be run with it first
   unless it plainly runs. The experiment alone has it: its answer is a
   command run on that copy anyway, while an edit's tries would be made in
   the project it is changing.

   Over a whole run on the fixture afterwards, every run of the check
   stage called ``try``, and 20 checks took 24 attempts with none settling
   nothing (``EVD_TRY_NODE_ON_A_FIXTURE``).

   Lost: five attempts in place of three, a value with no measurement
   behind it, each still written blind; and leaving it, at 2 of 16 checks
   settling nothing.

.. dec:: A step inside a loop checks its own answer and asks again
   :id: DEC_RETRY_INSIDE_A_LOOPED_STEP
   :dec_status: superseded
   :decided_on: 2026-09-27
   :decided_in: PR_71
   :statement: A model step inside a loop shall check its own answer and ask again with the reasons within its activation, at most three times, rather than being sent back by a router of its own.

   A step sent back by its own validator and by the loop's judge would take
   its goal on the passes the judge sends back on and its feedback on those
   its validator does, and no one of them encloses the other. No activation
   of it could be given one pass's contexts (``DEC_PASS_CLOCKS``), and
   ``agconflo check`` refuses such a workflow before anything runs
   (``DEC_UNPAIRED_IS_WIRING``). So a looped step keeps its retries inside its
   activation, where the record still holds each attempt as an exchange.
   Outside a loop a validator router sending its step back is accepted.
   Versions 4 to 7 used that, with a holder standing after it, which a node
   type can no longer declare (``DEC_STANDING_REFUSED``).

.. dec:: What the judge can fault is inside the loop it sends back into
   :id: DEC_JUDGED_STEPS_IN_THE_LOOP
   :dec_status: accepted
   :decided_on: 2026-09-27
   :decided_in: PR_71
   :supported_by: EVD_JUDGED_STEP_OUTSIDE_THE_LOOP
   :statement: Every step whose output a development workflow's judge can find at fault shall run inside the loop the judge sends back into.

   A defect in a step that ran once before the loop is found again on every
   pass and never fixed (``EVD_JUDGED_STEP_OUTSIDE_THE_LOOP``). In the
   record-goals workflow every step from choosing the file to writing it
   runs on each attempt, and each sees the judge's feedback in the goal it is
   given.

.. dec:: The record-goals workflow takes its goals one at a time
   :id: DEC_ONE_GOAL_PER_PASS
   :dec_status: accepted
   :decided_on: 2026-09-27
   :decided_in: PR_71
   :supported_by: EVD_RECORD_GOALS_ON_TWO_PULL_REQUESTS, EVD_JUDGE_STATE_PASSED_ON_ALIKE
   :statement: The record-goals workflow shall record its brief's goals one at a time in a single loop whose judge's output is the loop's state.

   A workflow's instances are fixed when it is written, and a brief may hold
   any number of goals. One loop over them keeps the graph the same size for
   one goal or ten. The judge's output says which goal and which pass comes
   next and carries the feedback; the step heading the loop reads nothing
   else. Each accepted goal is staged in git's index, and each attempt starts
   from the index, so a rejected attempt leaves nothing behind and the
   accepted ones are on disk for the next goal to be placed beside.

   The judge was the loop's router until routers stopped making contexts
   (``DEC_ROUTER_PASSES_ON_ITS_INPUTS``). It is now a step like any other,
   and a router after it passes its output back round or on, which changed
   nothing any step was given (``EVD_JUDGE_STATE_PASSED_ON_ALIKE``).

.. dec:: The review asks one kind of finding per step
   :id: DEC_REVIEW_ONE_KIND_PER_STEP
   :dec_status: accepted
   :decided_on: 2026-09-27
   :decided_in: PR_71
   :supported_by: EVD_JUDGE_WEIGHS_WHAT_WAS_RAISED
   :statement: A development workflow's review shall ask for each kind of finding in a step of its own.

   The judge can weigh only what the review raises
   (``EVD_JUDGE_WEIGHS_WHAT_WAS_RAISED``), and one open question - write 8 to
   12 hypotheses about the change - left the weak model to choose what to
   look at. The record-goals review has four: closing words, found by a
   script; claims about how Agconflo behaves, each with the need that
   supports it; each sentence naming a need, which a script pairs with that
   need's statement from the graph for the model to mark correct or wrong;
   and each sentence of the maintainer's note, marked kept, missing or
   contradicted.

.. dec:: A defect rests on a rule the judge quotes
   :id: DEC_JUDGE_QUOTES_ITS_RULE
   :dec_status: accepted
   :decided_on: 2026-09-27
   :decided_in: PR_71
   :supported_by: EVD_JUDGE_WITHOUT_A_RULE_TO_QUOTE, EVD_JUDGE_WITH_A_POLICY
   :statement: A development workflow's judge shall count a finding as a defect only when it quotes, word for word, the sentence of the task, the project's rules or the workflow's review policy that the finding breaks.

   The judge fills in a form per finding: what was found, the rule, the
   sentence of the diff, and whether it is a defect. A script finds the
   quoted rule where it was quoted from, so a defect cannot rest on a rule
   the model made up. The rules must then hold a sentence for each kind of
   finding the review raises: without one for claims and relations the weak
   judge upheld nothing (``EVD_JUDGE_WITHOUT_A_RULE_TO_QUOTE``), and with a
   review policy sentence for each it sent goals back for real defects
   (``EVD_JUDGE_WITH_A_POLICY``).

.. dec:: The workflow's documents are written by its generator
   :id: DEC_WORKFLOW_DOCUMENTS_GENERATED
   :dec_status: superseded
   :decided_on: 2026-09-27
   :decided_in: PR_71
   :statement: The record-goals workflow's documents shall be changed by changing its generator and committed as the generator writes them.

   Its scripts share their helpers - the checks, the self-check loop, the
   tool preamble - and Lua scripts here cannot load one another, so each
   carries its own copy. Written by hand, a fix would have to reach every
   copy. The generated documents are committed, so the workflow runs with
   ``sh``, Docker and ``agconflo`` alone; Python is needed only to change it.
   ``DEC_NO_PYTHON`` is about building the requirements project, which this
   does not touch.

   Superseded by ``DEC_WORKFLOW_SCRIPTS_SHARE_A_MODULE``: versions 1 to 10
   were written by this generator.

.. dec:: The workflow's scripts share their helpers through a module
   :id: DEC_WORKFLOW_SCRIPTS_SHARE_A_MODULE
   :dec_status: accepted
   :decided_on: 2026-10-07
   :decided_in: PR_71
   :supersedes: DEC_WORKFLOW_DOCUMENTS_GENERATED
   :supported_by: EVD_SCRIPTS_REWRITTEN_ALIKE
   :statement: The record-goals workflow's documents shall be written by hand, the helpers its scripts share kept once in a module its scripts require.

   The generator stood in for what scripts could not do: load one another.
   A manifest now names modules its scripts require by name
   (``DEC_MODULES_REQUIRED_BY_NAME``), and the repository holds no Python
   (``DEC_NO_PYTHON_IN_THE_REPOSITORY``), so the generator's one reason is
   gone and its language is ruled out. Its run tracer goes with it: reading a
   run's record is the planned viewer's, not a workflow's.

   ``lib/help.lua`` holds the checks, the step that asks a model and asks
   again with the reasons, and the text every prompt shares - the tool
   preamble and the note on the goal's feedback - so a change to any of them
   reaches every step at once. The scripts were rewritten from what the
   generator wrote, and ran as it did, prompt for prompt
   (``EVD_SCRIPTS_REWRITTEN_ALIKE``).

.. dec:: The brief gives each goal's stakeholder
   :id: DEC_STAKEHOLDER_IN_THE_BRIEF
   :dec_status: accepted
   :decided_on: 2026-09-27
   :decided_in: PR_71
   :supported_by: EVD_STAKEHOLDER_FROM_THE_DEFINITION, EVD_STAKEHOLDER_FROM_THE_BRIEF
   :statement: The record-goals workflow shall record each goal with the stakeholder its brief gives, and choose one by precedent only for a goal the brief gives none.

   Whose goal it is belongs to the maintainer who approves it, with the
   statement: #29's commit says its goals were "worded with the
   stakeholder". Chosen by the weak model from the definition it matched
   once in five, and by precedent three times in five
   (``EVD_STAKEHOLDER_FROM_THE_DEFINITION``); given, five in five
   (``EVD_STAKEHOLDER_FROM_THE_BRIEF``). Precedent stays for a brief that
   leaves it out.

.. dec:: A closing word is a defect only where it closes a set
   :id: DEC_CLOSING_WORD_NAMES_ITS_SET
   :dec_status: accepted
   :decided_on: 2026-09-27
   :decided_in: PR_71
   :supported_by: EVD_CLOSING_WORDS_BANNED_OUTRIGHT, EVD_CLOSING_WORD_NAMES_ITS_SET
   :statement: A development workflow's judge shall count a closing word as a defect only when it names the set of options or mechanisms the sentence declares complete.

   A script finds the words, and most uses close nothing: "each time", "how
   many calls each operation takes". Banned outright, they stopped goals at
   the pass limit (``EVD_CLOSING_WORDS_BANNED_OUTRIGHT``). The judge's form
   now asks which set the sentence declares complete, and a finding whose
   answer is NONE is not counted (``EVD_CLOSING_WORD_NAMES_ITS_SET``).

.. dec:: Development workflows are built and measured on the local model
   :id: DEC_WORKFLOWS_ON_THE_LOCAL_MODEL
   :dec_status: accepted
   :decided_on: 2026-12-12
   :decided_in: PR_94
   :supersedes: DEC_WORKFLOWS_ON_A_WEAK_MODEL
   :supported_by: EVD_SMALL_STEPS_ON_THE_LOCAL_MODEL, EVD_FIRST_FULL_RUN
   :concerns: TOOL_MODEL_SERVER
   :statement: Agconflo's development workflows shall be built and measured with the local Qwen4 35B A3B model at 4-bit quantisation for every model step.

   The maintainer's words of 2026-12-12: "For the local model see the ~
   memories, I want to use the Q4 version with the Q6 table, as configured for
   dsh." The model the development machine serves, as
   ``workflows/issue/models.toml`` names it (``DEC_ISSUE_WORKFLOW_AT_NATIVE_CONTEXT``).

   What ``DEC_WORKFLOWS_ON_A_WEAK_MODEL`` held still holds: a workflow is there
   to make a small model do what it could not do in one call, so its worth is
   measured with one, and a stronger model in any step hides whether the
   structure did the work. The model is local now: it needs no key, so no
   provider key from the environment is ever in reach
   (``RULE_NO_PROVIDER_KEY_FROM_THE_ENVIRONMENT``), and a run costs nothing
   but time.

.. dec:: A workflow run's commits are its own, unsigned
   :id: DEC_WORKFLOW_RUN_COMMITS_UNSIGNED
   :dec_status: superseded
   :decided_on: 2026-12-12
   :decided_in: PR_98
   :supported_by: EVD_ONLY_MAIN_REQUIRES_SIGNATURES
   :concerns: WORKFLOW_ISSUE, TOOL_GIT
   :statement: Agconflo's development workflows shall commit in a run's own clone under the name agconflo workflow, unsigned and without the project's hooks.

   The maintainer's word of 2026-12-12, asked whether it was fine that the
   issue workflow's commits in its throwaway clone carry the name "agconflo
   workflow" and are unsigned, as they are never pushed: "yes".

   A run's commit is the workflow's work, not the maintainer's, and must not
   pass as theirs. ``RULE_NEVER_OVERRIDE_THE_GIT_IDENTITY`` is about the
   repository an agent works in, which a run's clone is not. Superseded on
   2026-12-18 by ``DEC_WORKFLOW_RUN_COMMITS_AS_ITS_ACCOUNT``, once a run's
   commits are pushed to a pull request, whose unsigned commits ``main``
   refuses to merge (``EVD_UNSIGNED_COMMITS_BLOCK_THE_MERGE``).

.. dec:: A workflow run's pushed commits are made by GitHub as a GitHub App of its own, and signed
   :id: DEC_WORKFLOW_RUN_COMMITS_AS_ITS_ACCOUNT
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_135
   :supersedes: DEC_WORKFLOW_RUN_COMMITS_UNSIGNED
   :supported_by: EVD_UNSIGNED_COMMITS_BLOCK_THE_MERGE, EVD_APP_COMMIT_THROUGH_THE_API_VERIFIED, EVD_RUN_PUSHES_AS_THE_APP
   :concerns: WORKFLOW_ISSUE, TOOL_GIT, TOOL_GH
   :statement: Agconflo's development workflows shall make each commit a run pushes through GitHub's API as a GitHub App of their own, which GitHub signs, and commit in a run's own clone without the project's hooks.

   Asked on 2026-12-18 how a run's commits are to be made mergeable, since
   ``main`` refuses a pull request holding unsigned ones, the maintainer
   chose "A bot account" over the run's commits signed with the
   maintainer's key under the workflow's name, ``main``'s protection relaxed,
   and the commits re-signed by hand before a merge; and then: "you can set
   that up pls; i can do what you cant". Then, the same day: "I don't want
   to just do a normal one", for which the account became a GitHub App,
   ``agconflo-workflow``, installed on Felix-Ruh/agconflo and
   Felix-Ruh/agconflo-issues with contents, pull requests and issues to
   read and write; and then: "can you then do the rest on your own?"

   A commit GitHub makes through its REST git data API for the app's token,
   no author given, is the app's and signed by GitHub
   (``EVD_APP_COMMIT_THROUGH_THE_API_VERIFIED``); one pushed by ``git`` is
   signed by no one. So ``run.sh`` commits in its clone as before, as
   ``agconflo workflow`` and unsigned, and pushes a commit by uploading each
   file it changes as a blob, making its tree on the last pushed one's and
   checking it is the clone's, making the commit on the last pushed one, and
   then making the branch or moving it forward. The work never passes as
   the maintainer's: its author is ``agconflo-workflow[bot]``, its committer
   and signer GitHub.

   Lost: GraphQL's ``createCommitOnBranch``, signed as well, whose file
   changes carry no mode, so an executable bit or a link would be lost; and
   pushing the clone's commit by ``git`` to a ref of its own and having
   GitHub make it again from its tree, a second ref made and deleted for
   each push.

.. dec:: The issue workflow's gate on Agconflo is the whole commit hook, failing where it would skip
   :id: DEC_AGCONFLO_GATE_IS_THE_WHOLE_HOOK
   :dec_status: accepted
   :decided_on: 2026-12-13
   :decided_in: PR_112
   :supported_by: EVD_GATE_RUNS_IN_A_TOOL_STEP, EVD_GATE_NEEDS_A_CONTAINER_ENGINE
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall check Agconflo by running its commit hook on everything the run changed, and count as failed a run of it that skipped a gate for a tool, a grant or a toolchain it lacked.

   A commit the workflow makes must have passed what a commit of the
   maintainer's passes, and the hook is that, the CI's checks among it. The
   hook itself skips the documentation gates where ``ubc`` is missing or
   its grant unavailable, and the Rust ones without cargo, and then says
   "ok": right for a person committing, whom CI catches, and wrong for a run
   whose commit nothing else checks (``EVD_GATE_RUNS_IN_A_TOOL_STEP``). The
   skip its documentation self-test makes when nothing staged concerns it is
   the hook's own, and is kept.

   Agconflo's profile gives the steps what the hook needs: the network
   through the caller's proxy, ``github.com``'s address, ``ubc`` and
   ``nextest`` copied into the clone, an origin on GitHub, and a Docker
   engine holding the images its tests pin. Running CI's own workflow in the
   step was the alternative, and it would leave out the change records and
   comment gates the hook adds.

.. dec:: The issue workflow's local model is priced at nothing
   :id: DEC_LOCAL_MODEL_PRICED_AT_NOTHING
   :dec_status: accepted
   :decided_on: 2026-12-13
   :decided_in: PR_115
   :supported_by: EVD_CALL_LIMIT_RECORDED_NOWHERE, EVD_AGCONFLO_RUN_ENDED_AT_THE_CALL_LIMIT
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :statement: The issue workflow shall price the model its stages run on at nothing in its model mapping, and set no count of model calls in their manifests.

   The maintainer's words of 2026-12-13: "the local model costs nothing". Its
   calls are then bounded by nothing (``DEC_CALLS_BOUNDED_BY_PRICE_OR_COUNT``),
   and a step works as long as its question needs; the counts of 30 and 4 its
   stages set were chosen nowhere (``EVD_CALL_LIMIT_RECORDED_NOWHERE``) and
   ended working steps (``EVD_AGCONFLO_RUN_ENDED_AT_THE_CALL_LIMIT``). A step
   that loops is stopped by the person, who sees the run's journal. The
   goal-recording workflow runs on a paid provider whose price is not
   recorded here, and keeps its count until one is.

.. dec:: The issue workflow's stages give no budget
   :id: DEC_LOCAL_STAGES_GIVE_NO_BUDGET
   :dec_status: accepted
   :decided_on: 2026-12-13
   :decided_in: PR_116
   :supported_by: EVD_BUDGET_RECORDED_NOWHERE, EVD_AGCONFLO_RUN_ENDED_AT_THE_BUDGET
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall give no budget in its stages' manifests.

   The maintainer's words of 2026-12-13: "the local model is still free and
   shouldn't be limited in calls". Its one model priced at nothing, a stage
   is held to no count of steps (``DEC_STEPS_BOUNDED_BY_PRICE_OR_COUNT``);
   the budgets of 120, 80, 40, 20 and 4 were chosen nowhere
   (``EVD_BUDGET_RECORDED_NOWHERE``) and ended its first stage on Agconflo
   (``EVD_AGCONFLO_RUN_ENDED_AT_THE_BUDGET``). Run under a mapping that gives
   a role no price, a stage is refused for the missing budget, naming it,
   rather than run under a count nobody chose. The goal-recording workflow
   keeps its 600, its mapping pricing nothing.

.. dec:: The issue workflow runs on the preset for small steps, then the long preset
   :id: DEC_ISSUE_WORKFLOW_ON_TWO_PRESETS
   :dec_status: superseded
   :decided_on: 2026-12-15
   :decided_in: PR_117
   :supported_by: EVD_STEP_OUTGREW_ITS_MODEL, EVD_SERVER_SWAPS_BETWEEN_REQUESTS, EVD_STEPS_PRESET_MEASURED
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :statement: The issue workflow shall map its role worker to the local server's preset for small steps, holding 65536 tokens, and then to its long preset of the same model, holding 409600, both on one device and priced at nothing.

   Both are presets of the local model llama-server's router serves
   (``DEC_WORKFLOWS_ON_THE_LOCAL_MODEL``), each a section of its name in the
   router's presets file, ``~/.config/llama-server/presets.ini``: Qwen4 35B
   A3B, the Q4 quant with the Q6 quant's table. The preset for small steps,
   ``Qwen4-35B-A3B-UD-Q4_K_XL-steps``, holds 65536 tokens and predicts three
   tokens ahead, and generates fastest (``EVD_STEPS_PRESET_MEASURED``); the
   long preset, ``Qwen4-35B-A3B-UD-Q4_K_XL``, the one dsh's sessions use,
   holds 409600. The router loads one at a time, so both name the device
   ``gpu`` (``DEC_SWITCHED_PER_DEVICE``), and the 65536 is the context the
   server reported refusing a step that outgrew it
   (``EVD_STEP_OUTGREW_ITS_MODEL``). Agconflo sends neither sampling nor
   reasoning options, so each preset's sampling applies and the model's own
   chat template turns thinking on at the effort "high". Both cost nothing
   (``DEC_LOCAL_MODEL_PRICED_AT_NOTHING``).

   Lost: the long preset alone, under which every step generates at 37.9
   instead of 62.7 tok/s; and the preset for small steps alone, the run of
   2026-12-14 that failed.

   Superseded by ``DEC_ISSUE_WORKFLOW_ON_STRATA``: the same model served by
   another engine generates more than twice as fast at its full context.

.. dec:: The issue workflow runs on the local model as Strata serves it, at its whole context
   :id: DEC_ISSUE_WORKFLOW_ON_STRATA
   :dec_status: superseded
   :decided_on: 2026-12-17
   :decided_in: PR_121
   :supersedes: DEC_ISSUE_WORKFLOW_ON_TWO_PRESETS
   :supported_by: EVD_STRATA_STEPS_MEASURED, EVD_STRATA_SLOTS_MEASURED, EVD_STAGE_ON_STRATA
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :statement: The issue workflow shall map its role worker to one model, the local model as Strata serves it on the development machine with 409600 tokens of context, one request at a time, on one device and priced at nothing.

   The maintainer's words of 2026-12-17: "you should also change the
   endpoints to strasa or how it was called"; "also add a config there for
   the short context and measure it. though if it isn't that much faster, we
   might want to remove the short context one"; and "you also need to
   compare the steps preset to the normal strata one. if it isn't
   substanstially faster just use the normal one and reduce the
   compmplexity with that".

   The same weights and table as before (``DEC_WORKFLOWS_ON_THE_LOCAL_MODEL``),
   served by Strata, which the machine starts on the first connection to
   ``127.0.0.1:9932`` and stops after ten idle minutes. On step-sized
   requests it generates at 155 to 160 tok/s where the preset for small
   steps of llama-server's router gave 66 (``EVD_STRATA_STEPS_MEASURED``),
   and the issue workflow's message stage took 4.5 s instead of about 26 s
   (``EVD_STAGE_ON_STRATA``). A start of Strata at 65536 tokens was 2 to
   5 % faster than its start at 409600, within what one start varies
   between runs, so there is one model and no step outgrows it before
   409600 tokens. Agconflo sends neither sampling nor reasoning options;
   Strata gives a request naming none Qwen's sampling for thinking, and the
   model's chat template thinks.

   One request at a time, as the server is started: the issue workflow
   sends no two steps at once (Felix-Ruh/agconflo-issues#11). Measured for
   when it does (``EVD_STRATA_SLOTS_MEASURED``): four slots of 65536 tokens
   gave four requests 1.35 times the generation of one alone, two slots
   1.2 times, and two slots of 409600 nothing, while pinning a second
   window's memory.

   Lost: Strata at 65536 tokens beside it for small steps, a second start of
   33 to 70 s whenever a request outgrew it, for a few per cent; and
   llama-server's two presets, at less than half the speed.

   Superseded by ``DEC_ISSUE_WORKFLOW_AT_NATIVE_CONTEXT``: the same server
   holds the model's native length since 2026-12-20, and the mapping
   follows it.

.. dec:: The issue workflow runs on the local model as Strata serves it, at its native context of 1048576 tokens
   :id: DEC_ISSUE_WORKFLOW_AT_NATIVE_CONTEXT
   :dec_status: accepted
   :decided_on: 2026-12-20
   :decided_in: PR_163
   :supersedes: DEC_ISSUE_WORKFLOW_ON_STRATA
   :supported_by: EVD_LOCAL_MODEL_NATIVE_CONTEXT, EVD_STRATA_WHOLE_CONTEXT_MEASURED, EVD_COLD_START_ANSWERED_AT_NATIVE_CONTEXT
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :statement: The issue workflow shall map its role worker to one model, the local model as Strata serves it on the development machine with 1048576 tokens of context, one request at a time, on one device and priced at nothing.

   The maintainer's words of 2026-12-20: "ok, I'd then want to change the
   400k preset to be a 1m one. if I have any problems with stuttering we can
   add a second 600k one. also configure the dsh limits for that then", and
   "and configure all usages to then use that new length".

   The machine's Strata preset holds the model's native length since that
   day (``EVD_LOCAL_MODEL_NATIVE_CONTEXT``). What the mapping gives a model
   is where a step is cut off: once a model call's request and answer have
   taken as many tokens, the call sends no further request
   (``DEC_FIRST_MODEL_NOT_KNOWN_TOO_SMALL``), so at 409600 a step would stop
   with the server holding two and a half times as much. Measured at
   409600, 614400 and 1048576 (``EVD_STRATA_WHOLE_CONTEXT_MEASURED``): the
   same speed on requests up to about 300,000 tokens and four of four facts
   found across a prompt of a million; the cost is 10 % fewer experts in
   graphics memory, 6 GiB more pinned memory and a start of 34 to 140 s
   instead of 24 to 30, which a call waits through
   (``EVD_COLD_START_ANSWERED_AT_NATIVE_CONTEXT``). The rest of
   ``DEC_ISSUE_WORKFLOW_ON_STRATA`` holds: one request at a time, the
   server's sampling, priced at nothing.

   Lost: keeping 409600, which no longer matches the server and cuts steps
   off at 40 % of what it holds; 614400, the maintainer's fallback should
   the machine stutter, which the mapping would then follow.

   Approved by the maintainer on 2026-12-20 with the plan of ``PR_163``:
   "I also approve it for agconflo".

.. dec:: The edit stage takes an edit as applied when the command applying it exits 0
   :id: DEC_EDIT_APPLIED_BY_ITS_STATUS
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_120
   :supported_by: EVD_EXIT_STATUS_READ_FROM_TEXT, EVD_EDIT_STAGE_READS_PARTS
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow's edit stage shall take an edit as applied when the command applying it exits 0, in deciding whether to run its check and in recording the attempt.

   The command ``lib/edit.lua`` writes exits 0 exactly when it prints
   ``applied:`` and 3 when it refuses, and an exit status is code's to read
   (``RULE_FIX_CODE_BEFORE_A_MODEL``), now a part of its own
   (``DEC_RUN_STATUS_A_PART``). ``checking.lua``, the router sending an
   applied edit to its check, and ``attempts.lua`` decide it together: one
   deciding by the status and the other by the text would run a check on an
   edit counted as not applied, or the reverse.

   Lost: the output's text beginning ``applied:``, which is text matched where
   a status says it, and which anything printed before that line, standard
   error being merged into the output, would read as not applied.

   Chosen in the review of the plan for Felix-Ruh/agconflo-issues#8.

.. dec:: The issue workflow's driver reads its checks' exit status out of text until the workflow is one run
   :id: DEC_DRIVER_STATUS_LEFT_TO_ONE_RUN
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_120
   :supported_by: EVD_EXIT_STATUS_READ_FROM_TEXT
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow's driver shall read the exit status of the checks it runs out of the run stage's printed result until its checks are steps of one run.

   A process hands a shell text, so ``run.sh`` reads whatever the run stage
   prints as text; a command's status as a part reaches the stages' scripts,
   not the shell. Its reading goes with ``run_command`` when the workflow is
   rewritten as one run (``STOPGAP_STAGES_CHAINED_BY_A_SCRIPT``), its checks
   then tool steps whose status a script reads from its parts.

   Lost: the run stage printing the status alone, a code step taking the
   part. ``run.sh`` would still read text from a file, and the commit
   message's line naming the last line of the final gate's output would lose
   that line, or the gate - Agconflo's whole commit hook - would run twice.

   Chosen in the review of the plan for Felix-Ruh/agconflo-issues#8.

.. dec:: The issue workflow's model ends an answer at 131,072 tokens
   :id: DEC_ISSUE_WORKFLOW_CEILING
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_127
   :supported_by: EVD_LONGEST_CALL_ON_STRATA, EVD_A_STEP_THOUGHT_TEN_MINUTES, EVD_STRATA_CUTS_AT_MAX_TOKENS
   :concerns: WORKFLOW_ISSUE, TOOL_MODEL_SERVER
   :statement: The issue workflow shall give the model its stages run on a ceiling of 131072 tokens in its model mapping.

   A guard against a call that never ends, set far above what any step
   needs (``RULE_NO_CAP_ON_THINKING``): at least three times the longest
   request measured, 29,572 tokens in a whole run on Strata
   (``EVD_LONGEST_CALL_ON_STRATA``), and the next power of two above that.
   At the 167 tokens a second that run's longest requests were written at,
   a call reaching it has run for about 13 minutes. Strata counts the
   thinking in (``EVD_STRATA_CUTS_AT_MAX_TOKENS``), and it answered requests
   giving 409,600 and 500,000, its whole context and more, beside a short
   prompt, so a ceiling refuses no request for the room it leaves the
   prompt.

   Lost: 65,536, the plan's number of 2026-12-17 and the limit the chat
   front end on this machine sets, three times the longest request
   measured until then (``EVD_A_STEP_THOUGHT_TEN_MINUTES``) but only 2.2
   times the one measured since; and no ceiling, under which a call that
   never ends holds the run until someone kills it.

   Chosen in the plan for Felix-Ruh/agconflo-issues#10, its number measured
   again before it was set, as the plan asked.

.. dec:: A step inside a loop asks again within its activation, as often as its workflow decides
   :id: DEC_RETRY_KEPT_INSIDE_THE_STEP
   :dec_status: superseded
   :decided_on: 2026-12-17
   :decided_in: PR_128
   :supersedes: DEC_RETRY_INSIDE_A_LOOPED_STEP
   :statement: A model step inside a loop shall check its own answer and ask again with the reasons within its activation rather than being sent back by a router of its own, as many times as its workflow decides.

   For the reasons ``DEC_RETRY_INSIDE_A_LOOPED_STEP`` gives, which stand.
   Its "at most three times" was the record-goals workflow's count, which
   its ``lib/help.lua`` keeps; the issue workflow asks at most five times
   (``DEC_ISSUE_WORKFLOW_FIVE_TRIES``), and one count for every workflow
   would hold each to a number measured on another.

.. dec:: The issue workflow asks a step again to say its refused answer in the form
   :id: DEC_RETRY_RESTATES_THE_ANSWER
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_128
   :supported_by: EVD_RETRY_LOOKED_AGAIN_ON_ISSUE_2, EVD_RETRY_LOOKED_AGAIN_ON_A_FIXTURE, EVD_RESTATE_RETRY_ON_STRATA, EVD_RETRY_RESTATE_CHECKED, EVD_RESTATING_RETRY_ON_A_FIXTURE
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall ask a step whose answer was refused for its form to say the same again in the form, shown the whole answer and the fault with any length measured, its instruction to use its tool left out.

   Asked with its whole question again, the model did its work again
   (``EVD_RETRY_LOOKED_AGAIN_ON_A_FIXTURE``); asked to say the same again,
   it looked at the project in 3 of 22 tries, not 8 of 8
   (``EVD_RESTATE_RETRY_ON_STRATA``), and over a whole run afterwards its
   retries made 6 shell calls, not 155
   (``EVD_RESTATING_RETRY_ON_A_FIXTURE``). A step's sentences on its tool are a
   field of their own, ``look``, which ``lib/ask.lua`` adds after the
   question on the first asking only; the retry ends "Say the same again in
   the form asked for. It holds what is needed, so do not look at the
   project again", the last clause only where the step has a ``look``. The
   whole answer is shown, since one cut at 600 characters lost the part an
   edit was to keep. The retry names no tool, though its step still offers
   one, departing from ``DEC_PROMPT_NAMES_ITS_TOOLS``: telling it of the
   tool is what sent it looking. A refused answer that is a call written
   out as text gets no handling of its own (Felix-Ruh/agconflo-issues#40).

   Lost: the retry as it was, which looked again 8 of 8 times; going on in
   the step's own conversation, which each ``host.complete`` starts afresh,
   and which would send a whole exploration again to repair one answer;
   offering no tools on the retry, an engine option for what the probe put
   at one read in 3 of 22 tries; stripping a known sentence out of the
   question in ``lib/ask.lua``, code matching prose that the next rewording
   breaks; and ``lib/ask.lua`` spotting a call's markup in an answer, which
   matches one model's markup for 2 answers in 110 requests.

   Chosen in the plan for Felix-Ruh/agconflo-issues#23, approved after its
   measurement on Strata.

.. dec:: The issue workflow asks a step at most five times for an answer in its form
   :id: DEC_ISSUE_WORKFLOW_FIVE_TRIES
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_128
   :supported_by: EVD_RESTATE_RETRY_ON_STRATA, EVD_RESTATING_RETRY_ON_A_FIXTURE
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall ask a model step at most five times for an answer in its form before the step fails.

   The maintainer's words of 2026-12-17, approving the retry of
   ``DEC_RETRY_RESTATES_THE_ANSWER``: "also make the maximum 5 tries". A
   restated answer was still refused in 3 of 22 tries
   (``EVD_RESTATE_RETRY_ON_STRATA``), and a try now restates rather than
   does the work again, so a try more costs one answer more. Three
   unusable answers in a row ended a step before; five do now. Over a whole
   run with five, no step ran out of them
   (``EVD_RESTATING_RETRY_ON_A_FIXTURE``).

   Lost: three tries, the count ``lib/ask.lua`` had, which no decision of
   the issue workflow recorded.

.. dec:: The issue workflow's looking nodes refuse a graph's documents and point to the graph
   :id: DEC_ISSUE_WORKFLOW_GRAPH_FILES_REFUSED
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_133
   :supported_by: EVD_GRAPH_NODE_ON_AGCONFLO, EVD_GRAPH_FOLDER_LEFT_OUT_BY_PATH, EVD_GRAPH_FILES_REFUSED_ON_AGCONFLO, EVD_DOCS_NAME_NEEDS_ON_AGCONFLO
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow's looking nodes shall refuse each document of the graph a profile names with a pointer to the graph node.

   With ``graph`` offered on Agconflo, the understanding stage still read
   the graph's documents as files 32 times (``EVD_GRAPH_NODE_ON_AGCONFLO``).
   The maintainer's words of 2026-12-18, on having ``read`` refuse them as
   the chat's hook does: "yes, though that would also mean it needs a
   seperate edit tool, which just takes a graph node id and a property and
   a new value to update stuff and one to insert and one for connections"
   (``DEC_ISSUE_WORKFLOW_NEED_NODES``).

   A profile names the folder holding the documents in ``GRAPH_FILES``
   (Agconflo's ``docs``). The three commands of every looking manifest
   read it as the grants' setting ``graph_files``
   (``DEC_TOOL_SETTINGS_IN_THE_GRANTS``); empty, they do what they did
   before. ``read`` normalises its path with
   ``realpath -m`` first, so that ``./docs``, ``src/../docs`` and a symlink
   into the folder are refused as well, with "docs/x.rst holds the
   requirements graph: ask graph" and an example query. ``search`` and
   ``list`` refuse a folder inside it, and for ``.`` leave it out and say so
   in one line (``EVD_GRAPH_FOLDER_LEFT_OUT_BY_PATH``). ``GRAPH_FILES``
   without ``GRAPH`` ends a run with status 2 before anything runs: it
   would leave the model blind to the graph. Where ``graph`` is offered, an
   item of the understanding stage's ``docs`` answer may name a need by its
   id in place of a path and line, which a need read through the graph has
   none of (``EVD_GRAPH_FILES_REFUSED_ON_AGCONFLO``); so allowed, it named
   5 needs and aimed no call at the documents
   (``EVD_DOCS_NAME_NEEDS_ON_AGCONFLO``).

   Lost: the engine refusing folders, which would build a workflow's choice
   into the engine (``RULE_ENGINE_KNOWS_NO_WORKFLOW``); guarded copies of
   the three commands in a lib file, swapped in for the manifests' lines, two
   copies of each command to drift apart; and leaving the folder out of
   ``.`` without a word, after which a model looks for the documents
   elsewhere.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_133``:
   "yes, I approve and put all of them in."

.. dec:: The issue workflow changes a graph through nodes that set a property, insert a need and link two
   :id: DEC_ISSUE_WORKFLOW_NEED_NODES
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_133
   :supported_by: EVD_NEED_NODES_ON_AGCONFLO
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow's edit step shall change the graph a profile names through three nodes, one setting a property of a need, one inserting a need and one linking two needs.

   In the maintainer's words (``DEC_ISSUE_WORKFLOW_GRAPH_FILES_REFUSED``):
   "a seperate edit tool, which just takes a graph node id and a property
   and a new value to update stuff and one to insert and one for
   connections". A step that cannot read the documents cannot copy an
   edit's FIND lines from them either.

   ``need_set (id, property, value)`` sets ``title``, ``content`` (the body)
   or an option such as ``statement`` or a link, whose list it replaces,
   adding an option the need lacks. ``need_insert (after, type, id,
   title)`` writes a new directive holding only ``:id:`` after the need
   ``after``, in its document, for the other two to fill. ``need_link (id,
   link, target)`` adds ``target`` to the link once. They are tools the edit
   step calls, each changing the clone at once, offered to that step alone
   and only where the profile sets ``GRAPH_FILES``. There the step may
   answer ``NONE`` when it made the change through them alone, an edit of a
   file under the folder is refused when it is applied, and an edit's check
   is ``BUILD`` and then the profile's graph check
   (``DEC_NEED_NODES_ANSWER_WITH_THE_CHECK``).

   Lost: a layout of the edit's answer for a graph change, applied by code
   as a file edit is: a new need would arrive whole in one answer, and a
   requirement with its links would fail the check of every attempt but the
   last, since each is checked alone. An insert taking every field: a long
   value of several parts for a small model to lay out. A document's path
   in place of ``after``: the model knows needs from ``graph``, not where
   they stand. The nodes in the check stage's experiment, which works on a
   copy that is thrown away.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_133``:
   "yes, I approve and put all of them in."

.. dec:: The issue workflow's need nodes edit a directive through a Rust tool of the repository's own
   :id: DEC_NEED_NODES_EDIT_BY_A_RUST_TOOL
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_133
   :supported_by: EVD_UBC_WRITES_NO_NEED, EVD_ISSUE_IMAGE_HAS_PERL_NOT_PYTHON
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow's need nodes shall find a need's directive by its id under the profile's graph folder and edit it through a Rust tool built from the repository into the workflow's tool image.

   The maintainer's words of 2026-12-18, on a Perl script proposed here
   first because the tool image had Perl and no Python: "we could add
   python, which would probably make sense. again, fit the engine to our
   needs not work around with the stuff that exists"; told that it collides
   with ``DEC_NO_PYTHON_IN_THE_REPOSITORY``: "then not", and "I guess that
   was a requirement from me? but then shouldn't it be in Rust or something
   else, not randomly perl, which is never used?"

   A crate of the workspace, as ``crates/junit-to-needs`` is, whose binary
   takes ``set``, ``insert``, ``link`` and ``delete``
   (``DEC_NEED_NODES_DELETE_ONLY_THEIR_OWN``), and ``file`` for a file edit
   (``DEC_FILE_EDIT_APPLIED_BY_THE_RUST_TOOL``), with their values as arguments,
   never spliced into a command (``DEC_ARGUMENTS_NAMED_IN_ORDER``), and
   which ``prepare.sh`` builds into the tool image with the pinned
   toolchain. It refuses an id it finds no time or twice, a line end in any
   value but ``content``, an id that already exists for an insert and an
   ``after`` it cannot find, and leaves the file as it was when it refuses.
   Its tests run with the workspace's, under the commit hook.

   Lost: a Perl script put into the manifest's commands, a parser of
   directives tested only by probes, in a language the repository uses
   once, for ``lib/edit.lua``'s apply; Python, which the repository holds
   none of (``DEC_NO_PYTHON_IN_THE_REPOSITORY``) and the tool image lacks
   (``EVD_ISSUE_IMAGE_HAS_PERL_NOT_PYTHON``); and ubc, which writes no need
   (``EVD_UBC_WRITES_NO_NEED``).

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_133``:
   "yes, I approve and put all of them in", the tool applying a file edit
   as well (``DEC_FILE_EDIT_APPLIED_BY_THE_RUST_TOOL``).

.. dec:: The issue workflow applies a file edit through the same Rust tool
   :id: DEC_FILE_EDIT_APPLIED_BY_THE_RUST_TOOL
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_133
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow's edit stage shall apply a file edit through the Rust tool its need nodes use, which changes the file only where the text to find stands in it exactly once.

   ``lib/edit.lua`` applied an edit by a Perl program handed to the shell
   inside single quotes, which no decision recorded and no test of the
   workspace ran. The maintainer chose this part of ``PR_133``'s plan on
   2026-12-18: "yes, I approve and put all of them in". What the apply does
   stays as it was: an empty FIND creates a file that does not exist yet,
   FIND standing in the file other than once is refused with the count, and
   the answer says what was done, so ``DEC_EDIT_APPLIED_BY_ITS_STATUS`` reads
   it as before. The repository then holds no Perl.

   Lost: keeping the Perl, a second language for one program the crate can
   hold with tests.

.. dec:: A need that stood before a run changes only as its profile lets its type
   :id: DEC_NEED_NODES_GUARD_WHAT_STOOD
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_133
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow's need nodes shall set a property of a need that stood before the run only where its profile lets that need's type be changed.

   The maintainer asked on 2026-12-18: "which nodes should it actually be
   able toedit? only the one it created on its own in the workflow?", and
   on the recommendation below: "regarding delete and etit, I'd do it like
   you recommended".

   A need the run inserted takes anything. Of the needs that stood, the
   profile names in ``GRAPH_KEPT`` the types that take only new links, and in
   ``GRAPH_STATUS`` the fields still set on them. Agconflo keeps
   ``stkh_req`` (changed only at its stakeholder's word), ``evd`` and
   ``test_run`` (what was measured and run), ``rule`` and ``activity`` (the
   maintainer's way of working), ``pull_request`` and ``dec``, whose
   ``dec_status`` may still become ``superseded`` when a new decision
   supersedes it. Requirements, architecture, components, test cases and
   usages that stood may be changed, under the change procedure
   (``DEC_ISSUE_WORKFLOW_CHANGE_PROCEDURE``). What stood is read from the
   run's starting commit, which ``run.sh`` names in the clone as
   ``refs/issue/base``.

   Lost: only the needs the run inserted, which would leave a requirement an
   issue has to change, and an existing decision a new evidence supports,
   out of reach; and every need open to change, which nothing would keep
   from rewording a measurement or a rule.

.. dec:: A need is deleted only where the run inserted it
   :id: DEC_NEED_NODES_DELETE_ONLY_THEIR_OWN
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_133
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow's need nodes shall delete only a need the run inserted itself.

   The maintainer asked on 2026-12-18: "also, should it also be able to
   delete nodes?", and approved the recommendation: "regarding delete and
   etit, I'd do it like you recommended". ``need_delete (id)`` undoes an
   insert gone wrong. A need that stood is retired as the project retires
   one: a decision superseded by a new one, a requirement changed or
   removed with its change record, a measurement kept as it was.

   Lost: deleting any need, which would let a run drop what the project
   keeps by design; and no delete, which would leave a wrong insert to be
   filled in rather than taken back.

.. dec:: A need node answers with its diff and the graph's check
   :id: DEC_NEED_NODES_ANSWER_WITH_THE_CHECK
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_133
   :supported_by: EVD_GRAPH_CHECKS_TIMED
   :concerns: WORKFLOW_ISSUE
   :statement: A need node of the issue workflow shall answer with the diff of the document it changed and the output of the graph check its profile names.

   The profile names the check in ``GRAPH_CHECK``: for Agconflo, the graph's
   documents formatted with ``ubc format``, which leaves every one but a
   changed one as it was, then ``ubc check --deny warning`` and the Cypher
   gates, under a second together on this machine
   (``EVD_GRAPH_CHECKS_TIMED``). The answer is what the tool said, with the
   need as it now stands, the check's output and status, and the diff of the
   graph's documents since the last commit. A change the check fails is
   kept, since a need just inserted fails it until the other nodes fill it;
   the model reads the failure in the answer and goes on.

   Lost: rolling back a change its check fails, under which an insert could
   never stand; and no check, under which a fault shows only at the
   attempt's check, one step later.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_133``:
   "yes, I approve and put all of them in."

.. dec:: The issue workflow files what it confirms and does not put right
   :id: DEC_ISSUE_WORKFLOW_FILES_WHAT_IT_LEAVES
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_136
   :supported_by: EVD_FINDINGS_LEFT_IN_THE_RUN_FOLDER
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall file each defect it confirms and does not put right as an issue of its own.

   Asked by the maintainer on 2026-12-18: "also file that the workflow
   probably misses logic for filing found issues (which also need to be
   filed correctly with gathering and validating the issue context, similar
   to how the EpubTTS issues usually get created by the agent automatically
   and filed when fining any)". Filed: a defect older than the change, and
   one the change made past the cap of five fixes. A run given a task file
   files nothing and lists them in its report.

   Lost: the report alone, where run 43's sixth confirmed defect stayed with
   the run's folder.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_136``: "I
   approve both."

.. dec:: A confirmed suspicion is checked again on the code before the change
   :id: DEC_ISSUE_WORKFLOW_FINDINGS_CHECKED_ON_THE_BASE
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_136
   :supported_by: EVD_FINDINGS_LEFT_IN_THE_RUN_FOLDER
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall check each confirmed suspicion again on the code before the change.

   The check stage runs the same claim on a worktree of the clone at the
   base. Confirmed there too, the defect is older than the change: filed,
   not put right, unless the task asks for it. Confirmed only after the
   change, it is put right as now, and filed past the cap.

   Lost: the model judging a defect's age by reading, a guess; and putting
   right whatever is confirmed, under which run 43 widened its change to
   the byte widths the code measured before it as well.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_136``: "I
   approve both."

.. dec:: The tracker is searched before a defect is filed
   :id: DEC_ISSUE_WORKFLOW_SEARCHES_BEFORE_FILING
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_136
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall search the tracker for a defect before it files it and name a match in its place.

   A step names the words to search for; ``run.sh`` runs the profile's
   ``TRACKER_SEARCH`` command on them on the host, as the logins are used
   by wired steps only; a second step judges what it found, answering a
   matching issue's number or ``NEW``. A match is named in the report and
   the pull request, and no issue is created.

   Lost: a search node a model calls, which would take the host's login
   into a step's container; commenting on the match, noise on an issue
   already stated; and filing anyway for the maintainer to merge, the
   duplicates the search exists to prevent.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_136``: "I
   approve both."

.. dec:: An issue is written in the form the profile names
   :id: DEC_ISSUE_WORKFLOW_ISSUE_FORM_FROM_THE_PROFILE
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_136
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall write an issue in the form its profile names.

   ``ISSUE_FORM`` is a sentence as ``RECORD`` is: on Agconflo the sections
   its issues have, what is needed, what happens today with the real
   output, where it was met, what is to decide and when it is done.

   Lost: one form in the workflow, which fits Agconflo's issues about
   workflows and not another project's about its code.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_136``: "I
   approve both."

.. dec:: A run files three issues at most
   :id: DEC_ISSUE_WORKFLOW_THREE_ISSUES_A_RUN
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_136
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall file at most three issues in one run.

   The rest are listed in the report and the pull request.

   Lost: no cap, under which a confused run floods the tracker; and one,
   which loses real findings where a run makes several.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_136``: "I
   approve both."

.. dec:: The issue workflow changes a requirement by the project's change procedure
   :id: DEC_ISSUE_WORKFLOW_CHANGE_PROCEDURE
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_133
   :supported_by: EVD_NEED_NODES_ON_AGCONFLO, EVD_PLAN_NAMES_REQUIREMENTS_ON_AGCONFLO
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall change an existing requirement only with the impact analysis and the change record its profile's change procedure asks for.

   Put in scope by the maintainer on 2026-12-18 ("put all of them in"). On
   Agconflo a requirement changes only because its parent changed or because
   it is wrong against its parents (``RULE_NEVER_CHANGED_FOR_OTHER_WORK``),
   named in the plan (``RULE_CHANGE_NAMED_IN_THE_PLAN``), with
   ``scripts/impact.sh`` run and each of its rows given a verdict
   (``RULE_CHANGE_IMPACT_ANALYSED``), and recorded as a decision in
   ``docs/decisions/changes.rst`` resting on evidence of that analysis
   (``RULE_CHANGE_RECORDED``), which ``scripts/change-records.sh`` holds.

   - **A node:** a profile key ``IMPACT`` (Agconflo's runs ``sh
     scripts/impact.sh "$1"`` and leaves out ubc's warning that it cannot
     write its cache in a project it may only read) gives ``impact (id)`` to
     the plan stage's looking steps and to the edit step, in the container
     of the ``graph`` node, which reads the project.
   - **The plan:** where ``IMPACT`` is set, the plan stage asks of each
     existing requirement the approach changes what raised the change and
     which of the two reasons holds. An answer naming neither, or no reason
     at all, ends the run with a status of its own, saying why: the
     maintainer's to decide (``RULE_WORKFLOW_STEP_STOPS_FOR_THE_MAINTAINER``).
     Otherwise each changed requirement gets an edit of its own, made before
     the other edits, recording the change as the profile's ``RECORD`` says:
     on Agconflo the evidence, the analysis with a verdict for each row, and
     the change record resting on it. A record is no change to the code: it
     alone counts as no change made, and the revert proofs leave it in.
   - **The check:** Agconflo's ``GRAPH_CHECK`` runs ``change-records.sh`` on
     the staged clone as well, against the run's start with the new
     ``--staged-since``, since a record made in an earlier edit stands in an
     earlier commit; so a statement changed without its record shows in the
     node's answer at once rather than in the gate at the end.
     Without it, a statement reworded through ``need_set`` passed the graph
     check and would have been refused only by the commit hook
     (``EVD_NEED_NODES_ON_AGCONFLO``).

   Lost: the commit hook's check alone, which fails a test edit's gate and
   no code edit's build, and tells the model nothing of the procedure; a
   stage of its own for the procedure, more steps for what the plan already
   lists; and the procedure in the notes alone, which a model without a
   node to run ``impact.sh`` cannot follow.

   Approved by the maintainer on 2026-12-18: "yes I approve".

.. dec:: The issue workflow is started on an issue by its number
   :id: DEC_ISSUE_WORKFLOW_STARTED_ON_AN_ISSUE
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_135
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall take its task from the project's tracker when it is started on an issue by its number.

   ``run.sh --issue N`` runs the profile's ``TRACKER`` command on the host,
   which prints the issue's title, body and comments, and that text is the
   task. A run given ``--task FILE`` works as before, opening and pushing
   nothing: the fixtures have no tracker, and a round's run is compared with
   the agent's work, not shipped.

   Lost: an issue number alone, under which the fixtures could not run; and
   an agent writing the task file, which the maintainer ruled out: "You
   shouldn't be involved in the workflow".

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_135``: "I
   approve both."

.. dec:: The issue workflow decides whether it changes the repository
   :id: DEC_ISSUE_WORKFLOW_DECIDES_TO_CHANGE
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_135
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall decide in a stage of its own after the reproduction whether it changes the repository.

   A ``decide`` stage, given the task, the understanding and what the
   experiment showed, answers ``CHANGE`` or ``NONE`` with why. ``NONE`` ends
   the run with the new status 8 and opens nothing; a defect not shown
   still ends it with status 3 before.

   Lost: deciding before the understanding, which knows nothing yet and
   would open pull requests for tasks already done; inside the plan, since
   the pull request is opened before the plan is written
   (``RULE_PULL_REQUEST_OPENED_FIRST``); and the reproduction's verdict
   alone, which says nothing of a feature or of a task the code already
   does.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_135``: "I
   approve both."

.. dec:: The issue workflow opens one draft pull request before it plans
   :id: DEC_ISSUE_WORKFLOW_OPENS_ITS_PULL_REQUEST
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_135
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall open one draft pull request for its issue before it plans a change of the repository.

   The maintainer's words of 2026-12-18: "then one PR is opened
   automatically and is used for the workflow run". The run makes the
   branch ``workflow/issue-N`` from its base with an empty opening commit,
   pushes it and opens the pull request as a draft saying ``Closes`` the
   issue. A run whose branch or open pull request for the issue exists ends
   with status 2 before any stage.

   Lost: opening at the end, when the plan could no longer be written in
   its need and for hours nothing would show; and a pull request for each
   run, under which two runs on one issue open two.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_135``: "I
   approve both."

.. dec:: The issue workflow pushes to its own pull request's branch and merges nothing
   :id: DEC_ISSUE_WORKFLOW_PUSHES_ONLY_ITS_BRANCH
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_135
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall push only to the branch of the pull request it opened and merge nothing.

   The maintainer's words of 2026-12-18: "also, that workflow may also push
   to the branch of the PRs, but may not merge".

.. dec:: The issue workflow writes its plan in its pull request's need
   :id: DEC_ISSUE_WORKFLOW_PLAN_IN_ITS_PULL_REQUEST
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_135
   :supported_by: EVD_PLAN_TEXT_STANDS_IN_A_NEED, EVD_PLAN_NEED_FAILED_THE_FORMAT_CHECK
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall write its plan into the need of its pull request where its profile names how.

   After the plan stage, the profile's ``PULL_REQUEST_NEED`` command records
   the pull request as a need with the plan's sheet as a literal block,
   committed and pushed. A lone ``*`` or backtick in the plan breaks
   nothing (``EVD_PLAN_TEXT_STANDS_IN_A_NEED``); the literal block keeps its
   lines apart. Agconflo's command indents the block two spaces with its
   tabs expanded, as ``ubc format`` writes one, since the formatter cannot
   run where the command does (``EVD_PLAN_NEED_FAILED_THE_FORMAT_CHECK``).

   Lost: the plan in the pull request's description alone, which no query
   reaches, as the maintainer ruled of plans on 2026-12-18.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_135``: "I
   approve both."

.. dec:: The issue workflow's decisions are decided in its pull request
   :id: DEC_ISSUE_WORKFLOW_DECISIONS_IN_ITS_PULL_REQUEST
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_135
   :supported_by: EVD_RUN_DECISION_NEEDS_A_PULL_REQUEST
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall record each decision it makes as proposed and decided in its pull request.

   The profile's ``DECIDED`` sentence, its ``@PULL_REQUEST@`` and
   ``@DATE@`` filled by the run, is given to every edit with the need nodes;
   the graph check refuses a decision without it.

   Lost: the need nodes adding the link themselves, which are composed
   before the pull request has a number, and would have the tool know
   Agconflo's metamodel.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_135``: "I
   approve both."

.. dec:: The issue workflow pushes three times
   :id: DEC_ISSUE_WORKFLOW_PUSHES_THREE_TIMES
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_135
   :supported_by: EVD_ONLY_MAIN_REQUIRES_SIGNATURES
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall push its opening commit, its plan and its finished work, each on top of the one before and rewriting none.

   The finished work is the run's commits squashed onto the plan's commit,
   not onto the base, so nothing pushed is rewritten. Then the pull
   request's title, the need's title with it, and its description come from
   the message stage, and it is marked ready. The commits are made and
   signed by GitHub as the workflow's app's
   (``DEC_WORKFLOW_RUN_COMMITS_AS_ITS_ACCOUNT``), since
   ``main`` refuses a pull request holding unsigned ones
   (``EVD_UNSIGNED_COMMITS_BLOCK_THE_MERGE``).

   Lost: pushing each edit's commit, unchecked states with a CI run each;
   and pushing only at the end, with nothing to see for hours.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_135``: "I
   approve both."

.. dec:: A pull request of a failed run stays a draft saying why
   :id: DEC_ISSUE_WORKFLOW_LEAVES_A_FAILED_DRAFT
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_135
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall leave a pull request it opened as a draft with a comment saying why when it ends without its work.

   The comment holds the run's result and the end of its journal; for
   status 7 it asks the maintainer about the requirement. Nothing more is
   pushed, and nothing is closed or deleted.

   Lost: closing it, which takes the plan and the reason out of the open
   list; and pushing the partial work, unchecked code one click from a
   merge.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_135``: "I
   approve both."

.. dec:: The issue workflow's logins are used by wired steps only
   :id: DEC_ISSUE_WORKFLOW_LOGINS_WIRED
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_135
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall push and reach the tracker only in wired steps on the host, with its app's token or the host's login.

   ``run.sh`` pushes and calls ``gh`` on the host; no container a step runs
   in gets a login, and no tool a model calls reaches one. The login is a
   token of the workflow's own app where the profile names one
   (``DEC_ISSUE_WORKFLOW_ACTS_AS_ITS_ACCOUNT``); the statement said "with
   the host's login" alone until the app was wired, the same day.

   Lost: tool nodes a model calls, through which a model could push or
   open anything at any time.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_135``: "I
   approve both."

.. dec:: The issue workflow pushes, opens its pull request and files issues as its own account
   :id: DEC_ISSUE_WORKFLOW_ACTS_AS_ITS_ACCOUNT
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_135
   :concerns: WORKFLOW_ISSUE, TOOL_GH
   :statement: The issue workflow shall push, open its pull request and file issues as the account it commits as, where its profile names one.

   With ``DEC_WORKFLOW_RUN_COMMITS_AS_ITS_ACCOUNT``, the app a run's
   commits are made as also pushes them, opens the run's pull request, reads
   the tracker and files what it finds
   (``EVD_APP_ACTS_ON_ITS_PULL_REQUEST``). The maintainer then reviews and
   can approve the run's pull request, which GitHub refuses for one's own,
   and nothing a run does on GitHub passes as the maintainer's.

   Lost: pushing and opening as the maintainer with the commits signed by
   the account, under which the pull request is the maintainer's own and
   two identities act for one run.

   Approved by the maintainer on 2026-12-18: "also yet to both".

.. dec:: The workflow's GitHub App's key is kept outside the repository
   :id: DEC_WORKFLOW_ACCOUNT_KEPT_OUTSIDE_THE_REPOSITORY
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_135
   :concerns: WORKFLOW_ISSUE, TOOL_GH
   :statement: The issue workflow shall read its GitHub App's ids and private key from a folder outside the repository that its profile names.

   ``~/.config/agconflo-workflow`` on the maintainer's machine, readable by
   the maintainer alone, holds the app's private key, ``app.pem``, and
   ``app.env`` with its client id and installation id; Agconflo's profile
   names it as ``ACCOUNT``, or ``$AGCONFLO_WORKFLOW_ACCOUNT`` where set.
   ``run.sh`` makes its tokens from them in wired steps only
   (``DEC_ISSUE_WORKFLOW_LOGINS_WIRED``,
   ``DEC_WORKFLOW_APP_TOKEN_FOR_EACH_CALL``).

   Lost: keeping them in the repository, which would publish them
   (``RULE_NO_SECRET_COMMITTED``); and the maintainer's own SSH agent and
   ``gh`` login, which act as the maintainer.

   Approved by the maintainer on 2026-12-18: "also yet to both".

.. dec:: The issue workflow makes a new token of its app for each call to GitHub
   :id: DEC_WORKFLOW_APP_TOKEN_FOR_EACH_CALL
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_135
   :supported_by: EVD_APP_COMMIT_THROUGH_THE_API_VERIFIED
   :concerns: WORKFLOW_ISSUE, TOOL_GH
   :statement: The issue workflow shall make a new installation token of its GitHub App for each call to GitHub, from a token of the app dated a minute back and expiring nine minutes after it is made.

   ``app-token.sh`` signs the app's token, a JWT, with the key by
   ``openssl``, its issuer the client id; GitHub refused one expiring 700 s
   ahead and took one expiring 540 s ahead. Issued 60 s back, it holds where
   the machine's clock runs a little ahead of GitHub's. GitHub answers it
   with an installation token valid an hour, which ``run.sh`` hands to
   ``gh`` as ``GH_TOKEN`` for one call. A run takes hours, so a token kept
   for it would expire; one made for each call never does, at one more
   request each. The JWT reaches ``curl`` on its standard input, not on its
   command line, which every user of the machine can read.

   Lost: one token kept and renewed before its hour ends, which ``run.sh``
   would hold and time across stages.

   Decided by the agent under the maintainer's word of 2026-12-18, "can you
   then do the rest on your own?", answered with "run.sh gets short-lived
   tokens from the key".

.. dec:: A plan names a changed requirement's reason as its last word, in capitals
   :id: DEC_ISSUE_WORKFLOW_REASON_AS_LAST_WORD
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_142
   :supported_by: EVD_WHOLE_RUN_ON_ISSUE_41
   :concerns: WORKFLOW_ISSUE
   :statement: The issue workflow shall have its plan end each requirement it changes with its reason as one word in capitals, PARENT, WRONG or NEITHER, and ask again where it does not.

   The ``list`` form checks the last word of each item where a step names
   the words it may be, and ``run.sh`` reads that word alone. Capitals,
   because the words stand in prose too: "wrong against its parent" holds
   both.

   Lost: matching the words anywhere in an item in any case, which reads
   "wrong against its parent" as WRONG and PARENT both; the last word in
   any case, which reads it as PARENT, the reason the model did not mean;
   and a step of its own for each requirement asking the reason with the
   ``choice`` form, which needs a loop the plan stage lacks and is the one
   workflow's to settle with the maintainer.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_142``,
   offered on its own ahead of the plan for Felix-Ruh/agconflo-issues#47:
   "yea I approve."

.. dec:: A step asks again for what its own code cannot use, and is sent back only for what another step judges
   :id: DEC_ASKED_AGAIN_INSIDE_OR_SENT_BACK
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_172
   :supersedes: DEC_RETRY_KEPT_INSIDE_THE_STEP
   :supported_by: EVD_RETRIES_WIRED_INTO_THE_WORKFLOW
   :statement: A model step shall ask again within its own activation where its script cannot use the answer, in a loop or out of one, as often as its workflow decides, and be sent back by a route only for what another step judges.

   The retry was kept inside a looped step because the engine refused one
   sent back in two ways. Since ``DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON``
   it takes that, so the place of a retry is decided by what a retry is, no
   longer by what the engine takes, and for a step outside a loop alike:

   - **An answer its script cannot read** concerns the step and its model
     alone. No other step learns of it, and a workflow's drawing shows none
     of it. Each try is in the record, as an exchange, and a resumed run is
     answered from there (``DEC_SCRIPT_REPLAYED_FROM_ITS_RECORD``), so a
     route would save nothing.
   - **What another step finds**, by running a tool, by a model's judgement
     or by asking a person, is news to the step. The drawing shows who
     judged, and the route hands on the history of tries.

   The next try is given the refused answer as the context the model's
   answer is, not as a copy of its text, so the record says of each byte of
   the prompt whether the model or the script wrote it.

   The alternatives lose:

   - **A router behind each model step.** A third more steps, and 15 of the
     one workflow's 37 documents refused as they were wired: a retry of a
     step that is not the first of its loop is a loop inside a loop, which
     has to be a workflow of its own, and a list is no longer taken part by
     part. Each retry would also count as a pass of the loop around it, one
     of its "3 tries".
   - **A route where the engine takes one**, at the first step of a loop:
     two ways to do one thing, told apart by where a step stands.
   - **A retry the engine makes**, declared on the node type. It would have
     to know every form an answer can have or call the script back to judge
     it, for what one loop in one shared module does.

   Decided on the maintainer's word of 2026-12-22, asked about the reason
   that no longer held: "pls analyze which decision here would be the optimal
   outcome, even if it's a bit more work, then decide for that and implement."

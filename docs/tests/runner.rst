=================================
Running from documents test cases
=================================

How each requirement in ``components/runner`` is to be checked, with three
feature-level cases where the claim is about separate processes. Results are
never written here: they are imported from the test runner.

A case's id is the path of the Rust test that implements it, uppercased. The
runner's cases live in ``agconflo-runner``'s modules ``project``,
``model_map``, ``keeper`` and ``runner``; the command line's in
``agconflo-cli``'s integration test file ``command``, which runs the real
binary. ``junit-to-needs`` already has an integration file ``cli``, and a
test's id carries no crate, so the command line's is named apart from it.

Every file a case writes is in a directory of its own, and every case reading
a manifest reads it from a directory other than the one the test runs in. A
model is answered by a stub on the loopback interface, as the scripted run's
own cases are, and no case reaches a provider. Every process a case starts
has the providers' key variables removed from its environment, and a case
that needs one set sets a value of its own
(``RULE_NO_PROVIDER_KEY_FROM_THE_ENVIRONMENT``).

Every failure mode listed in ``components/runner`` is named by the case that
catches it.

.. test_case:: A manifest gives what it names
   :id: TEST_PROJECT_READS_WHAT_IT_NAMES
   :verifies: CREQ_PROJECT_READS_THE_MANIFEST
   :test_kind: positive
   :coverage: full

   A manifest naming a workflow, two node type documents, a script for each
   of three node types, one type a person performs, a budget and all three
   limits, each under a name of its own. What is read gives the workflow's
   name and instances, every node type of both documents, each script under
   its own type with the path the manifest wrote as its document, the
   person's type as performed by a person and given no script, the budget,
   and the limits as written.

   Catches: a script given to the wrong node type or a person-performed type
   dropped; the budget or a limit misread.

.. test_case:: A manifest's paths are read from its own directory
   :id: TEST_PROJECT_PATHS_FROM_THE_MANIFEST
   :verifies: CREQ_PROJECT_READS_THE_MANIFEST
   :test_kind: positive
   :coverage: partial

   The same project in a directory two levels below the test's, one of its
   paths going up a level to a shared node type document, read by a path to
   the manifest from the test's own directory. Everything is read; the same
   manifest copied beside a workflow document of the same file name holding
   something else still reads its own.

   Catches: a path resolved against the working directory.

.. test_case:: A script's text is kept exactly
   :id: TEST_PROJECT_SCRIPTS_KEPT_EXACTLY
   :verifies: CREQ_PROJECT_READS_THE_MANIFEST
   :test_kind: property
   :coverage: partial

   For any text of ASCII and wider characters with LF, CRLF and lone CR line
   endings, a leading byte-order mark or none, written as a script's file, the
   script read is that text byte for byte.

   Catches: a script's text changed on the way.

.. test_case:: A manifest without limits gives the script host's defaults
   :id: TEST_PROJECT_LIMITS_DEFAULT_WHEN_ABSENT
   :verifies: CREQ_PROJECT_READS_THE_MANIFEST
   :test_kind: positive
   :coverage: partial

   A manifest with no ``limits`` table gives ``Limits::default()`` field for
   field; one naming a single limit gives that one and the defaults for the
   other two.

   Catches: absent limits read as zero.

.. test_case:: A file that is not there is refused by the path the manifest gives
   :id: TEST_PROJECT_MISSING_FILE_NAMED
   :verifies: CREQ_PROJECT_REFUSES_UNREADABLE
   :test_kind: error_path
   :coverage: partial

   A manifest that is not there, and manifests naming a workflow document, a
   node type document and a script that are not there, each refused as a file
   not found, naming the path as the manifest writes it, the manifest's own as
   given.

   Catches: a missing file reported without its path.

.. test_case:: A fault in a manifest or a file it names carries its place
   :id: TEST_PROJECT_FAULTS_CARRY_THEIR_PLACE
   :verifies: CREQ_PROJECT_REFUSES_UNREADABLE
   :test_kind: error_path
   :coverage: partial

   A manifest that is not TOML at line 3, column 5; a workflow document it
   names that is not TOML; a node type document with a context type the model
   refuses. Each is refused naming its own file and the line and column the
   fault is at, the documents' with the topology reader's own fault handed
   back unchanged.

   Catches: a fault without its place, or placed in the manifest when it is in
   a file the manifest names.

.. test_case:: A file that is not UTF-8 is refused
   :id: TEST_PROJECT_UNDECODABLE_FILE_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_UNREADABLE
   :test_kind: error_path
   :coverage: partial

   A manifest, a workflow document and a script each holding the byte 0xFF,
   each refused as not text, naming the file. Nothing panics.

   Catches: a file that is not UTF-8 read with its bytes replaced, or a panic
   on it.

.. test_case:: A key a manifest may not hold is refused at that key
   :id: TEST_PROJECT_UNKNOWN_KEY_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_UNKNOWN_KEYS
   :test_kind: error_path
   :coverage: full

   ``persns`` at the top of a manifest, and ``instruction`` under ``limits``,
   each refused as a key the manifest may not hold, naming the key and placed
   at it. A ``scripts`` table keyed by a node type name holding ``/``, ``:``
   and a space is read.

   Catches: a misspelt key passed over; only the top level checked.

.. test_case:: A manifest lacking what it must hold is refused at the key
   :id: TEST_PROJECT_MISSING_OR_MISTYPED_KEY_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_MISSING_KEYS
   :test_kind: error_path
   :coverage: full

   A manifest without ``workflow``, and ones with ``budget = "5"``,
   ``budget = -1``, ``types = "types.toml"`` and a script path given as a
   number. Each is refused naming the key; a missing one at line 1, column 1,
   a value of the wrong kind at the value. A manifest without ``budget``
   reads, with none.

   Catches: a missing budget given a default; a number written as a string,
   or negative, accepted; a list given as one string read as one path.

.. test_case:: Each role's calls reach the model, endpoint and key its mapping names
   :id: TEST_MODEL_MAP_ROLES_REACH_THEIR_MODELS
   :verifies: CREQ_MODEL_MAP_ROLE_TO_MODEL
   :test_kind: positive
   :coverage: full

   Two stubs on the loopback interface and a mapping of three roles: an
   ``openai::`` model at the first stub's endpoint with a key from a variable
   the test sets, an ``anthropic::`` model at the second's with no variable,
   and an ``openai::`` model at the second's with another variable. A call to
   each role reaches the stub its endpoint names, on the path its adapter
   uses, with the model's name without its namespace, and with a key as long
   as its variable's value, or an empty one.

   Catches: the namespace taken off before the name is handed over; an
   endpoint ignored, or one role's endpoint used for another's calls.

.. test_case:: A provider's default variable is never sent
   :id: TEST_MODEL_MAP_DEFAULT_KEY_NEVER_SENT
   :verifies: CREQ_MODEL_MAP_ROLE_TO_MODEL
   :test_kind: error_path
   :coverage: partial

   The test runs itself again as a child process whose environment has
   ``ANTHROPIC_API_KEY`` and ``OPENAI_API_KEY`` set to values of the test's own,
   of different lengths - a test cannot set its own environment, since
   ``unsafe`` is forbidden here - and the child maps an ``anthropic::`` and an
   ``openai::`` role naming no variable to a stub. Each call reaches the stub
   with an empty key.

   Catches: a default variable's key sent.

.. test_case:: A model named without a provider is refused
   :id: TEST_MODEL_MAP_UNNAMESPACED_REFUSED
   :verifies: CREQ_MODEL_MAP_REFUSES_UNNAMESPACED
   :test_kind: error_path
   :coverage: full

   Mappings naming ``claude-sonnet``, ``gpt-probe``, ``cluade-probe``,
   ``opnai::probe`` and ``::probe``, each refused naming the role and placed
   at the model; the same mapping with ``anthropic::claude-sonnet`` is read.
   A mapping whose first role is sound and whose last is refused is refused
   whole, before any call.

   Catches: a name ``genai`` recognises by its prefix accepted; a misspelt
   namespace accepted; one role refused only when a script first calls it.

.. test_case:: A key variable that is not set is refused when the mapping is read
   :id: TEST_MODEL_MAP_UNSET_VARIABLE_REFUSED
   :verifies: CREQ_MODEL_MAP_REFUSES_UNSET_VARIABLE
   :test_kind: error_path
   :coverage: full

   The environment is the one the model map is given to look variables up
   in. A mapping naming a variable it does not have is refused naming the
   variable and placed at it, and the stub it names receives nothing. A
   variable set to the empty string is read, and its role sent an empty key.

   Catches: the variable left to ``genai``; a variable set to nothing taken as
   unset.

.. test_case:: A model mapping that cannot be read is refused where the fault is
   :id: TEST_MODEL_MAP_UNREADABLE_REFUSED
   :verifies: CREQ_MODEL_MAP_REFUSES_UNREADABLE
   :test_kind: error_path
   :coverage: full

   A mapping that is not TOML, one without ``roles``, one with ``key_evn``, one
   with ``timeout`` at the top, and ones giving a role as a number and as a
   list. Each is refused naming the file, the key where there is one, and its
   line and column.

   Catches: a misspelt ``key_env`` passed over; a role given as a number or a
   list read as a model.

.. test_case:: Each record handed over replaces the one before it whole
   :id: TEST_KEEPER_RECORD_REPLACED_WHOLE
   :verifies: CREQ_KEEPER_REPLACES_WHOLE
   :test_kind: property
   :coverage: full

   For any sequence of texts with LF and CRLF line endings, each handed to a
   keeper in turn, the record file holds exactly the last one handed over
   after each, and the directory holds nothing but the record file and its
   lock file once the keeper is let go.

   Catches: the text changed on the way; the new file written elsewhere; a
   temporary file left behind. Written in place is caught by
   ``TEST_KEEPER_UNKEPT_RECORD_TOLD``, where a failed write leaves the record
   before it whole.

.. test_case:: A new run is refused a record file that already exists
   :id: TEST_KEEPER_EXISTING_FILE_REFUSED
   :verifies: CREQ_KEEPER_REFUSES_EXISTING
   :test_kind: error_path
   :coverage: full

   A record file holding a record, and an empty one, each given to a new run's
   keeper: refused as existing, naming the file, and the file afterwards is
   the same bytes, with the same modification time, as before.

   Catches: checked after the first record is written; the file truncated on
   opening; an empty file taken as no file.

.. test_case:: A record file held for a run is refused to another
   :id: TEST_KEEPER_HELD_FILE_REFUSED
   :verifies: CREQ_KEEPER_ONE_HOLDER
   :test_kind: error_path
   :coverage: partial

   A keeper holds a record file. A second keeper for the same file, for a
   resume, is refused as held, naming the lock file, having read nothing; the
   first keeper then hands over a record, which the file holds. Once the first
   is let go a third takes the file. Sixteen threads released together to take
   one free file succeed once.

   Catches: checked and then taken; taken after the record is read; a refused
   run deleting the lock file the holder has locked.

.. test_case:: A record let go is free though a copy of its lock file is open
   :id: TEST_KEEPER_LET_GO_BESIDE_A_COPY_OF_ITS_LOCK
   :verifies: CREQ_KEEPER_ONE_HOLDER
   :test_kind: error_path
   :coverage: partial

   A keeper's lock file is copied as a starting child process gets it, and
   another keeper is refused the record. The first is let go, by releasing it
   and in a second round by dropping it, the copy still open: the record is
   free at once, for a resume and for a request to pause, which finds no run.
   With a copy closed and the keeper still there, it stays refused.

   Catches: a record let go and still refused.

.. test_case:: A killed holder's lock is released
   :id: TEST_KEEPER_KILLED_HOLDER_RELEASES
   :verifies: CREQ_KEEPER_ONE_HOLDER
   :test_kind: error_path
   :coverage: partial

   A child process - the test binary itself, asked to hold a record file -
   takes it and says so. A keeper in the test is refused it. The child is
   killed, and a keeper then takes the file at once. Run on Linux in
   continuous integration as well, where it measures what
   ``EVD_FILE_LOCK_DIES_WITH_ITS_PROCESS`` measured on Windows only.

   Catches: a killed holder's lock outliving it.

.. test_case:: A record file behind the run is reported with which record it holds
   :id: TEST_KEEPER_UNKEPT_RECORD_TOLD
   :verifies: CREQ_KEEPER_TELLS_WHICH_IS_KEPT
   :test_kind: error_path
   :coverage: full

   Four records handed to a keeper, the third and fourth while the path of its
   temporary file is taken by a directory, so that each write fails on every
   system. Let go, it reports that the file holds the second record of four,
   and the file holds the second's text. A keeper resumed from that file is
   handed a record while the directory is there and another once it is gone;
   let go, it reports nothing, and the file holds the last. No record's handing
   over panics.

   Catches: every failure forgotten; a failure reported after the file caught
   up; the run stopped at the first failure.

.. test_case:: A run is started from its documents and completes
   :id: TEST_RUNNER_RUNS_TO_COMPLETION
   :verifies: CREQ_RUNNER_STARTS
   :test_kind: positive
   :coverage: full

   A project of three script nodes in a chain, one of them calling a model
   answered by a stub, started with an argument. The run completes with the
   rendering the scripts and the model make of the argument, and the record
   file holds the record handed over last, taken after each record by a
   keeper watching it: one per output and per answer, none held back to the
   end. The same run asked for again with that record file is refused as
   existing, and the stub has been asked nothing more.

   Catches: records collected and written at the end; arguments made from
   another identifier source than the run's; the record file taken after the
   run starts.

.. test_case:: An argument given as text is a context of its parameter's type
   :id: TEST_RUNNER_ARGUMENTS_KEPT_EXACTLY
   :verifies: CREQ_RUNNER_ARGUMENTS_AS_TEXT
   :test_kind: property
   :coverage: full

   For any text with LF and CRLF line endings, and leading and trailing
   spaces, given as arguments for two parameters of the first instance, each
   of its own type, that node's script
   returns what it was given, and the run completes with the rendering of
   exactly that text and with each input's declared type.

   Catches: the text trimmed; every argument given one type.

.. test_case:: An argument for no declared parameter is refused before the run
   :id: TEST_RUNNER_UNKNOWN_ARGUMENT_REFUSED
   :verifies: CREQ_RUNNER_REFUSES_UNKNOWN_ARGUMENT
   :test_kind: error_path
   :coverage: full

   Arguments for an instance the workflow does not have, and for a parameter
   the instance does not declare. Each is refused naming the instance and the
   parameter as given, no script runs, and no record file is made. The
   control: an argument for a parameter the instance declares and a binding
   fills is made a context, and the question is left to the run, which
   refuses it as no parameter of the workflow's.

   Catches: the argument dropped; a made-up type given; the run's question
   answered by the runner.

.. test_case:: An argument is taken for whichever instance declares its parameter
   :id: TEST_RUNNER_ARGUMENT_FOR_ANY_INSTANCE_TAKEN
   :verifies: CREQ_RUNNER_ARGUMENTS_AS_TEXT
   :test_kind: positive
   :coverage: partial

   A workflow whose first and middle instances each leave their parameter to
   the run, neither marked in any way: given text for both, the run completes
   with the middle instance's text carried through the last.

   Catches: text taken only for an instance marked as an entry, or only for
   the first instance of the workflow.

.. test_case:: An interrupted run is resumed from its file
   :id: TEST_RUNNER_RESUMES_AN_INTERRUPTED_RUN
   :verifies: CREQ_RUNNER_RESUMES
   :test_kind: positive
   :coverage: full

   A run whose second step calls a model answered by a stub that never
   answers is dropped once the record file holds the record after the first
   output. Resumed from that file against a stub that answers, it completes,
   and the file holds the last record of the resumed run; a second keeper
   tried while the resume awaits the stub is refused.

   Catches: the record read before the file is held; records after the resume
   kept elsewhere, or not at all.

.. test_case:: A person's text answers the step the file's record awaits
   :id: TEST_RUNNER_ANSWERS_THE_AWAITED_STEP
   :verifies: CREQ_RUNNER_ANSWERS
   :test_kind: positive
   :coverage: full

   A run with a person's step between two scripts stops awaiting it; the file
   holds the record handed over last. Text with a trailing newline and a CRLF
   is given for that instance: the run completes with the text in its result
   exactly, the file holds the record after the answer, and answering the
   same file again is refused as an answer for a step the run does not await.

   Catches: the text changed on the way; the file not replaced after a taken
   answer.

.. test_case:: An answer for a step the record does not await leaves the file
   :id: TEST_RUNNER_ANSWER_ELSEWHERE_LEAVES_THE_FILE
   :verifies: CREQ_RUNNER_ANSWERS
   :test_kind: error_path
   :coverage: partial

   The awaiting record above, answered for another instance. Refused as the
   scripted run refuses it, no script runs, and the file is the same bytes as
   before; a keeper then takes the file at once.

   Catches: the file written after a refused answer.

.. test_case:: A check hands back what would refuse a run and runs nothing
   :id: TEST_RUNNER_CHECK_RUNS_NOTHING
   :verifies: CREQ_RUNNER_CHECKS
   :test_kind: positive
   :coverage: full

   A sound project whose scripts each loop forever, under an instruction limit
   too large to stop them, is checked and nothing is found: a check that ran
   one would not return before the test runner kills the test at 20 s. A
   project with two wiring defects and a script that does not compile hands
   back both defects and the script's fault; a model mapping naming an unset
   variable hands back that. No record file is made.

   Catches: a script run to see whether it compiles; only the first fault
   handed back; a key variable left unchecked.

.. test_case:: A refused start takes nothing
   :id: TEST_RUNNER_REFUSED_START_TAKES_NOTHING
   :verifies: CREQ_RUNNER_REFUSED_START_TAKES_NOTHING
   :test_kind: error_path
   :coverage: full

   A run asked for with an unreadable manifest, and one with an unreadable
   model mapping, each refused as the reader refused it. Neither record file
   nor lock file exists afterwards, and the same run asked for once the
   manifest is mended starts.

   Catches: the record file taken first; a lock left held.

.. test_case:: A check finds a loop nothing starts, running nothing
   :id: TEST_RUNNER_CHECK_FINDS_UNSTARTED_LOOP
   :verifies: CREQ_RUNNER_CHECKS
   :test_kind: error_path
   :coverage: partial

   A project whose two instances read each other, no binding declaring a
   first context: the check hands back that one cycle, naming both
   instances. The control: the loop's binding declaring its first context,
   nothing is found. No record file is made.

   Catches: a loop nothing starts found only when a run of it is under way
   (``EVD_LOOP_FIRST_CONTEXT_UNCHECKED``).

.. test_case:: How a run stopped is handed back unchanged
   :id: TEST_RUNNER_ENDINGS_HANDED_BACK
   :verifies: CREQ_RUNNER_HANDS_BACK_HOW
   :test_kind: positive
   :coverage: full

   Runs that complete, await a person, fail at a script raising an error, run
   out of budget, their mapping giving a role no price, and end quiescent, a
   router naming nothing, are each handed
   back as the ending or the step the scripted run gave, the failure with its
   instance and its message.
   A run that completes while its record file cannot be written is handed back
   completed, with which record the file holds.

   Catches: a failure turned into text; the record keeper's report dropped
   when the run completed.

.. test_case:: The commands reach the runner
   :id: TEST_COMMAND_COMMANDS_REACH_THE_RUNNER
   :verifies: CREQ_COMMAND_READS_THE_COMMAND
   :test_kind: positive
   :coverage: full

   The binary run with ``check`` on a project, then ``run`` with an argument
   given with ``--arg`` and another with ``--arg-file``, which stops awaiting a
   person, then ``answer`` with ``--text-file`` holding text with spaces and a
   CRLF, which completes. Each argument and the answer reach the result
   exactly, and ``resume`` on the completed run's file hands back the ending
   again.

   Catches: an argument's instance and parameter swapped, or the text split at
   a space; a text file's contents trimmed.

.. test_case:: A run is resumed after its process is killed
   :id: TEST_COMMAND_RESUMED_AFTER_A_KILL
   :verifies: FEAT_RUNNER_RESUMES_FROM_THE_FILE
   :test_kind: positive
   :coverage: partial

   The binary started with ``run`` on a project whose first step calls a
   model at a stub that counts its requests and whose second calls one at a
   stub that never answers, killed once the record file holds the record after
   the first step. ``resume`` on that file, with the second role mapped to a
   stub that answers, exits 0 with the result, and the counting stub was asked
   once in all.

.. test_case:: A record file held by a running process is refused to another
   :id: TEST_COMMAND_HELD_RECORD_REFUSED
   :verifies: FEAT_RUNNER_ONE_RUN_PER_FILE
   :test_kind: error_path
   :coverage: partial

   While one ``run`` of the binary waits on a stub that never answers, a
   second process's ``resume`` of the same file exits 4 naming the lock file,
   and the record file is unchanged by it.

.. test_case:: A person answers in a process of their own
   :id: TEST_COMMAND_ANSWERED_IN_A_NEW_PROCESS
   :verifies: FEAT_RUNNER_TAKES_THE_ANSWER
   :test_kind: positive
   :coverage: partial

   ``run`` exits 3 with the awaited step printed, and the process has ended.
   ``answer`` in a new process, given only the manifest, the record file and
   the text, exits 0 with a result holding the text.

.. test_case:: Each way a run stops exits with its own status
   :id: TEST_COMMAND_EXIT_STATUS_PER_ENDING
   :verifies: CREQ_COMMAND_EXIT_STATUS
   :test_kind: positive
   :coverage: full

   Projects whose runs complete, await a person, are refused, fail at a
   script, run out of budget under a mapping giving a role no price, end
   quiescent after a router names nothing, and
   complete without their record kept exit 0, 3, 4, 5, 6, 7 and 8, all
   different, and a misread command line exits 2. No status is 101.

   Catches: two ways sharing a status; a completed run whose record was not
   kept exiting 0; a panic's 101.

.. test_case:: A run whose models all have a price is held to no budget
   :id: TEST_RUNNER_PRICED_RUN_NOT_COUNTED
   :verifies: CREQ_RUNNER_BUDGET_ONLY_UNPRICED, FEAT_PRICED_RUN_NOT_COUNTED
   :test_kind: positive
   :coverage: full

   A run of three activations under a budget of one completes with no
   mapping and with a mapping priced at nothing, its record holding no
   budget; under a mapping giving a role no price, the same run stops at its
   budget of one. A run calling a paid role with a spending limit completes
   past its budget of one, its record holding none; with two paid calls of two
   each on a limit of one, it goes past its budget and is stopped at the
   second call by its spending limit. A manifest giving no budget, run with
   no mapping, completes.

   Catches: the budget kept for a mapping that prices every role; no budget
   for a run without a mapping; a role without a price treated as free.

.. test_case:: A workflow without a budget is refused where a role's model has no price
   :id: TEST_RUNNER_UNBUDGETED_REFUSED
   :verifies: CREQ_RUNNER_REFUSES_UNBUDGETED, FEAT_UNPRICED_RUN_NEEDS_A_BUDGET
   :test_kind: error_path
   :coverage: full

   A manifest giving no budget, under a mapping whose one role's model has
   no price: the start is refused as missing a budget, naming the manifest,
   the role and the model in a sentence that says what to give, and the
   record file is not made; a
   check finds the same and nothing else. Under a mapping priced at nothing,
   the check finds nothing and the run completes. An invoked workflow giving
   no budget, where the run's own gives one, is refused the same before
   anything runs, naming the invoked manifest, and a check finds it.

   Catches: a default budget given; a run with no budget under an unpriced
   role; only the run's own workflow asked; found by a run and not by a
   check.

.. test_case:: A result or an awaited step is all that goes to standard output
   :id: TEST_COMMAND_RESULT_ON_STANDARD_OUTPUT
   :verifies: CREQ_COMMAND_RESULT_ON_STDOUT
   :test_kind: positive
   :coverage: full

   A completed run whose result has no final newline prints exactly its
   rendering to standard output. An awaiting run prints the instance, the
   type it produces and each input's parameter and rendering, and nothing
   else. A run given a model mapping and a budget prints nothing more on
   standard output than the result.

   Catches: a newline or a label added to the result; progress or warnings on
   standard output.

.. test_case:: A refusal or failure is named on standard error and nothing is printed to standard output
   :id: TEST_COMMAND_FAILURE_ON_STANDARD_ERROR
   :verifies: CREQ_COMMAND_FAILURE_ON_STDERR
   :test_kind: error_path
   :coverage: full

   A manifest with a fault at line 3, column 5, a run whose second node's
   script raises an error after the first produced its output, and a run given
   nothing for its first node's parameter. Standard output is empty for all
   three; standard error names the manifest's file, line and column for the
   first, the failing instance and its message for the second, and the
   instance and parameter for the third.

   Catches: a refusal printed without where it is; a refusal at the run's
   start printed as a count; a node's failure printed without which node; part
   of a result printed before the failure.

.. test_case:: A record not kept is named on standard error beside the result
   :id: TEST_COMMAND_UNKEPT_RECORD_TOLD
   :verifies: CREQ_COMMAND_UNKEPT_RECORD_TOLD
   :test_kind: error_path
   :coverage: full

   A run that completes while its temporary record file's path is taken by a
   directory prints its result to standard output, says on standard error
   which record the file holds, and exits 8.

   Catches: said only when the run failed.

.. test_case:: A command whose messages nobody reads ends as when they are read
   :id: TEST_COMMAND_UNREAD_MESSAGES_KEEP_THE_STATUS
   :verifies: CREQ_COMMAND_GOES_ON_WITHOUT_STANDARD_ERROR, CREQ_COMMAND_EXIT_STATUS
   :test_kind: error_path
   :coverage: partial

   Seven runs stopping each its own way, completed at a named ending or with
   status 3 to 8, a refused ``pause``, and a ``check --structure`` that passes
   and one that finds a fault. Each is run with its standard error read, where
   it says something, the control; then with that pipe's reader gone, where
   status and standard output are the same; then with both streams one pipe
   nobody reads, where the status is.

   Catches: a panic's 101; the result lost with the message told before it.

.. test_case:: What cannot be read as a command exits 2 and makes nothing
   :id: TEST_COMMAND_MISUSE_EXITS_2
   :verifies: CREQ_COMMAND_MISUSE
   :test_kind: error_path
   :coverage: full

   No command, an unknown command, ``run`` without ``--record``, ``answer``
   without ``--instance``, ``--arg`` with one value, and an unknown flag. Each
   exits 2 with the usage on standard error and nothing on standard output,
   and the directory it ran in is left empty.

   Catches: a missing record file taken as a default path; a file created
   before the command line is read.

.. test_case:: check --structure prints a workflow and the one it invokes, labels and all
   :id: TEST_COMMAND_STRUCTURE_PRINTED
   :verifies: CREQ_COMMAND_PRINTS_STRUCTURE
   :test_kind: positive
   :coverage: partial

   A workflow of a script, an instance invoking a workflow of a script and
   a person's step, and a script, its first instance and the binding into
   the invoked workflow labelled: ``check --structure`` exits 0, says on
   standard error that nothing would refuse a run, and prints JSON naming
   the manifest as given, each instance with its kind and label, the
   labelled binding with its source, which instance of the invoked workflow
   the parameter fills, and the invoked workflow by its file from the top
   manifest's folder, with its script and its person's step.

   Catches: a kind told wrong, a label not printed, an invoked workflow
   named by an absolute path or left out.

.. test_case:: The structure of a workflow invoking itself ends
   :id: TEST_COMMAND_STRUCTURE_OF_A_WORKFLOW_INVOKING_ITSELF_ENDS
   :verifies: CREQ_COMMAND_PRINTS_STRUCTURE
   :test_kind: error_path
   :coverage: partial

   A manifest whose workflows table names the manifest itself, which
   ``check`` lets pass: ``check --structure`` exits 0 and prints the
   invoked workflow as its manifest, its name and ``again``, not its
   instances.

   Catches: a printout following the workflow into itself until the stack
   runs out.

.. test_case:: check --structure prints nothing where check refuses
   :id: TEST_COMMAND_STRUCTURE_NOT_PRINTED_WHERE_CHECK_REFUSES
   :verifies: CREQ_COMMAND_STRUCTURE_ONLY_WHERE_CHECKED
   :test_kind: error_path
   :coverage: full

   An invoked workflow binding an instance that is not there: ``check
   --structure`` exits 4, names the missing instance on standard error,
   prints nothing on standard output and does not say that nothing would
   refuse a run.

   Catches: the structure of a workflow no run would follow printed, which
   a check comparing it with a requirement would pass on.

.. test_case:: Sections are checked and printed, in the workflow invoked as in the first
   :id: TEST_COMMAND_SECTIONS_CHECKED_AND_PRINTED
   :verifies: CREQ_COMMAND_PRINTS_SECTIONS
   :test_kind: positive
   :coverage: full

   A workflow with a titled and labelled section and a section within it,
   two of its three instances placed, invoking a workflow with a section of
   its own: ``check --structure`` exits 0 and prints each workflow's
   sections with their titles, holding sections and labels, and each
   instance's section, none for the instance placed in none.

   Catches: sections left out of the printout, an instance's section
   printed wrong, or an invoked workflow's sections left out.

.. test_case:: check refuses faulty sections, naming the workflow invoked
   :id: TEST_COMMAND_FAULTY_SECTIONS_REFUSED_BY_CHECK
   :verifies: CREQ_RUNNER_CHECKS_SECTIONS
   :test_kind: error_path
   :coverage: full

   An invoked workflow with an instance in a section not declared and a
   section holding nothing: ``check --structure`` exits 4, prints nothing
   on standard output, and names both faults in that workflow. A section's
   table with a misspelt key refuses the document, naming the key.

   Catches: an invoked workflow's sections not checked, and a misspelt key
   of a section read as nothing.

.. test_case:: An order is run, printed and refused through the command line
   :id: TEST_COMMAND_ORDERS_RUN_CHECKED_AND_PRINTED
   :verifies: CREQ_COMMAND_PRINTS_STRUCTURE, CREQ_SCHEDULER_WAITS_FOR_ORDERS, CREQ_VALIDATOR_ORDER_RESOLVES
   :test_kind: error_path
   :coverage: partial

   ``b``, written before ``a``, comes after it, the order labelled:
   ``agconflo run`` exits 0 with the joined result and records ``first``,
   ``a``, ``b``, ``third``, where without the order it records ``b``
   before ``a``; ``check --structure`` prints ``b``'s order with its label
   and none for ``a``. Ordered after ``gone``, ``check`` exits 4 naming it
   and printing nothing, and ``run`` exits 4 writing no record.

   Catches: the engine's parts each right and the binary running the
   document's order; orders left out of the printout or their labels lost;
   an order naming nothing let through to a run that ends without its
   output.

.. test_case:: check --structure prints each tool with its secrets and network
   :id: TEST_COMMAND_TOOLS_PRINTED_WITH_THEIR_SECRETS
   :verifies: CREQ_COMMAND_PRINTS_STRUCTURE
   :test_kind: positive
   :coverage: partial

   A script, a ``read`` tool naming nothing, and a ``run`` tool in a
   container of its own naming the secret ``key`` and the network, both
   granted: ``check --structure`` exits 0 and prints the run tool's
   instance with ``tool`` holding ``secrets = ["key"]`` and ``network =
   true``, the read tool's with no secret and ``false``, and the script's
   with no ``tool``.

   Catches: a tool's secrets or network left out of the printout, which
   would let a step holding a key pass for one holding none.

.. test_case:: check --structure prints each instance's script and its node type's globals
   :id: TEST_COMMAND_SCRIPTS_AND_GLOBALS_PRINTED
   :verifies: CREQ_COMMAND_PRINTS_STRUCTURE
   :test_kind: positive
   :coverage: partial

   A script in ``steps/`` whose node type reads the globals
   ``rules_implement`` and ``issue``, a person's step and a module in
   ``lib/``: ``check --structure`` exits 0 and prints the script's instance
   with ``script = "steps/begin.lua"`` and both globals in their order, the
   person's with no script and no globals, and the workflow with the module
   ``ask`` and its file ``lib/ask.lua``.

   Catches: a script's file, a node type's globals or a workflow's modules
   left out of the printout, which a check of each step's questions and
   rules reads.

.. test_case:: A run asked to pause stops between two steps and comes to the same
   :id: TEST_SCRIPTED_PAUSES_BETWEEN_TWO_STEPS
   :verifies: CREQ_HOST_STOPS_BEFORE_A_STEP
   :test_kind: positive
   :coverage: partial

   Three steps that each ask a model, the pause asked for from the first answer
   on, which is handed over in the midst of a step. It pauses before the second
   and the third, and resumed each time comes to what an uninterrupted run does
   with three requests in all.

.. test_case:: A run asked to pause at its start performs nothing
   :id: TEST_SCRIPTED_ASKED_AT_THE_START_BEGINS_NOTHING
   :verifies: CREQ_HOST_STOPS_BEFORE_A_STEP
   :test_kind: positive
   :coverage: partial

   Scripts that fail if they run at all, and a pause asked for on the first
   record: the first step is handed back.

.. test_case:: A step begun is finished before a pause, also once it is resumed
   :id: TEST_SCRIPTED_BEGUN_STEP_FINISHED_BEFORE_A_PAUSE
   :verifies: CREQ_HOST_STOPS_BEFORE_A_STEP
   :test_kind: positive
   :coverage: partial

   Resumed from each record of the midst of a step, after a model's answer and
   after the call it made, and asked to pause at once, the run finishes the
   step.

   Catches: a run that never gets past the step it was interrupted in.

.. test_case:: A person's step is awaited though a pause is asked for
   :id: TEST_SCRIPTED_PERSON_STEP_AWAITED_THOUGH_ASKED_TO_PAUSE
   :verifies: CREQ_HOST_STOPS_BEFORE_A_STEP
   :test_kind: positive
   :coverage: partial

   The next step is a person's: the run awaits it rather than being paused, so
   its caller is told to answer it.

.. test_case:: One request pauses a run at whatever depth it is
   :id: TEST_RUNNER_PAUSES_AT_EVERY_DEPTH
   :verifies: CREQ_RUNNER_PAUSES_BETWEEN_STEPS
   :test_kind: positive
   :coverage: full

   A tool's step, a workflow of two tools' steps, a script's step. The pause is
   asked for while the first, the second and the third tool's step is performed,
   by the stand-in for the container engine: no step follows it, the step paused
   before is named with its path, the request is gone, and the run resumed
   performs the steps left and no other and comes to the same.

.. test_case:: A pause waits for every call of the step in progress
   :id: TEST_RUNNER_PAUSE_WAITS_FOR_EVERY_CALL_OF_A_STEP
   :verifies: CREQ_RUNNER_PAUSES_BETWEEN_STEPS
   :test_kind: positive
   :coverage: partial

   A model calls a tool twice in one step, and the pause is asked for while the
   first call is performed. The second is performed too and the model's last
   answer taken; the run pauses before the next step, and resumed asks the model
   nothing twice.

.. test_case:: A request left by an earlier run pauses no later one
   :id: TEST_RUNNER_REQUEST_OF_AN_EARLIER_RUN_HEEDED_BY_NONE
   :verifies: CREQ_RUNNER_HEEDS_NO_OLD_PAUSE
   :test_kind: error_path
   :coverage: full

   The file is there before a start and before a resume. Both run to their end,
   and the file is gone.

.. test_case:: A pause of a run that is not in progress is refused
   :id: TEST_KEEPER_PAUSE_ASKED_ONLY_OF_A_RUN_GOING_ON
   :verifies: CREQ_KEEPER_ASKS_THE_HOLDER_TO_PAUSE
   :test_kind: error_path
   :coverage: full

   Refused for a record that is not there, with no lock file left beside it, and
   for one nobody holds, with no request left; made while a run holds it.

.. test_case:: A pause of an invoked run is asked of the run started
   :id: TEST_KEEPER_PAUSE_OF_AN_INVOKED_RUN_ASKED_OF_THE_RUN_STARTED
   :verifies: CREQ_KEEPER_ASKS_THE_HOLDER_TO_PAUSE
   :test_kind: positive
   :coverage: partial

   Asked with the record of a run invoked, and of one invoked by that, the
   request stands beside the record of the run a person started, where every run
   of the tree looks, and nowhere else.

   Catches: a pause said to be asked for that no run ever sees.

.. test_case:: A run is paused and resumed from the command line
   :id: TEST_COMMAND_PAUSED_AND_RESUMED
   :verifies: CREQ_COMMAND_ASKS_A_RUN_TO_PAUSE, CREQ_COMMAND_TELLS_WHERE_IT_PAUSED
   :test_kind: positive
   :coverage: full

   A run waits for its second step's model. ``agconflo pause`` says so and exits
   0 while the run goes on; the model answers, and the run exits 9 naming the
   third step, whose model was never asked. Resumed it completes, each model
   asked once. A run that is over, and one that never was, exit 4.

.. test_case:: An activation let go is spent and its instance offered another
   :id: TEST_RUN_LET_GO_OFFERS_ANOTHER_ACTIVATION
   :verifies: CREQ_RUN_LETS_AN_ACTIVATION_GO
   :test_kind: positive
   :coverage: partial

   Refused with nothing in progress, and for a step that was answered nothing,
   which is offered as it was. Let go after an exchange, its instance is offered
   another given the same contexts, numbered one more, with none of the first's
   exchanges; the first's answer cannot be an output's identifier; and let go
   once more, a run held to three activations ends over its budget.

.. test_case:: A step let go in the midst of a call goes whole
   :id: TEST_RUN_LET_GO_BENEATH_A_CALL
   :verifies: CREQ_RUN_LETS_AN_ACTIVATION_GO
   :test_kind: positive
   :coverage: partial

   A model's second call is being performed when the step is let go. The next
   activation is the step's own, and its first call, of the same identifier as
   the first one's, is given what it made itself. A call a script made, with no
   exchange beside it, is enough to let go.

   Catches: what a call of the activation let go gave taken for the next one's.

.. test_case:: However a step is let go, its record says so and resumes alike
   :id: TEST_RECORD_LET_GO_RECORDED_AND_RESUMED
   :verifies: CREQ_RECORD_HOLDS_ACTIVATIONS_LET_GO, CREQ_RUN_LETS_AN_ACTIVATION_GO
   :test_kind: positive
   :coverage: partial

   For any one to four activations of a step, each of any exchanges with and
   without a call and let go with and without one in progress: the record names
   each let go by its number, holds the tokens of every exchange, and resumed
   from any state is written again as the same text, the step offered with the
   exchanges and calls of its last activation alone.

.. test_case:: A record letting go another activation than the one in progress is refused
   :id: TEST_RECORD_LET_GO_OTHERWISE_REFUSED
   :verifies: CREQ_RECORD_HOLDS_ACTIVATIONS_LET_GO
   :test_kind: error_path
   :coverage: partial

   Of another number, of an activation that was answered nothing, of another
   instance, and without the call that is in progress, each refused as diverged;
   a number that is none, and a key beside it that does not belong there, with
   their place; more let go than the record says was spent; and a record of the
   version before by its version.

.. test_case:: A step begun anew is asked as it first was, with its limit anew
   :id: TEST_SCRIPTED_STEP_BEGUN_ANEW_ASKS_AGAIN
   :verifies: CREQ_HOST_BEGINS_A_STEP_ANEW, CREQ_RECORD_HOLDS_ACTIVATIONS_LET_GO
   :test_kind: positive
   :coverage: partial

   A script given two requests fails over two answers. Resumed as recorded it
   fails so again with no request; begun anew it sends its first request again,
   word for word, and has two. The first record handed over holds the activation
   let go behind its two exchanges, and resumed from each record after it the
   step asks for no answer the record holds.

.. test_case:: A step is not begun anew where it was answered nothing or the budget allows no other
   :id: TEST_SCRIPTED_NOTHING_BEGUN_ANEW
   :verifies: CREQ_HOST_BEGINS_A_STEP_ANEW
   :test_kind: error_path
   :coverage: partial

   From a record whose step holds nothing, that is said; from one of a run at
   its budget, the run ends over it; from a text that is no record, the refusal
   is a resume's. Each time no request is made and no record handed over.

.. test_case:: The failures another answer may help are told from the others
   :id: TEST_SCRIPTED_FAILURES_OTHER_ANSWERS_HELP_TOLD_APART
   :verifies: CREQ_HOST_TELLS_WHAT_ANSWERS_HELP
   :test_kind: positive
   :coverage: full

   Each failure of a script and of a model call, once.

.. test_case:: A failed step is begun anew at whatever depth it is, once for each resume
   :id: TEST_RUNNER_FAILED_STEP_BEGUN_ANEW_AT_EVERY_DEPTH
   :verifies: CREQ_RUNNER_BEGINS_ANEW, CREQ_HOST_BEGINS_A_STEP_ANEW
   :test_kind: positive
   :coverage: partial

   A step of the run started, of a workflow it invokes, and of one that one
   invokes, fails over two answers. A resume fails so with no request and leaves
   every record as it was. Told to begin the step anew, a resume asks its model
   as it was first asked, twice, and failing over those too stops; the next one
   finds a usable answer and the run ends. The innermost record alone holds the
   two let go, no step before it is performed again, and the two count as spent
   in that run and in each above it.

.. test_case:: What the answers let go cost counts toward the spending limit
   :id: TEST_RUNNER_ANSWERS_LET_GO_COUNTED_AS_SPENT
   :verifies: CREQ_RUNNER_COUNTS_RECORDED_SPEND, CREQ_RUNNER_BEGINS_ANEW
   :test_kind: positive
   :coverage: partial

   Two answers at two each. At a limit of four the step begun anew is asked
   nothing, at five once, and at seven it is answered as it needs; a later
   resume counts eight.

   Catches: a run resumed until it has spent many times its limit.

.. test_case:: Answers are kept where another try is enough
   :id: TEST_RUNNER_ANSWERS_KEPT_WHERE_ANOTHER_TRY_IS_ENOUGH
   :verifies: CREQ_RUNNER_BEGINS_ANEW
   :test_kind: error_path
   :coverage: partial

   A run ended between two answers, then one whose second request the provider
   refused: told to begin the failed step anew, each resume goes on from the
   first answer, and one request finishes the step. Failed over an answer this
   resume was given, the step is begun anew by the next.

   Catches: good answers thrown away for a server that was not there.

.. test_case:: A step whose call failed is begun anew after its tools, and paused before
   :id: TEST_RUNNER_STEP_BEGUN_ANEW_OVER_ITS_FAILED_CALL
   :verifies: CREQ_RUNNER_BEGINS_ANEW, CREQ_RUN_LETS_AN_ACTIVATION_GO
   :test_kind: positive
   :coverage: partial

   A script commits what its model says, and the commit fails. Resumed, the
   commit alone is made again; told to begin the step anew, its model is asked
   again. Asked to pause while the commit is made, the run stops before the step
   it would begin. Every commit the steps let go made was performed.

.. test_case:: A step keeps its answers where the workflow it called may go on
   :id: TEST_RUNNER_CALLING_STEP_KEEPS_ITS_ANSWERS_WHERE_THE_CALLED_RUN_MAY_GO_ON
   :verifies: CREQ_RUNNER_BEGINS_ANEW
   :test_kind: error_path
   :coverage: partial

   A script calls a workflow with its model's answer. The workflow's request is
   refused by the provider: neither run's step is begun anew. The workflow fails
   without a model: the step that called it is, and calls it in a run of its
   own.

.. test_case:: A step whose script asks otherwise since is begun anew, a tool's own step not
   :id: TEST_RUNNER_CHANGED_SCRIPT_BEGUN_ANEW_AND_A_FAILED_TOOL_NOT
   :verifies: CREQ_RUNNER_BEGINS_ANEW, CREQ_HOST_TELLS_WHAT_ANSWERS_HELP
   :test_kind: positive
   :coverage: partial

   A resume is refused what the changed script asks, its record holding another
   question; told to begin the step anew it asks the new one, once. A failed
   step that is a tool's own is performed once more and nothing is let go.

.. test_case:: A failure that was kept is not begun anew
   :id: TEST_RUNNER_KEPT_FAILURES_ARE_NOT_BEGUN_ANEW
   :verifies: CREQ_RUNNER_BEGINS_ANEW
   :test_kind: positive
   :coverage: partial

   An item fails and is kept as a failed part, then the step after the list
   fails: that step alone is begun anew. Kept by nothing, an item's failure ends
   the run, and that item alone is begun anew.

.. test_case:: A failed step is begun anew from the command line
   :id: TEST_COMMAND_FAILED_STEP_BEGUN_ANEW
   :verifies: CREQ_COMMAND_RESUMES_ANEW
   :test_kind: positive
   :coverage: full

   A step fails over its one answer, status 5. ``resume`` fails so again though
   a better model is given now, which is asked nothing; ``resume --anew`` asks it
   and completes, also with ``--answers-from-stdin``. ``run`` and ``answer``
   refuse ``--anew`` with status 2.

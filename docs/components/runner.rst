====================================
Components of running from documents
====================================

The components ``ARCH_RUNNER`` divides running a workflow from its documents
between, four in ``agconflo-runner`` and one in ``agconflo-cli``, and the
requirements allocated to them. Each title is the grammatical subject of the
requirements allocated to it, and the gate in ``scripts/gates`` refuses a
component requirement whose subject is anything else.

.. comp:: Project reader
   :id: COMP_PROJECT_READER
   :crate: agconflo-runner

   Reads a manifest and every file it names - the workflow document, the node
   type documents and the scripts - into what a scripted run is started with:
   the definition, the behaviours, the budget and the limits. Or refuses them,
   saying which file and where.

   Everything it does is a question about files and their text, with no run
   in it, which is what separates it from the runner that uses what it read.

.. comp:: Model map
   :id: COMP_MODEL_MAP
   :crate: agconflo-runner

   Reads a model mapping into the roster a scripted run calls models through:
   for each model, where it is reached, the endpoint when one is given, the
   key from the variable named and its price; for each role, its models in
   order. Or refuses it, at the model, the role or the variable at fault.

   It answers where calls would go and with which key, and sends nothing.

.. comp:: Record keeper
   :id: COMP_RECORD_KEEPER
   :crate: agconflo-runner

   Holds a record file for one run: takes it, refusing one another run holds;
   replaces its contents with each record it is handed, whole; remembers a
   record it could not write; and lets it go when the run stops.

   It knows nothing of what a record says. That is the run record's, in the
   core.

.. comp:: Runner
   :id: COMP_RUNNER
   :crate: agconflo-runner

   Starts, resumes, answers or checks a run from what the project reader and
   the model map read, keeping its records through the record keeper, and
   hands back how the run stopped - its ending, the step it awaits, or why it
   was refused - with whether its record was kept.

   Its entry points are futures polled on one thread
   (``DEC_RUNNER_ON_ONE_THREAD``), and it prints nothing.

.. comp:: Command line
   :id: COMP_COMMAND_LINE
   :crate: agconflo-cli

   The ``agconflo`` binary: reads the command a person typed, asks the runner
   for it, prints what the runner handed back and exits with the status for
   it.

.. comp_req:: A manifest gives what it names, each file read beside it
   :id: CREQ_PROJECT_READS_THE_MANIFEST
   :derived_from: FEAT_RUNNER_STARTS_FROM_DOCUMENTS
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: event
   :statement: When a manifest is read, Project reader shall give the workflow, node types, scripts, person-performed node types, budget and limits it names, each file read from its path relative to the manifest's directory.

   What a scripted run is started with, from the files a person keeps
   (``DEC_RUN_FROM_A_MANIFEST``). A manifest without ``limits`` gives the
   limits a script host has by default, and each file is named in a fault as
   the manifest writes its path.

   Failure modes:

   - **A path resolved against the working directory.** The run reads another
     workflow's files, or none, depending on where the person stood.
   - **A script given to the wrong node type**, or a person-performed type
     dropped: the run performs a step with another step's behaviour, or
     refuses a workflow that was sound.
   - **A script's text changed on the way** - line endings translated, a
     byte-order mark kept or dropped: a fault is reported at a line the file
     does not have.
   - **The budget or a limit misread**, or absent limits read as zero: every
     script is stopped at its first instruction.

.. comp_req:: A manifest or file that cannot be read is refused where the fault is
   :id: CREQ_PROJECT_REFUSES_UNREADABLE
   :derived_from: FEAT_RUNNER_REFUSES_BEFORE_RUNNING
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: unwanted
   :statement: If a manifest or a file it names cannot be read, then Project reader shall refuse it naming the file as the manifest gives it and the line and column of a fault in its text.

   A file that is not there, is not text, or is not the TOML its kind of
   document is written in. A workflow or node type document's own faults are
   the topology reader's, with their places
   (``FEAT_TOPOLOGY_UNREADABLE_LOCATED``), and are handed back as they are; a
   manifest's are placed the same way, counted from one.

   Failure modes:

   - **A missing file reported without its path**, as the operating system's
     message alone: the person is told a file is missing and not which.
   - **A fault without its place**, or placed in the manifest when it is in a
     file the manifest names.
   - **A file that is not UTF-8 read with its bytes replaced**, or a panic on
     it: the run proceeds on text nobody wrote, or ends with no typed failure.

.. comp_req:: A key a manifest may not hold is refused at that key
   :id: CREQ_PROJECT_REFUSES_UNKNOWN_KEYS
   :derived_from: FEAT_RUNNER_REFUSES_BEFORE_RUNNING
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: unwanted
   :statement: If a manifest holds a key the project reader does not read, then Project reader shall refuse the manifest at that key.

   ``DEC_UNKNOWN_KEYS_REFUSED``: a key passed over is usually a misspelt one,
   and the manifest cannot be read as its author meant it. The keys of
   ``scripts`` are node type names, any of which may be written; a key under
   ``limits`` is one of that table's own three or refused.

   Failure modes:

   - **A misspelt key passed over.** ``persns`` leaves a person's step with no
     performer, refused later as a node type with no script.
   - **Only the top level checked.** A misspelt limit falls back to the
     default without a word.

.. comp_req:: A manifest lacking what it must hold is refused
   :id: CREQ_PROJECT_REFUSES_MISSING_KEYS
   :derived_from: FEAT_RUNNER_REFUSES_BEFORE_RUNNING
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: unwanted
   :statement: If a manifest lacks its workflow or gives a value of the wrong kind, then Project reader shall refuse it at the key at fault.

   The workflow has no default: a run of nothing is not what the manifest's
   author asked for. A missing key is refused at the manifest's first line, a
   value of the wrong kind at the value. The budget is the manifest's to give
   or not; whether a run needs one is the runner's to say, from the model
   mapping (``CREQ_RUNNER_REFUSES_UNBUDGETED``).

   Revised under ``DEC_CHANGE_PROJECT_BUDGET_OPTIONAL``: it had refused a
   manifest lacking its budget.

   Failure modes:

   - **A missing budget given a default**, and a runaway loop spends it.
   - **A number written as a string, or negative, accepted** as whatever it
     parses to.
   - **A list of node type documents given as one string** read as one path.

.. comp_req:: Each role's calls go to the models, endpoints and keys its mapping names
   :id: CREQ_MODEL_MAP_ROLE_TO_MODEL
   :derived_from: FEAT_RUNNER_MODELS_APART
   :allocated_to: COMP_MODEL_MAP
   :ears_pattern: event
   :statement: When a model mapping is read, Model map shall send each role's calls to the models the mapping names for it, each at the endpoint it names when it names one, with the key from the variable it names or an empty one.

   The mapping is the whole account of where a role's calls go and with
   which key (``DEC_KEYS_ONLY_BY_NAMED_VARIABLE``): a model naming no
   endpoint goes to its provider's own, and one naming no variable is sent an
   empty key (``EVD_GENAI_EMPTY_KEY_SENT``), never one of ``genai``'s default
   variables. Revised under ``DEC_CHANGE_MODEL_MAP_ROLE_TO_MODEL``: it had
   sent a role's calls to the one model the mapping names for it.

   Failure modes:

   - **The namespace taken off before the name is handed over.** ``genai``
     takes it off itself (``EVD_GENAI_NAMESPACE_ROUTES``), and a bare name it
     does not recognise goes to Ollama.
   - **An endpoint ignored**, or one model's endpoint used for another's
     calls.
   - **A default variable's key sent** for a model naming none: a key set for
     the user is spent by a workflow whose mapping never mentions it.
   - **A role's later models not reached.** Only its first made a target,
     and a call moving on reaches whatever ``genai`` guesses.

.. comp_req:: A model named without a provider is refused
   :id: CREQ_MODEL_MAP_REFUSES_UNNAMESPACED
   :derived_from: FEAT_RUNNER_REFUSES_BEFORE_RUNNING
   :allocated_to: COMP_MODEL_MAP
   :ears_pattern: unwanted
   :statement: If a model mapping names a model without the name of one of genai's adapters before its double colon, then Model map shall refuse the mapping at that model.

   ``DEC_MODELS_NAMED_WITH_THEIR_PROVIDER``: a name ``genai`` does not
   recognise goes to Ollama (``EVD_GENAI_UNKNOWN_NAME_TO_OLLAMA``), so a
   mapping that does not say which provider it means cannot be read as
   meaning any. The namespace is checked against the names ``genai`` gives its
   own adapters; its few namespaces beyond those are refused as well, since
   none is needed to reach any adapter.

   Failure modes:

   - **A name ``genai`` recognises by its prefix accepted.** ``claude-x`` goes
     to Anthropic today and to whatever the prefix list says next release.
   - **A misspelt namespace accepted.** ``opnai::x`` has a double colon and no
     adapter, and falls back to the prefixes and then to Ollama.
   - **One role refused only when a script first calls it**, after the steps
     before it have run.

.. comp_req:: A key variable that is not set is refused before any call
   :id: CREQ_MODEL_MAP_REFUSES_UNSET_VARIABLE
   :derived_from: FEAT_RUNNER_REFUSES_BEFORE_RUNNING
   :allocated_to: COMP_MODEL_MAP
   :ears_pattern: unwanted
   :statement: If a model mapping names a key variable that is not set, then Model map shall refuse the mapping at that variable.

   ``genai`` finds an unset variable only when the call is made
   (``EVD_GENAI_KEY_CHECKED_AT_CALL``), after every step before it has run
   and been paid for. The map asks the environment when it reads the mapping.

   Failure modes:

   - **The variable left to ``genai``**, and the run fails at its first call
     to that role - after a person's step, perhaps, answered for nothing.
   - **A variable set to nothing taken as unset**, and a local server started
     with an empty token refused.

.. comp_req:: A model mapping that cannot be read is refused where the fault is
   :id: CREQ_MODEL_MAP_REFUSES_UNREADABLE
   :derived_from: FEAT_RUNNER_REFUSES_BEFORE_RUNNING
   :allocated_to: COMP_MODEL_MAP
   :ears_pattern: unwanted
   :statement: If a model mapping cannot be read or holds a key the model map does not read, then Model map shall refuse it naming the file and the line and column of the fault.

   A mapping file is TOML holding a ``roles`` table; each role is a model's
   name, or a table of ``model``, ``endpoint`` and ``key_env``
   (``DEC_MODELS_IN_A_FILE_OF_THEIR_OWN``, ``DEC_UNKNOWN_KEYS_REFUSED``).

   Failure modes:

   - **A misspelt ``key_env`` passed over**, and the role sent an empty key
     that fails at the provider with a message about authentication.
   - **A role given as a number or a list** read as a model named by its
     rendering.

.. comp_req:: A record handed over replaces the one before it whole
   :id: CREQ_KEEPER_REPLACES_WHOLE
   :derived_from: FEAT_RUNNER_KEEPS_THE_RECORD
   :allocated_to: COMP_RECORD_KEEPER
   :ears_pattern: event
   :statement: When a record is handed to it, Record keeper shall make the record file hold exactly that record, the one before it replaced whole.

   Written to a file beside the record and renamed over it
   (``DEC_RECORD_REPLACED_BY_RENAME``), so the file holds one whole record at
   every moment.

   Failure modes:

   - **Written in place.** A process ending mid-write leaves text that is
     neither record, and the run cannot be resumed at all.
   - **The text changed on the way**, line endings translated: a record a
     resume then refuses, or reads as another run.
   - **The new file written elsewhere** - the system's temporary directory -
     and the rename crossing file systems, which fails.
   - **A temporary file left behind** after each record.

.. comp_req:: A new run is refused a record file that already exists
   :id: CREQ_KEEPER_REFUSES_EXISTING
   :derived_from: FEAT_RUNNER_RECORD_NOT_OVERWRITTEN
   :allocated_to: COMP_RECORD_KEEPER
   :ears_pattern: unwanted
   :statement: If a new run is given a record file that already exists, then Record keeper shall refuse it and leave that file as it was.

   Failure modes:

   - **Checked after the first record is written**, by which time the other
     run's record is gone.
   - **The file truncated on opening** and then refused.
   - **An empty file taken as no file.** It may be a record another program
     is writing.

.. comp_req:: A record file held for a run in progress is refused to any other
   :id: CREQ_KEEPER_ONE_HOLDER
   :derived_from: FEAT_RUNNER_ONE_RUN_PER_FILE
   :allocated_to: COMP_RECORD_KEEPER
   :ears_pattern: unwanted
   :statement: If a record file is held for a run in progress, then Record keeper shall refuse it to any other run and name the lock file.

   Held through an exclusive lock on a file beside it, which the operating
   system releases when the holding process ends (``DEC_RECORD_FILE_LOCKED``,
   ``EVD_FILE_LOCK_DIES_WITH_ITS_PROCESS``). The lock is taken before the
   record is read, for a resume and an answer alike.

   Failure modes:

   - **Checked and then taken**, two steps: two runs both check, both find it
     free, and both continue from the record.
   - **Taken after the record is read.** A second process reads the record,
     waits, and continues from a record the first has already replaced.
   - **A killed holder's lock outliving it**, and every resume after a crash
     refused.
   - **A refused run deleting the lock file** the holder has locked, so a
     third run takes a new one.
   - **A record let go and still refused**, a child process started at that
     moment having the lock file open.

.. comp_req:: A record file behind the run is reported with which record it holds
   :id: CREQ_KEEPER_TELLS_WHICH_IS_KEPT
   :derived_from: FEAT_RUNNER_RECORD_NOT_KEPT_TOLD
   :allocated_to: COMP_RECORD_KEEPER
   :ears_pattern: unwanted
   :statement: If the record file does not hold the latest record handed to it when the run stops, then Record keeper shall report which of those records the file holds.

   Which, counted in the order the records were handed over, so the person
   knows how far back a resume from the file would start
   (``DEC_RECORD_NOT_KEPT_TOLD``). A write that failed and a later one that
   succeeded leave the file current, and nothing is reported.

   Failure modes:

   - **Every failure forgotten**, and a run whose record stopped being kept
     reports nothing.
   - **A failure reported after the file caught up**, sending a person to a
     resume that is already where it should be.
   - **The run stopped at the first failure**, which the scripted run gives
     no way to do (``EVD_KEEP_CANNOT_STOP_A_RUN``) and a panic would.

.. comp_req:: A run is started from what was read for it
   :id: CREQ_RUNNER_STARTS
   :derived_from: FEAT_RUNNER_STARTS_FROM_DOCUMENTS
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a run is asked for, Runner shall start the scripted run with what the project reader and the model map read for it and the arguments given, keep its records through the record keeper, and hand back where it stopped.

   Where it stopped is an ending of the run, or the step it awaits
   (``DEC_SCRIPTED_RUN_RETURNS_TO_AWAIT``).

   Failure modes:

   - **The record file taken after the run starts**, so a refusal to take it
     comes once the first record is due.
   - **Records collected and written at the end**, and an interrupted run
     leaves none.
   - **Arguments made from another identifier source** than the run's, and
     every run given arguments refused.

.. comp_req:: An argument given as text becomes a context of its parameter's type
   :id: CREQ_RUNNER_ARGUMENTS_AS_TEXT
   :derived_from: FEAT_RUNNER_STARTS_FROM_DOCUMENTS
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When text is given for an instance's parameter, Runner shall supply the run a context of the type that parameter declares holding that text exactly.

   ``DEC_ARGUMENTS_AS_TEXT_PER_PARAMETER``, changed by
   ``DEC_CHANGE_RUNNER_ARGUMENTS``. The type is the one the instance's node
   type declares for the parameter, whichever instance it is: a run's inputs
   are the parameters nothing binds, on any instance
   (``STKH_RUN_FROM_ANY_PARAMETER``). Whether the parameter is one the run
   takes is the run's to say (``CREQ_RUN_REFUSES_UNFILLED_SIGNATURE``).

   Failure modes:

   - **The text trimmed**, or a file's line endings translated.
   - **Every argument given one type**, and the run refused for a parameter
     that declares another.

.. comp_req:: An argument for no declared parameter is refused before the run
   :id: CREQ_RUNNER_REFUSES_UNKNOWN_ARGUMENT
   :derived_from: FEAT_RUNNER_STARTS_FROM_DOCUMENTS
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If text is given for a parameter no instance of the workflow declares, then Runner shall refuse the run before any node runs and name that instance and parameter.

   Changed by ``DEC_CHANGE_RUNNER_ARGUMENTS``. The runner makes the context,
   and a parameter nobody declares has no type to make it of, so it refuses
   before the run would.

   Failure modes:

   - **The argument dropped**, and a misspelt parameter leaves the real one
     unsupplied, refused under the other name.
   - **A made-up type given** so the run can refuse it, which it does, naming
     a type the person never wrote.

.. comp_req:: A run is resumed from the record its file holds
   :id: CREQ_RUNNER_RESUMES
   :derived_from: FEAT_RUNNER_RESUMES_FROM_THE_FILE
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a run is asked to resume from a record file, Runner shall resume the scripted run from the record that file holds and keep each record after it in that file.

   Failure modes:

   - **The record read before the file is held**, the failure
     ``CREQ_KEEPER_ONE_HOLDER`` names.
   - **Records after the resume kept elsewhere**, or not at all, and a second
     interruption goes back to the first.

.. comp_req:: A person's text answers the record its file holds
   :id: CREQ_RUNNER_ANSWERS
   :derived_from: FEAT_RUNNER_TAKES_THE_ANSWER
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When text is given for the step of an instance, Runner shall answer the record its file holds with that text for that instance and keep each record after it in that file.

   The answer is refused, with nothing run and nothing written, unless the
   record awaits that instance (``FEAT_PERSON_ANSWER_ELSEWHERE_REFUSED``).

   Failure modes:

   - **The text changed on the way**, trimmed or its line endings translated.
   - **The file written after a refused answer**, and the record the person
     was answering lost.
   - **The file not replaced after a taken answer**, and the same step
     answerable again from it (``DEC_ANSWER_ONCE_BY_THE_KEEPER``).

.. comp_req:: A check hands back what would refuse a run and runs nothing
   :id: CREQ_RUNNER_CHECKS
   :derived_from: FEAT_RUNNER_CHECKS_WITHOUT_RUNNING
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a check is asked for, Runner shall hand back the faults of the project and model map read for it, the workflow's wiring defects and the scripts' faults, and run no node.

   What a start would refuse that does not depend on the arguments or on a
   record. No record file is named for a check, and none is taken.

   Failure modes:

   - **A script run to see whether it compiles.** Compiling is not running,
     and a script that loops or fails would do so in a check.
   - **Only the first fault handed back**, where the wiring check gives every
     defect together.
   - **A key variable left unchecked** because nothing is called, and the run
     the check passed refused at once.

.. comp_req:: A refused start takes nothing
   :id: CREQ_RUNNER_REFUSED_START_TAKES_NOTHING
   :derived_from: FEAT_RUNNER_REFUSES_BEFORE_RUNNING
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If the project or the model map read for a run is refused, then Runner shall hand back that refusal having started no run and taken no record file.

   Failure modes:

   - **The record file taken first**, and the corrected run then refused as
     one given a file that already exists.
   - **A lock left held** by a refusal in the same process.

.. comp_req:: A run is started with its manifest's budget only where a role's model has no price
   :id: CREQ_RUNNER_BUDGET_ONLY_UNPRICED
   :derived_from: FEAT_PRICED_RUN_NOT_COUNTED, FEAT_RUN_BUDGET_STOPS
   :allocated_to: COMP_RUNNER
   :ears_pattern: ubiquitous
   :statement: Runner shall start a run with its manifest's budget where the model mapping maps a role to a model without a price, and with no budget where every model its roles name has a price or it names none.

   ``DEC_STEPS_BOUNDED_BY_PRICE_OR_COUNT``. A decisions model takes no
   price, so a role it plays is mapped to one without
   (``CREQ_MODEL_MAP_NAMES_UNPRICED_ROLE``). A resumed or answered run keeps
   the budget its record holds (``CREQ_RECORD_RESUMES_WITHOUT_A_BUDGET``).
   Revised under ``DEC_CHANGE_RUNNER_BUDGET_ONLY_UNPRICED``: it had spoken of
   a role given no price.

   Failure modes:

   - **The budget kept for a mapping whose roles name only priced models.**
     The run is stopped at a count of steps that cost nothing, the measured
     shape (``EVD_AGCONFLO_RUN_ENDED_AT_THE_BUDGET``).
   - **No budget for a run without a mapping held to one.** A run that calls
     no model costs nothing, and is held to no count either.
   - **A model without a price treated as free.** A paid model left
     unbounded because its price was left out.

.. comp_req:: A workflow without a budget is refused where a role's model has no price
   :id: CREQ_RUNNER_REFUSES_UNBUDGETED
   :derived_from: FEAT_UNPRICED_RUN_NEEDS_A_BUDGET
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If the model mapping maps a role to a model without a price and a workflow the run may run gives no budget, then Runner shall refuse the run before any node runs, and report it when checked, naming the manifest, the role and the model.

   Every workflow the run may invoke is asked, as their wiring is
   (``CREQ_RUNNER_CHECKS_INVOKED``), so a missing budget is not found only
   when the step invoking it is reached. Nothing is taken before the refusal
   (``CREQ_RUNNER_REFUSED_START_TAKES_NOTHING``). Revised under
   ``DEC_CHANGE_RUNNER_REFUSES_UNBUDGETED``: it had named the role alone,
   which was its model while a role had one.

   Failure modes:

   - **A default budget given.** A count nobody chose.
   - **Run with no budget.** A paid model unbounded by omission.
   - **Only the run's own workflow asked.** An invoked one's missing budget
     found hours into a run.
   - **Found by a run and not by a check.** The person learns of it only by
     starting the run.

.. comp_req:: How a run stopped is handed back as the scripted run gave it
   :id: CREQ_RUNNER_HANDS_BACK_HOW
   :derived_from: FEAT_RUNNER_TELLS_HOW_IT_STOPPED, FEAT_RUNNER_RECORD_NOT_KEPT_TOLD
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a run stops, Runner shall hand back its ending, the step it awaits or its refusal as the scripted run gave it, with which record its file holds when that is not the latest.

   Failure modes:

   - **A failure turned into text** before it leaves the runner, so an
     interface other than the command line cannot tell which it was.
   - **The record keeper's report dropped** when the run completed.

.. comp_req:: A command typed is asked of the runner
   :id: CREQ_COMMAND_READS_THE_COMMAND
   :derived_from: FEAT_RUNNER_STARTS_FROM_DOCUMENTS, FEAT_RUNNER_RESUMES_FROM_THE_FILE, FEAT_RUNNER_TAKES_THE_ANSWER, FEAT_RUNNER_CHECKS_WITHOUT_RUNNING
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: event
   :statement: When a person types a command, Command line shall ask the runner for that command with the manifest, model mapping, record file, arguments and text given.

   The commands are ``run``, ``resume``, ``answer`` and ``check``
   (``DEC_COMMAND_LINE_THROUGH_CLAP``). Paths are taken as typed, relative to
   where the command is run; the manifest's own paths are the project
   reader's, relative to the manifest.

   Failure modes:

   - **An argument's instance and parameter swapped**, or the text split at a
     space.
   - **A text file's contents trimmed** on the way to an answer or an
     argument.

.. comp_req:: The command line exits with a status for each way a run stops
   :id: CREQ_COMMAND_EXIT_STATUS
   :derived_from: FEAT_RUNNER_TELLS_HOW_IT_STOPPED
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: event
   :statement: When the runner hands back how a run stopped, Command line shall exit with the status of its own for that way of stopping.

   The statuses are ``DEC_EXIT_STATUS_PER_ENDING``'s.

   Failure modes:

   - **Two ways sharing a status**, and a script retrying on one retries on
     the other.
   - **A completed run whose record was not kept exiting 0.**
   - **A panic's 101**, for a refusal nobody turned into a status.

.. comp_req:: A completed run's result or an awaited step is printed to standard output
   :id: CREQ_COMMAND_RESULT_ON_STDOUT
   :derived_from: FEAT_RUNNER_TELLS_HOW_IT_STOPPED
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: event
   :statement: When a run completes or awaits a person, Command line shall print the result's rendering or the awaited step to standard output and nothing else there.

   ``DEC_RESULT_ON_STANDARD_OUTPUT``. The result is its rendering, byte for
   byte, with nothing added; the awaited step is the instance, the type it
   produces, and each input by parameter with its rendering.

   Failure modes:

   - **A newline or a label added to the result**, and a script reading it
     reads something the workflow did not produce.
   - **Progress or warnings on standard output**, mixed into the result.

.. comp_req:: A refusal or a failure is named on standard error
   :id: CREQ_COMMAND_FAILURE_ON_STDERR
   :derived_from: FEAT_RUNNER_TELLS_HOW_IT_STOPPED
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: unwanted
   :statement: If a run is refused or fails, then Command line shall say which refusal or failure it was to standard error and print nothing to standard output.

   Failure modes:

   - **A refusal printed without where it is**, the file, line and column the
     project reader gave.
   - **A node's failure printed without which node**, or without its message.
   - **Part of a result printed** before the failure.

.. comp_req:: What standard error does not take changes nothing else
   :id: CREQ_COMMAND_GOES_ON_WITHOUT_STANDARD_ERROR
   :derived_from: FEAT_RUNNER_TELLS_HOW_IT_STOPPED, FEAT_PERSON_ANSWERED_IN_THE_SAME_RUN
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: unwanted
   :statement: If standard error does not take a message, then Command line shall go on without it, its standard output, the answers it takes and its exit status as they would have been.

   ``DEC_MESSAGE_LOST_NOT_THE_RUN`` and ``DEC_QUESTION_UNREAD_STILL_ANSWERED``.
   Its reader has gone, its disk is full, or a full pipe does not block.

   Failure modes:

   - **A panic's 101** in place of the status that says how the run stopped.
   - **The run held or ended at a question nobody read**, its answers already
     on standard input.
   - **The result lost with the message** told before it.

.. comp_req:: A record not kept is named on standard error
   :id: CREQ_COMMAND_UNKEPT_RECORD_TOLD
   :derived_from: FEAT_RUNNER_RECORD_NOT_KEPT_TOLD
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: unwanted
   :statement: If the runner hands back that a run's record was not kept, then Command line shall say to standard error which record its file holds.

   Beside whatever else the run's stopping prints: a completed run's result
   still goes to standard output.

   Failure modes:

   - **Said only when the run failed**, and a completed run's lost record
     noticed at the next interruption.

.. comp_req:: What cannot be read as a command is refused with its usage
   :id: CREQ_COMMAND_MISUSE
   :derived_from: FEAT_RUNNER_TELLS_HOW_IT_STOPPED
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: unwanted
   :statement: If what a person typed cannot be read as a command, then Command line shall print its usage to standard error and exit with status 2 having asked the runner for nothing.

   Failure modes:

   - **A missing record file taken as a default path**, and a run started into
     a file the person never named.
   - **A file created before the command line is read**, a record file or a
     lock, left behind by a typo.

.. comp_req:: check --structure prints the structure as JSON
   :id: CREQ_COMMAND_PRINTS_STRUCTURE
   :derived_from: FEAT_STRUCTURE_PRINTED
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: event
   :statement: When check is given --structure and nothing would refuse a run, Command line shall print the structure of the manifest's workflow and of every workflow it invokes as JSON on standard output.

   Each workflow's output or its endings, each with the instance, the
   ending of it passed on or the branch and input it ends on, and the
   label, and its modules, each its name and its file as its manifest writes
   it. Each instance with its name, node
   type, kind, its node type's endings and globals, those a workflow it
   invokes needs among them, its script's file as its manifest writes it,
   its label, its bindings with their
   sources and the ending each takes, or whether one takes the workflow's
   argument, first context, text read otherwise,
   parts taken, rounds, the endings its list goes on at and the most parts
   taken of it, failed type and label, its branches, its default, its calls,
   what its script uses, and the instances it comes after with the ending
   each order is kept on and their labels; for a tool's instance, the secrets
   its tool names, whether it asks for the network, whether its command has to
   succeed and what separates the list it prints; under an
   instance invoking a workflow, which instance each parameter fills and
   that workflow's structure. A workflow
   already printed on the way to it is named and not printed again, as one
   invoking itself would never end. Standard error says what ``check``
   says.

   Failure modes:

   - **An invoked workflow named by an absolute path**, which differs from
     machine to machine and from what a failure names.
   - **A workflow invoking itself printed for ever.** The printout stops
     with ``again``.

.. comp_req:: The structure is printed only where check finds nothing
   :id: CREQ_COMMAND_STRUCTURE_ONLY_WHERE_CHECKED
   :derived_from: FEAT_STRUCTURE_PRINTED
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: unwanted
   :statement: If check is given --structure and something would refuse a run, then Command line shall print nothing on standard output and report and exit as check does.

   Failure modes:

   - **The structure of a workflow no run would follow printed**, and a
     check comparing it with a requirement passing on it.

.. comp_req:: check --structure prints each document's sections
   :id: CREQ_COMMAND_PRINTS_SECTIONS
   :derived_from: FEAT_STRUCTURE_PRINTED
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: event
   :statement: When check is given --structure and nothing would refuse a run, Command line shall print each workflow's sections with their titles, holding sections and labels, and each instance's section.

   Failure modes:

   - **The sections of an invoked workflow left out**, printed for the
     first workflow alone.

.. comp_req:: check refuses a workflow whose sections are faulty
   :id: CREQ_RUNNER_CHECKS_SECTIONS
   :derived_from: FEAT_SECTIONS_READ_AND_CHECKED
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If the sections of a workflow a run would follow or invoke are faulty, then Runner shall report each fault from check, naming the invoked workflow it is in.

   A document whose sections cannot be read is refused as a document is,
   at the key at fault.

   Failure modes:

   - **The sections of an invoked workflow not checked**, as a workflow's
     wiring would be.

.. comp_req:: A run asked to pause is handed back before its next step
   :id: CREQ_HOST_STOPS_BEFORE_A_STEP
   :derived_from: FEAT_RUNNER_PAUSED_WHERE_ASKED
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When the caller of a scripted run asks for a pause on being handed a record, Script host shall finish a step already begun and hand back the next step unperformed.

   ``DEC_PAUSE_BETWEEN_TWO_STEPS``. A step is begun once the run holds an
   answer or a call of it, also one of an earlier start. A person's step is
   awaited as ever, since the run stops there by itself.

   Failure modes:

   - **Stopped in the midst of a step**, between a model's answer and the call
     it made.
   - **A run resumed inside a step and paused again before it**, which never
     gets past that step however often it is resumed.
   - **The step handed back counted as performed**, and left out on a resume.

.. comp_req:: One request pauses a run and every run it invoked
   :id: CREQ_RUNNER_PAUSES_BETWEEN_STEPS
   :derived_from: FEAT_RUNNER_PAUSED_WHERE_ASKED
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a pause is asked for beside the record of the run a person started, Runner shall perform no further step of that run or of a run it invoked and hand back the step it paused before with its path.

   ``DEC_PAUSE_ASKED_BESIDE_THE_RECORD``. A call a model makes of a tool or a
   workflow belongs to the step making it, and is performed. The request is
   taken back once the run has paused.

   Failure modes:

   - **An invoked run going on to its end**, hours after the pause was asked
     for, since only the run a person started was asked.
   - **The request left behind**, and a run resumed pausing at once.

.. comp_req:: A request to pause left by an earlier run is cleared
   :id: CREQ_RUNNER_HEEDS_NO_OLD_PAUSE
   :derived_from: FEAT_RUNNER_PAUSED_WHERE_ASKED
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When it comes to hold the record file of a run, Runner shall clear a request to pause left beside that file.

   A run may end, or its process be ended, between the request and the next
   step.

   Failure modes:

   - **A resume that pauses before it did anything**, for a request made of a
     run that is no more.
   - **Cleared before the file is held**, and a request made of the run still
     holding it lost.

.. comp_req:: A pause is asked only of a run in progress
   :id: CREQ_KEEPER_ASKS_THE_HOLDER_TO_PAUSE
   :derived_from: FEAT_RUNNER_PAUSED_WHERE_ASKED
   :allocated_to: COMP_RECORD_KEEPER
   :ears_pattern: event
   :statement: When it is asked to pause the run of a record file, Record keeper shall leave the request beside that file where a run holds it and refuse where none does.

   Failure modes:

   - **A request left where no run is**, and the person waiting for a pause
     that nothing answers.
   - **A request beside an invoked run's record**, where no run looks for it:
     named by that record, the run is asked where the run a person started is.
   - **A lock file made beside a record that is not there.**

.. comp_req:: The command line asks a run to pause
   :id: CREQ_COMMAND_ASKS_A_RUN_TO_PAUSE
   :derived_from: FEAT_RUNNER_PAUSED_WHERE_ASKED
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: event
   :statement: When it is given pause with a record file, Command line shall ask the run holding that file to pause, say on standard error when it will, and exit without waiting for it.

   Refused, with status 4, where no run holds the file.

   Failure modes:

   - **Waiting for the step to end**, which may take minutes, with nothing said.
   - **Status 0 where nothing was asked**, and a script taking the computer for
     free.

.. comp_req:: The command line says where a run paused
   :id: CREQ_COMMAND_TELLS_WHERE_IT_PAUSED
   :derived_from: FEAT_RUNNER_PAUSED_WHERE_ASKED, FEAT_RUNNER_TELLS_HOW_IT_STOPPED
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: event
   :statement: When a run stops paused, Command line shall name on standard error the step it goes on with, print nothing on standard output, and exit with status 9.

   A status of its own (``DEC_EXIT_STATUS_PER_ENDING``): a script driving the
   command line resumes a paused run and not one a node failed in.

   Failure modes:

   - **Status 3**, and a caller asking a person for an answer nobody needs.
   - **The step named without its path**, inside an invoked run.

.. comp_req:: An activation let go is spent, and its instance offered another
   :id: CREQ_RUN_LETS_AN_ACTIVATION_GO
   :derived_from: FEAT_FAILED_STEP_BEGUN_ANEW
   :allocated_to: COMP_WORKFLOW_RUN
   :ears_pattern: event
   :statement: When its caller lets go the activation in progress, Workflow run shall offer that instance another given the same contexts, the one let go staying counted and its contexts held, and refuse where it holds no exchange and no call.

   ``DEC_ANEW_IS_ANOTHER_ACTIVATION``. A call in progress beneath the
   activation goes with it (``DEC_ANEW_IS_THE_WHOLE_STEP``).

   Failure modes:

   - **The next activation given the number of the one let go**, and a workflow
     it calls resumed from the record of the run the first one called.
   - **What a call of the one let go gave taken for the next one's**, providers
     naming the calls of every answer alike.
   - **Not counted**, and a run held to a budget begun anew without end.
   - **Its contexts forgotten**, and an identifier of theirs given to another.

.. comp_req:: A record holds each activation let go, with what it exchanged
   :id: CREQ_RECORD_HOLDS_ACTIVATIONS_LET_GO
   :derived_from: FEAT_FAILED_STEP_BEGUN_ANEW
   :allocated_to: COMP_RUN_RECORD
   :ears_pattern: event
   :statement: When a run's record is written, Run record shall write each activation let go by its number with the call it was performing, after all it exchanged, and on resume let go that very activation and refuse any other.

   ``DEC_LET_GO_RECORDED``. What the run spent and what was in the window of
   each call are read from the exchanges, let go or not
   (``CREQ_RUNNER_COUNTS_RECORDED_SPEND``).

   Failure modes:

   - **The exchanges left out**, and a resume counting less than was spent.
   - **The letting go left out**, and a resume answering the step from the
     answers it had failed on.
   - **Taken for an activation it does not name**, and a record another workflow
     made gone on with.
   - **Refused by an earlier engine as a record lacking something**, and nobody
     told that a later one wrote it.

.. comp_req:: The script host performs a step let go afresh
   :id: CREQ_HOST_BEGINS_A_STEP_ANEW
   :derived_from: FEAT_FAILED_STEP_BEGUN_ANEW
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When a run's caller asks for the step its record stopped in to be begun anew, Script host shall perform that step with nothing recorded to answer it from, and hand back that there is none where the step holds no answer and no call.

   The step has its model call limit anew, being another activation
   (``DEC_EVERY_TURN_COUNTED``). Where the run's budget allows no other, the run
   ends over its budget and no record is handed over, so the answers stay
   those a resume goes on with.

   Failure modes:

   - **Answered from what was let go**, and failing at once as before.
   - **The limit already used up**, and the step failing at its first request.
   - **The record handed over only after an answer**, and a run ended meanwhile
     resumed with the old answers.

.. comp_req:: The script host tells the failures another answer may help
   :id: CREQ_HOST_TELLS_WHAT_ANSWERS_HELP
   :derived_from: FEAT_FAILED_STEP_BEGUN_ANEW
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When a step fails, Script host shall tell whether other answers of its model may help it, which they may but for a request refused or unanswered for more than its length and for a failure of the whole run other than a resume that diverged.

   ``DEC_ANEW_ONLY_WHERE_ANSWERS_HELP``.

   Failure modes:

   - **A server that was not there taken for a bad answer**, and the good ones
     before it thrown away.
   - **A window grown too long for every model taken for a server's failure**,
     and the step failing so on every resume.

.. comp_req:: A failed step is begun anew once for each resume told so
   :id: CREQ_RUNNER_BEGINS_ANEW
   :derived_from: FEAT_FAILED_STEP_BEGUN_ANEW
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a resume told to begin the failed step anew finds a step failing that other answers may help, Runner shall begin it anew if no record of the run or of a run it invoked has grown since the resume and no step was begun anew in it.

   ``DEC_ANEW_TOLD_BY_THE_REPLAY``. The innermost run that failed is asked
   first; where its step holds nothing to let go, the step that called it is
   the next. A failure an item or a pass keeps is its result
   (``DEC_FAILED_ITEM_RECORDED``, ``DEC_PASS_FAILURE_RECORDED``), and nothing of
   it is begun anew.

   Failure modes:

   - **Begun anew over a request that failed**, and answers thrown away that the
     next try would have gone on from, in this run or in the one that called it.
   - **Begun anew again and again** in one resume, spending without anybody
     having asked for it.
   - **The step of the run a person started begun anew** where one inside an
     invoked run failed, and hours of steps performed again.

.. comp_req:: The command line resumes a run with its failed step begun anew
   :id: CREQ_COMMAND_RESUMES_ANEW
   :derived_from: FEAT_FAILED_STEP_BEGUN_ANEW
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: event
   :statement: When it is given resume with --anew, Command line shall resume the run telling it to begin its failed step anew, also where it asks for a person's answers on standard input, and take --anew with no other command.

   A run just started has no failed step, and one that awaits an answer has not
   failed.

   Failure modes:

   - **Taken with ``--answers-from-stdin`` and not heeded**, and the run failing
     as it did.
   - **Taken by ``answer`` and passed over**, and a person believing the step
     asked anew.

==========================================
Decisions about running from the documents
==========================================

How a person runs a workflow from the documents that describe it
(``STKH_RUN_FROM_DOCUMENTS``): where the code that hosts a run lives, how it is
told which documents make up a workflow and which models its roles are played
by, how it keeps a run's record, and what it tells the person when the run
stops.

Five rest on measurements recorded in ``evidence/runner``. The other twelve
are judgements between the alternatives each names. One closes a question ``DEC_SCRIPTS_FROM_CALLER`` left
open on purpose: how a caller that reads files links a node type to its
script.

What they do not settle is named here. Nothing below decides a website or
any other interface beside the command line, which a goal of their own will
ask for; a second one is a crate depending on the runner as the command line
does. Nothing decides how a person is shown a step beyond printing it, or how
arguments other than text are given.

.. dec:: A run is hosted by a library of its own, and the command line is a crate beside it
   :id: DEC_RUNNER_CRATES
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_43
   :statement: Agconflo shall host a run from its documents in a library crate of its own, agconflo-runner, and give the command line a crate of its own, agconflo-cli, depending on it.

   Everything that hosting a run takes but the documents and the scripts is the
   same for every workflow (``EVD_HOST_IS_A_PROGRAM``), and it is the same for
   every way a person might ask for a run. Reading the documents, mapping the
   models, keeping the record and driving the scripted run belong to all of
   them; arguments, printing and exit statuses belong to a terminal.

   One package holding a library and a binary was the first alternative. A
   second interface would then depend on a crate whose other half is the
   command line, and what is shared and what is the terminal's would be kept
   apart by nothing but care. Putting the hosting into ``agconflo-lua`` was
   the second, and loses on that crate's own terms: its callers read files, and
   it reads none (``DEC_SCRIPTS_FROM_CALLER``).

   ``agconflo-runner`` is the first library in the project that opens a file.
   That is what it is for: it is the caller the libraries beneath it leave the
   files to.

.. dec:: A workflow is named to the runner by a manifest
   :id: DEC_RUN_FROM_A_MANIFEST
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_43
   :statement: Agconflo shall take the documents, scripts and person-performed node types of a run from a manifest that names each of them by a path relative to the manifest's own directory.

   ``DEC_SCRIPTS_FROM_CALLER`` left the link between a node type and its script
   to the caller, "decided when there is one". This is that caller. A manifest
   is a TOML document naming the workflow document, the node type documents,
   a script for each node type that has one, the node types a person performs
   (``DEC_PERSON_NAMED_BY_CALLER``), the run's budget, and optionally the
   script limits.

   A convention was the first alternative - the script for a node type as a
   file named after it, beside the document declaring it. A node type's name
   is any TOML key (``DEC_NAMES_AS_KEYS``), and a name holding ``/`` or ``:``
   names no file, so a convention would need an explicit form beside it
   anyway, and who performs a type cannot be a convention at all. Naming
   everything on the command line was the second: a run that cannot be
   repeated from a file cannot be reviewed or kept beside its workflow.

   Paths are relative to the manifest's directory, never to wherever the
   person happens to be, which answers the "relative to what" that made the
   library refuse to resolve paths at all.

.. dec:: A run's modules are named in its manifest beside its scripts
   :id: DEC_MODULES_IN_THE_MANIFEST
   :dec_status: accepted
   :decided_on: 2026-10-06
   :decided_in: PR_79
   :statement: Agconflo shall read a run's modules from the files its manifest names under modules, each under the name its key gives.

   ``[modules]`` beside ``[scripts]``: a module is behaviour supplied with the
   run as a script is (``DEC_MODULES_REQUIRED_BY_NAME``), and the manifest is
   what names a run's documents. A key is the name a script requires the
   module by, any key TOML allows as a script's node type is
   (``DEC_NAMES_AS_KEYS``), and its value a path relative to the manifest's
   directory, read as a script's is.

   Requiring a module by its file instead - ``require('lib/help.lua')`` - was
   the other way. It ties every script to where the module happens to be
   kept, and a file moved means every script changed; a name in the manifest
   moves with one line.

.. dec:: A key the runner does not read is refused
   :id: DEC_UNKNOWN_KEYS_REFUSED
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_43
   :statement: Agconflo shall refuse a manifest or a model mapping that holds a key it does not read, at that key.

   A workflow document passes over the keys it does not name, because the
   writer keeps them for whoever wrote them (``DEC_TOPOLOGY_IN_TOML``).
   Nothing writes a manifest or a model mapping, so nothing is kept by passing
   over a key, and one passed over is usually a misspelt one. ``persns``
   passed over leaves a person's step with no script, which is refused later
   and elsewhere under a name that is not the misspelling.

.. dec:: A run's models are mapped in a file of their own
   :id: DEC_MODELS_IN_A_FILE_OF_THEIR_OWN
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_43
   :statement: Agconflo shall read which model plays each role of a run from a model mapping file named when the run is asked for, apart from its manifest.

   Which provider a machine can reach, and with which credentials, is the
   machine's; the workflow is the same workflow on each
   (``STKH_PROVIDER_CHOICE``). A mapping inside the manifest would make moving
   a workflow to another provider an edit to the workflow's own documents.

   Roles on the command line were the alternative. A role needs a model and
   may need an endpoint and a key variable, and three values per role on a
   command line is a file written badly.

.. dec:: A model is named with its provider
   :id: DEC_MODELS_NAMED_WITH_THEIR_PROVIDER
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_43
   :supported_by: EVD_GENAI_UNKNOWN_NAME_TO_OLLAMA, EVD_GENAI_NAMESPACE_ROUTES
   :statement: Agconflo shall refuse a model mapping naming a model without the provider namespace genai reads, such as openai:: or anthropic::.

   A name ``genai`` does not recognise goes to Ollama, sent, with nothing in
   the answer to tell a misspelt name from a local model
   (``EVD_GENAI_UNKNOWN_NAME_TO_OLLAMA``); ``cluade-probe`` was sent there.
   With the namespace, the namespace alone picks the adapter and is taken off
   before sending (``EVD_GENAI_NAMESPACE_ROUTES``), so nothing is lost by
   requiring it.

   Passing the name to ``genai`` as written was the alternative, and a
   mapping to a cloud model mistyped once would then send its prompts to
   whatever answers on ``localhost:11434``. A local model is named with its
   provider as plainly as any other: ``ollama::`` for Ollama, and ``openai::``
   with an endpoint of its own for a server speaking OpenAI's format, as LM
   Studio does.

.. dec:: A key comes only from a variable the mapping names
   :id: DEC_KEYS_ONLY_BY_NAMED_VARIABLE
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_43
   :supported_by: EVD_GENAI_KEY_CHECKED_AT_CALL, EVD_GENAI_EMPTY_KEY_SENT
   :statement: Agconflo shall send a model a key only from an environment variable its model mapping names, and an empty key for a role whose mapping names none.

   ``genai``'s default auth reads each adapter's own variable -
   ``ANTHROPIC_API_KEY``, ``OPENAI_API_KEY`` - from the environment of the
   process making the call, unasked (``EVD_GENAI_KEY_CHECKED_AT_CALL``). A key
   set for the user is then spent by every run that user starts, named
   nowhere a reader of the workflow or its mapping would look.

   The default auth was the alternative, and costs nothing to write. It loses
   because the mapping would stop being the whole account of where a run's
   calls go and whose account pays for them. Naming the variable costs one
   line per role that needs a key, and a local model needs none.

   A role naming none is sent an empty key rather than none: ``genai`` refuses
   a request with no key for both adapters measured, and sends an empty one
   as it is (``EVD_GENAI_EMPTY_KEY_SENT``).

   A variable named and not set is refused before the run: ``genai`` finds it
   only when the call is made, midway through a run that has already spent
   whatever came before.

.. dec:: A run's arguments are given as text
   :id: DEC_ARGUMENTS_AS_TEXT
   :dec_status: superseded
   :decided_on: 2026-09-25
   :decided_in: PR_43
   :statement: Agconflo shall take each argument of a run a person asks for as text for one entry instance's parameter, and make it a context of the type that parameter declares.

   A person has text to give, and a text context is what they can give without
   writing anything that builds a context (``DEC_PERSON_SUPPLIES_TEXT`` makes
   the same choice for a person's answer). The text is kept exactly as given,
   read from the command line or from a file, a file's line endings included.

   A composition as an argument was the alternative, and it needs a way to
   write down parts and identifiers that nothing yet asks for. It stays open.

.. dec:: A run's arguments are given as text for any instance's parameter
   :id: DEC_ARGUMENTS_AS_TEXT_PER_PARAMETER
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_67
   :supersedes: DEC_ARGUMENTS_AS_TEXT
   :statement: Agconflo shall take each argument of a run a person asks for as text for one instance's parameter, and make it a context of the type that parameter declares.

   What ``DEC_ARGUMENTS_AS_TEXT`` decided stands, for any instance rather than
   for entry instances, which there are none of any more
   (``STKH_RUN_FROM_ANY_PARAMETER``). A person has text to give, it is kept
   exactly as given, from the command line or from a file, and the context
   made of it is of the type the parameter declares.

   The runner looks only for the declaration, which it needs to make the
   context. Whether a declared parameter is one the run takes - nothing binds
   it, and nothing else is given for it - is the run's question, and the run
   refuses the rest before any node runs
   (``DEC_RUN_REFUSED_UNLESS_EVERY_INPUT_GIVEN``).

.. dec:: A record file is replaced by renaming a new file over it
   :id: DEC_RECORD_REPLACED_BY_RENAME
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_43
   :supported_by: EVD_RENAME_REPLACES_RECORD
   :statement: Agconflo shall keep a run's latest record by writing it to a new file beside the record file and renaming that file over it.

   Measured on Windows, a rename either replaces the record or fails and
   leaves the previous one whole (``EVD_RENAME_REPLACES_RECORD``). Writing the
   record file in place was the alternative, and a process ending mid-write
   leaves a file that is neither record, where the record was the only way to
   resume the run.

   A rename can fail while another program holds the file without delete
   sharing. The previous record is then still whole and still describes the
   run up to the step before, which is the failure ``DEC_RECORD_NOT_KEPT_TOLD``
   reports.

.. dec:: A record file is held by one run at a time through a lock beside it
   :id: DEC_RECORD_FILE_LOCKED
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_43
   :supported_by: EVD_FILE_LOCK_DIES_WITH_ITS_PROCESS, EVD_CREATE_NEW_ONE_WINNER
   :statement: Agconflo shall hold a record file for a run by taking an exclusive lock on a lock file beside it, which the operating system releases when the process holding it ends.

   ``DEC_ANSWER_ONCE_BY_THE_KEEPER`` leaves answering a record once to
   whoever keeps it, and the runner keeps it. Replacing the record after an
   answer covers one person answering twice in turn; two answering at once
   both read the record before either replaces it, and give the two runs
   sharing identifiers that decision's evidence measured.

   The lock is refused to another process and to another handle in the same
   one, and is free again as soon as the process holding it is killed
   (``EVD_FILE_LOCK_DIES_WITH_ITS_PROCESS``). A run interrupted by its process
   ending - the interruption a record is kept for - therefore leaves nothing
   that stops it being resumed. The lock file stays on disk, held by nobody.

   Creating the lock file exclusively and removing it when the run stops was
   the first form of this decision, and exclusive creation does let exactly
   one of many racers win (``EVD_CREATE_NEW_ONE_WINNER``). It lost before any
   code was written: a process killed mid-run leaves the file behind, and every
   resume after a crash would be refused until a person deleted it by hand.

   A lock on the record file itself was the other alternative. The record is
   replaced by renaming over it (``DEC_RECORD_REPLACED_BY_RENAME``), and a
   rename over a file held open without delete sharing fails
   (``EVD_RENAME_REPLACES_RECORD``), so the lock would stop the very write it
   exists to protect.

   The standard library's file lock is from Rust 1.89, so ``agconflo-runner``
   declares that as its own ``rust-version``, as ``agconflo-lua`` declares
   what ``mlua`` needs.

.. dec:: A record's lock is let go by unlocking it
   :id: DEC_LOCK_LET_GO_BY_UNLOCKING
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_184
   :refines: DEC_RECORD_FILE_LOCKED
   :supported_by: EVD_CLOSED_LOCK_HELD_BY_A_CHILD, EVD_KEEPER_TESTS_IN_ONE_PROCESS
   :statement: Agconflo shall let a record's lock go by unlocking its lock file before it closes it.

   A child process has every file its parent has open from the moment it is
   forked until it runs its own program, those marked to be closed then among
   them. The lock belongs to the open file and not to who opened it, so it
   stands until the last of them is closed
   (``EVD_CLOSED_LOCK_HELD_BY_A_CHILD``). Unlocked, it is gone whoever has the
   file open. A killed process unlocks nothing, and what
   ``DEC_RECORD_FILE_LOCKED`` rests on is left as it is: the system lets the
   lock go once no process has the file.

   The alternatives lose:

   - **Trying again for a moment before a record is refused.** Every refusal
     of a record that is held comes later, and how long is enough depends on
     how busy the machine is.
   - **The tests alone made safe**, those taking a lock kept apart from those
     starting a child. The engine starts children while it holds a record,
     and a person resuming at that moment would be told that another run
     holds it.
   - **Tests under nextest only**, which gives each a process of its own. The
     hook's fallback and whoever tries a change by hand use ``cargo test``
     (``DEC_TESTS_UNDER_NEXTEST``).

   Accepted on 2026-12-23 with ``PR_184``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A record not kept is told once the run has stopped
   :id: DEC_RECORD_NOT_KEPT_TOLD
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_43
   :supported_by: EVD_KEEP_CANNOT_STOP_A_RUN
   :statement: Agconflo shall report a record it could not write once the run has stopped, with the last record its file holds, rather than stop the run.

   A scripted run gives its caller no way to stop it from the function that
   receives each record (``EVD_KEEP_CANNOT_STOP_A_RUN``). The runner notes the
   first failure and reports it with the run's ending, which it reports
   whatever that ending is: a run that completed without its record being kept
   still completed.

   Changing ``agconflo-lua`` so that failing to keep a record stops the run was
   the alternative. It would change that crate's interface for a failure that
   loses resumability and nothing else, and it stays open until a run is
   measured spending much after its record stopped being kept.

.. dec:: The command line exits with a status for each way a run stops
   :id: DEC_EXIT_STATUS_PER_ENDING
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_43
   :statement: Agconflo's command line shall exit with a status of its own for each way a run it was asked for stops.

   0 completed, 2 a command line it cannot read, 3 awaiting a person, 4
   refused before anything ran, 5 a node failed, 6 the budget ran out, 7 stuck
   with nothing more to do, 8 the record not kept. A run that completed but
   whose record was not kept exits 8, since the completion is printed and the
   status is the one thing a script driving the command line checks.

   One status for every failure was the alternative, and
   ``STKH_TYPED_FAILURE`` wants the failure told apart; a script retrying a
   run on a failed node and not on a budget run out needs the two to differ
   without reading prose. 1 is left unused, as the status most tools give a
   failure of any kind, so none of these is mistaken for one.

.. dec:: The command line prints what the run produced, and nothing else, on its standard output
   :id: DEC_RESULT_ON_STANDARD_OUTPUT
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_43
   :statement: Agconflo's command line shall print a completed run's result, or the step a run awaits, to standard output and everything else it says to standard error.

   The result is what a person running a workflow wants to keep, and what a
   script driving the command line reads; a run's refusals and failures are
   for the person reading the terminal. The step a run awaits is printed where
   the result would be because it is what the person has to act on: which
   instance, what it was given, rendered, and the type of context it produces.

   A machine-readable form was the alternative and stays open. Another
   interface reads the runner's own values, not the terminal's text.

.. dec:: The command line is parsed with clap
   :id: DEC_COMMAND_LINE_THROUGH_CLAP
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_43
   :statement: Agconflo's command line shall read its arguments with clap.

   Four commands with their own flags, read by a person who types them, is
   what the crate is for: usage, help and the message for a misspelt flag
   come with it. Reading ``std::env::args`` by hand, as ``junit-to-needs``
   does, was the alternative; it suits one flag, and every command added to it
   would be parsing written and tested here.

.. dec:: The runner's entry points are futures run on one thread
   :id: DEC_RUNNER_ON_ONE_THREAD
   :dec_status: accepted
   :decided_on: 2026-09-25
   :decided_in: PR_43
   :statement: Agconflo shall give the runner's entry points as futures that are not Send, to be polled on the thread that runs them.

   A scripted run's future is not ``Send``: a Lua state is not
   (``DEC_BEHAVIOUR_ASYNC``). The runner awaits one, so its own futures are not
   either, and saying so is the decision - hiding it behind a blocking call
   would suit the command line and leave the next interface, which will want
   to await a run beside other work, with a blocking call to move off its
   threads.

   The command line polls them on a current-thread runtime.

.. dec:: The structure a run would follow is printed by check, as JSON
   :id: DEC_STRUCTURE_PRINTED_BY_CHECK
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_155
   :statement: Agconflo's command line shall print the structure a run of a manifest would follow, with every workflow it invokes, as JSON when check is given --structure and nothing would refuse the run.

   ``check`` already reads the manifest and every workflow it invokes as a
   run would, and refuses what a run would refuse; printing what it read
   keeps one reading for both. The JSON holds each instance's name, node
   type, kind and label, each binding's parameter, source and label, each
   router's branches, and under each instance invoking a workflow that
   workflow's structure, its manifest named by its file relative to the top
   manifest's folder, as a failure names it.

   The alternatives lose:

   - **A command of its own.** It would read the documents as ``check``
     does, or differ from it.
   - **A library the check links.** The check would depend on the engine's
     own types, and only a program written in Rust could use it.
   - **The structure printed where check refuses.** A check comparing it
     with a requirement would compare a workflow no run would follow.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A run pauses between two steps and never inside one
   :id: DEC_PAUSE_BETWEEN_TWO_STEPS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_180
   :statement: Agconflo shall pause a run only before a step it has not begun, a step's own calls of tools and workflows being part of that step.

   The maintainer on 2026-12-22: "for all nodes to finish but pause execution to
   the next one". A step is the innermost one: of an invoked run where one is in
   progress, not the step that invoked it, which may take hours.

   The caller of a scripted run is handed a record after each output already
   (``DEC_RECORD_AFTER_EACH_ANSWER``). What it gives back there says whether the
   run goes on, so a caller that gives back nothing has the run it had.

   The alternatives lose:

   - **Between a model's answer and the call it made.** Sooner by up to the rest
     of a step, some minutes, and nothing recorded would be lost; but what a
     step's tools left in their containers for its next call would be
     (``FEAT_TOOL_ENVIRONMENT_SHARED_BY_NAME``), and it is not what was asked
     for.
   - **After the step of the run a person started**, whose invoked run is then
     finished first. On the one workflow such a step is a whole phase.

   Accepted by the maintainer on 2026-12-22 with ``PR_180``, asked for an ok
   for ``main``: "you got my ok".

.. dec:: A pause is asked for by a file beside the record
   :id: DEC_PAUSE_ASKED_BESIDE_THE_RECORD
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_180
   :statement: Agconflo shall take the request to pause a run from a file beside the run's record, which agconflo pause leaves there and the run looks for before each step.

   ``run.toml.pause`` stands beside ``run.toml`` as its lock does. A run started
   in another terminal, by a launcher or on another account's behalf is asked by
   the one name everybody has for it, the record's. Looking costs one question
   of the file system for each step.

   The alternatives lose:

   - **A signal.** SIGINT, SIGTERM and SIGHUP end a run at once on purpose
     (``DEC_SIGNALS_THROUGH_SIGNAL_HOOK``), Windows has none to spare, and the
     process has to be found first.
   - **The first Ctrl-C pausing and the second ending the run.** It changes what
     every caller that stops a run today gets, and reaches only the terminal the
     run was started in.
   - **A socket the run listens on.** It could answer when the pause is reached,
     which the run's own status and line say as well.

   Accepted by the maintainer on 2026-12-22 with ``PR_180``, asked for an ok
   for ``main``: "you got my ok".

.. dec:: A step is begun anew where its replay shows that it failed on its answers
   :id: DEC_ANEW_TOLD_BY_THE_REPLAY
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_182
   :supported_by: EVD_REPLAY_TELLS_THE_FAILURES_APART, EVD_RUN_ENDED_OVER_A_LENGTH
   :statement: Agconflo shall begin a failed step anew only in a resume told to with --anew, and only where the step, answered from its record, fails again before any record of the run's tree has grown.

   A resume runs the failed step's script again with the recorded answers
   (``DEC_SCRIPT_REPLAYED_FROM_ITS_RECORD``), asking for none of them, performs
   a call of it that failed again, and what comes of it says which of the two it
   is (``EVD_REPLAY_TELLS_THE_FAILURES_APART``): a step
   whose process died between two answers asks for the next, and one that failed
   on all of them fails again having asked for none. So ``--anew`` can be given
   to every resume after a failure, whatever failed.

   No failure has to be recorded for it: the replay is the failure performed
   again that ``DEC_RUN_ENDING_FAILURE_UNRECORDED`` rests on, and what would
   reopen that decision, a reader of records asking whether a run failed, is not
   needed here.

   The alternatives lose:

   - **The failure recorded, and any resume beginning anew after it.** A script
     mended since is answered from the record and goes on for nothing; it would
     be asked and paid for again, by a resume nobody told to.
   - **The step begun anew without a replay.** After a server that was not there
     the answers it had been given are thrown away, and a script driving
     ``agconflo`` would have to read from a failure's text whether to tell it so.
   - **The step named on the command line.** Only one step of a run is in
     progress, and its path is what a launcher would have to find out.
   - **``answer --anew``.** A run that awaits a person has not failed.

   Accepted by the maintainer on 2026-12-22 with ``PR_182``, asked for an ok
   for ``main``: "you got my ok".

.. dec:: A step begun anew is another activation
   :id: DEC_ANEW_IS_ANOTHER_ACTIVATION
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_182
   :statement: Agconflo shall take a step begun anew as another activation of its instance, numbered and counted as any, the one let go staying spent.

   What bounds a run then bounds it as before. Its answers cost what they cost
   (``FEAT_PRICED_CALLS_BOUNDED``); each request counts toward the budget of the
   activation that made it (``DEC_EVERY_TURN_COUNTED``); and a run held to a
   number of activations is begun anew no oftener than that leaves room for,
   which bounds its requests as well. A workflow the step calls is started in a
   run of its own, records being named by the activation's number
   (``DEC_INVOKED_RECORD_BESIDE_ITS_STEP``).

   The alternatives lose:

   - **The same activation, its requests counted on.** A step that failed at its
     last request would fail at the first of the new ones, which is most steps:
     the limit a script is given is one request where nothing is said.
   - **The same activation with its limit anew.** The limit would bound nothing,
     being given again for each resume, which ``CREQ_HOST_ANSWERS_FROM_RECORD``
     names as a failure, and a workflow it calls would be resumed from the
     record of the run the failed one called.

   Accepted by the maintainer on 2026-12-22 with ``PR_182``, asked for an ok
   for ``main``: "you got my ok".

.. dec:: An activation let go is an event of the record, at version 17
   :id: DEC_LET_GO_RECORDED
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_182
   :statement: Agconflo shall record an activation let go as an event naming it by its number and the call it was performing, its exchanges left as they stand, and write records at version 17.

   ``let_go = "3"`` after the exchanges of activation 3. They are what the run
   sent and was billed for, so what was in the window of each call stays
   answerable and what a resume counts as spent needs no figure of its own.
   Without the event a run ended before the first new answer would be resumed
   with the old ones.

   An engine of version 16 knows no such event: called version 16, a record
   holding one was refused as "'event.3.output' is missing", which tells nobody
   what is wrong. So the version moves, as it did for each event before
   (``DEC_FAILED_ITEM_RECORDED``), and that engine names the version it cannot
   read. A run in progress is gone on with by the engine it was started with.

   The alternatives lose:

   - **The exchanges taken out, and what they cost kept as a number.** What the
     model was sent and why it was asked again would be known to nobody.
   - **Version 17 written only where something was let go.** A run in progress
     could change engines, which no change of the record has allowed for, and two
     engines' records would be read by one.
   - **The failure's text beside it.** The exchanges and the script say it again,
     and a failure that ends a run is not recorded either
     (``DEC_RUN_ENDING_FAILURE_UNRECORDED``).

   Accepted by the maintainer on 2026-12-22 with ``PR_182``, asked for an ok
   for ``main``: "you got my ok".

.. dec:: What is begun anew is the whole step that failed, in the innermost run
   :id: DEC_ANEW_IS_THE_WHOLE_STEP
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_182
   :statement: Agconflo shall begin anew the instance's own step of the innermost run that failed, whatever call of it failed, and leave as it is what its tools have changed.

   Inside an invoked run the steps before it stand, and so does the step that
   invoked it: the run goes on where it failed. A call belongs to the step
   whose script or model made it, and what a call was given is an answer of that
   step's model, so other answers may give it something else.

   The project folder holds what the failed attempt's tools left in it. It is
   what a tool's step performed again after an interruption finds as well
   (``FEAT_TOOL_INTERRUPTED_PERFORMED_AGAIN``), and the record names each call
   made with what it gave. A workflow whose step must not find its own traces
   takes them back in that step, as one that is retried does.

   The alternatives lose:

   - **The failed call alone.** Its step would hand it the same again, and a
     tool's command fails on that as it did.
   - **The step of the run a person started.** On the one workflow that is a
     phase of hours, for one step of minutes.
   - **The folder put back.** The engine knows what it granted and not what in
     it is the workflow's; a copy for each step would be made for all of them.

   Accepted by the maintainer on 2026-12-22 with ``PR_182``, asked for an ok
   for ``main``: "you got my ok".

.. dec:: A step is begun anew only for a failure another answer may help
   :id: DEC_ANEW_ONLY_WHERE_ANSWERS_HELP
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_182
   :supported_by: EVD_REPLAY_TELLS_THE_FAILURES_APART
   :statement: Agconflo shall begin no step anew for a request that brought no answer, but one too long for its models, nor for a failure of the whole run, but a script asking other than its record holds.

   Where a provider refuses a request or cannot be reached, the answers before
   it are good and the next resume goes on from them; the same holds at the
   run's spending limit once it is raised. That inside an invoked run it was a
   request that failed holds for the step that called the run as well, whose
   answers are kept.

   A request too long for every model has grown with what the step was answered,
   so the same step may do with other answers. A script that asks other than its
   record holds was changed since, and today no resume gets such a run past it;
   told to begin the step anew, a resume does.

   **Every failure** was the alternative, and loses: an hour of a step's answers
   would be thrown away for a server that was starting.

   Accepted by the maintainer on 2026-12-22 with ``PR_182``, asked for an ok
   for ``main``: "you got my ok".

.. dec:: A message standard error does not take is lost and nothing else
   :id: DEC_MESSAGE_LOST_NOT_THE_RUN
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_186
   :supported_by: EVD_UNREAD_MESSAGE_PANICKED, EVD_PRINTING_PANICS_BY_THE_LIBRARY
   :statement: Agconflo shall lose a message its standard error does not take and go on without it, to the status it would have ended with.

   A reader that has gone, a full disk and a full pipe that does not block
   refuse a message alike, and none says anything about the run. How it stopped
   is told by its status and its record as well, which whoever still looks at it
   reads. The line told where a signal lets a run go was lost so already
   (``DEC_ASKING_PROCESS_ENDS_BY_ITS_SIGNAL``).

   A reader that is only slow loses nothing: a full pipe that blocks is waited
   for, as before.

   The alternatives lose:

   - **Ended by SIGPIPE**, as ``cat`` is where ``head`` has read enough. Hours of
     a run would stop for a stream that carries none of its result, its
     containers left behind, and by none of ``agconflo``'s statuses.
   - **The panic caught and turned into a status.** The run has ended by then
     where its message failed: the question's answer is not read, and the request
     a model dropped is not sent again.
   - **A status of its own.** It would tell a caller that it stopped reading,
     which it knows, in place of how the run stopped.

   Accepted on 2026-12-23 with ``PR_186``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

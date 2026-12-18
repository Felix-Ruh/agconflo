============================
Performing a tool test cases
============================

How each requirement in ``components/tools`` is to be checked, with cases at
the feature level where the claim is about a whole run or about separate
processes. Results are never written here: they are imported from the test
runner.

A case's id is the path of the Rust test that implements it, uppercased. The
cases live in ``agconflo-runner``'s modules ``grants``, ``project``,
``performer``, ``sandbox`` and ``runner``, in ``agconflo-lua``'s module
``scripted`` for the script host's part, and in ``agconflo-cli``'s
integration test file ``command``, which runs the real binary.

A case about what a container does uses Docker and the image the tests pin by
its digest, ``alpine:3`` as measured in ``evidence/tools``, and fails with a
message naming what is missing when either is (``DEC_TESTS_NEED_DOCKER``).
Every container a case makes carries a label naming the case, and a case
removes its own. The runner's and the tool performer's handling of a step is
checked against a stand-in for the sandbox that answers as told and counts
what it was asked. No case reaches the network or a provider, and every
process a case starts has the providers' key variables removed from its
environment (``RULE_NO_PROVIDER_KEY_FROM_THE_ENVIRONMENT``).

Every failure mode listed in ``components/tools`` is named by the case that
catches it, and where one is caught only in part the case says so.

.. test_case:: A grants file gives what it names
   :id: TEST_GRANTS_READS_WHAT_IT_NAMES
   :verifies: CREQ_GRANTS_READS
   :test_kind: positive
   :coverage: partial

   A grants file naming an image by digest, two folders - one writable, one
   not - the network, all three actions and both limits. What is read gives
   each as written: the folders under their names with their paths joined to
   the file's directory and each one's writability, the network granted, the
   three actions, and the two limits.

   Catches: nothing on its own; it is the control the two cases below are
   read against.

.. test_case:: A grants file saying nothing grants nothing it did not say
   :id: TEST_GRANTS_NARROW_BY_DEFAULT
   :verifies: CREQ_GRANTS_READS
   :test_kind: positive
   :coverage: partial

   A grants file naming its image and one folder, and nothing else. The folder
   is read-only, the network is not granted, no action is allowed, and the
   limits are 60 seconds and 16384 bytes.

   Catches: a folder writable by default, the network granted by a key left
   out, an absent limit read as zero.

.. test_case:: A grants file's paths are read from its own directory
   :id: TEST_GRANTS_PATHS_FROM_THE_FILE
   :verifies: CREQ_GRANTS_READS
   :test_kind: positive
   :coverage: partial

   A grants file two directories below the test's, granting a folder by a
   path going up a level, read by a path from the test's own directory. The
   folder given is the one beside the file's directory, not the one the same
   path names from where the test stands, which exists and differs.

   Catches: a path resolved against the working directory.

.. test_case:: A grants file that cannot be read is refused where the fault is
   :id: TEST_GRANTS_UNREADABLE_REFUSED
   :verifies: CREQ_GRANTS_REFUSES_UNREADABLE
   :test_kind: error_path
   :coverage: full

   Each refused, naming the file: one that does not exist; one that is not
   UTF-8, refused without a panic; one whose TOML is broken on its third line,
   at that line and column; one lacking its image; one with a misspelt key at
   the top, and one with a misspelt key inside a folder's table, each at that
   key; and one allowing an action ``rn``, at that action.

   Catches: a misspelt key passed over, a fault without its place, a panic on
   a file that is not UTF-8, an unknown action name kept.

.. test_case:: An image not pinned by digest is refused
   :id: TEST_GRANTS_TAGGED_IMAGE_REFUSED
   :verifies: CREQ_GRANTS_REFUSES_TAGGED_IMAGE
   :test_kind: error_path
   :coverage: full

   ``alpine``, ``alpine:3``, ``alpine:sha256``, a digest of 63 digits, one of
   65, and one with an uppercase digit are each refused at the image. A name
   with ``@sha256:`` and 64 lowercase digits, and ``sha256:`` with 64, are
   read: the controls, without which a refusal of everything passes.

   Catches: a tag with a digest-like suffix accepted, a digest of the wrong
   length accepted, a bare name accepted.

.. test_case:: A granted folder that is missing, a file, or named as a path is refused
   :id: TEST_GRANTS_BAD_FOLDER_REFUSED
   :verifies: CREQ_GRANTS_REFUSES_BAD_FOLDER
   :test_kind: error_path
   :coverage: full

   A folder whose path does not exist, one whose path is a file, and folders
   named ``a/b``, ``a\b``, ``..``, ``.`` and the empty name are each refused at
   that folder; nothing was created where the missing path points. A folder
   named ``src-2`` at an existing directory is read.

   Catches: a missing folder passed on to be created, a file granted as a
   folder.

.. test_case:: A manifest gives its tools and hands them over as a person's steps
   :id: TEST_PROJECT_READS_TOOLS
   :verifies: CREQ_PROJECT_READS_TOOLS
   :test_kind: positive
   :coverage: full

   A manifest with a script, a person's node type and a ``tools`` table naming
   three node types, one per action. What is read gives each tool with its own
   action, and the behaviours handed to the scripted run name every tool's
   node type and the person's as performed by a person, and give none of them a
   script.

   Catches: a tool left out of what the scripted run is told a person
   performs, the action of one tool given to another.

.. test_case:: A tool the manifest names wrongly is refused at its node type
   :id: TEST_PROJECT_TOOL_FAULTS_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_TOOL_FAULTS
   :test_kind: error_path
   :coverage: full

   Each refused at the node type: a tool with the action ``rum``; a node type
   named under ``scripts`` and ``tools``; one named in ``persons`` and
   ``tools``. The same manifest with each fault removed is read.

   Catches: a misspelt action passed over, a node type performed two ways
   accepted.

.. test_case:: Each action is performed with its own inputs
   :id: TEST_PERFORMER_ACTIONS_PERFORMED
   :verifies: CREQ_PERFORMER_PERFORMS_THE_ACTION
   :test_kind: positive
   :coverage: partial

   In a container with one writable folder: a ``write`` of text to
   ``work/new/dir/a.txt`` makes both folders and the file, whose text on the
   host is the text given, and answers naming the file and its bytes; a
   ``read`` of it answers with the text; a ``run`` of ``ls work/new/dir; exit
   3`` answers with its status line - ``exit status`` and ``3`` composed by a
   space - and ``a.txt`` composed by a line end. The ``write``'s inputs are
   declared in the order ``text``, ``path``.

   Catches: the status line after the output, an input taken by position.

.. test_case:: A file written and read back is the text given, byte for byte
   :id: TEST_PERFORMER_TEXT_KEPT_EXACTLY
   :verifies: CREQ_PERFORMER_PERFORMS_THE_ACTION
   :test_kind: property
   :coverage: partial

   For text of ASCII and wider characters, quotes, dollar signs and backticks,
   with LF, CRLF and lone CR line endings, ending in a line ending or not: a
   ``write`` and then a ``read`` answers with that text, and the file on the
   host holds exactly its bytes. Few cases, since each is two steps in a
   container.

   Catches: text changed on the way.

.. test_case:: A path absolute or reaching a parent folder is refused without asking the sandbox
   :id: TEST_PERFORMER_PATH_REFUSED
   :verifies: CREQ_PERFORMER_REFUSES_PATH
   :test_kind: error_path
   :coverage: full

   Against the stand-in: ``read`` and ``write`` steps given ``/etc/passwd``,
   ``\etc``, ``C:\x``, ``c:x``, ``work/../../etc``, ``work/..`` and ``..\x``
   are each answered with text saying the path was refused, and the stand-in
   was asked nothing. ``work/a..b`` and ``work/.hidden`` are passed on: the
   controls.

   Catches: a parent part found only at the start, only ``/`` treated as a
   separator, the sandbox asked anyway.

.. test_case:: An action that failed is answered with what went wrong
   :id: TEST_PERFORMER_FAILURE_ANSWERED_AS_TEXT
   :verifies: CREQ_PERFORMER_FAILURE_AS_TEXT, CREQ_PERFORMER_GIVES_STATUS_APART
   :test_kind: error_path
   :coverage: full

   In a container: a ``read`` of a file that does not exist answers with text
   naming the read and what the container printed, not with nothing; a
   ``write`` into a folder granted read-only answers the same way. Against the
   stand-in, a ``read`` step given no ``path`` answers with text naming the
   missing input, and the stand-in was asked nothing. A ``run`` step given no
   ``command``, or one holding a NUL character, is answered with one text and
   no status apart: no command ran.
   None of them fails the node.

   Catches: a failed read answered with nothing, a missing input failing the
   node or panicking, parts for a command that did not run.

.. test_case:: The engine's failure is passed back and not answered as text
   :id: TEST_PERFORMER_ENGINE_FAILURE_PASSED
   :verifies: CREQ_PERFORMER_PASSES_ENGINE_FAILURE
   :test_kind: error_path
   :coverage: full

   The stand-in reports an engine failure for a ``run`` step and for a
   ``read`` step. Each is handed back as the engine's failure with its
   message, and no text for the step.

   Catches: the engine's message answered as the step's text.

.. test_case:: A path and text are never read as shell
   :id: TEST_SANDBOX_PATHS_AND_TEXT_NOT_SHELL
   :verifies: CREQ_SANDBOX_PATHS_AS_ARGUMENTS
   :test_kind: error_path
   :coverage: full

   A write to a file named ``a'; touch pwned; '`` makes a file of exactly that
   name, and no ``pwned``. A write of 300000 bytes - past the 131072 one
   argument may hold on Linux - arrives whole.

   Catches: a path quoted into a command, text passed as an argument.

.. test_case:: A step reaches only what its container was granted
   :id: TEST_SANDBOX_CONFINED_TO_GRANTS
   :verifies: CREQ_SANDBOX_LOCKED_DOWN
   :test_kind: error_path
   :coverage: partial

   A container granted one folder read-only and one writable, beside a third
   folder not granted. ``rm -rf`` of the read-only folder fails and it is
   unchanged; ``rm -rf /`` leaves the read-only and the ungranted folders
   unchanged and the writable one emptied, which the grant allows. The step's
   effective capabilities in ``/proc/self/status`` are zero. Without the
   network granted, ``/sys/class/net`` lists only ``lo``; with it granted and
   asked for, it lists another as well - the control. The container's mounts
   are the two granted
   folders and nothing else.

   Catches: a folder mounted writable that was granted read-only, the
   engine's default network left on, a host path mounted that the grants do
   not name.

.. test_case:: A step that kills everything it can leaves the container running
   :id: TEST_SANDBOX_OWN_PROCESS_SURVIVES
   :verifies: CREQ_SANDBOX_LOCKED_DOWN
   :test_kind: error_path
   :coverage: partial

   A step running ``kill -KILL -1; kill -KILL 1``, then a step running
   ``echo alive``, which answers ``alive`` with status 0.

   Catches: the container's own process run as the step's user.

.. test_case:: A step run as root leaves the container running and nothing of its own
   :id: TEST_SANDBOX_ROOT_STEP_CLEANED_UP
   :verifies: CREQ_SANDBOX_LOCKED_DOWN
   :test_kind: error_path
   :coverage: partial

   A sandbox whose steps run as root, whoever runs the test. A step answers
   0 and 0 for its user and group, no effective capability, and a refused
   ``chown``. A step leaves ``sleep 40 &`` and a double fork of ``sleep 50``
   ignoring TERM and HUP; the next lists the container's processes: two of
   ``nobody``'s, the first of them process 1, and the rest root's with no
   sleep among them. A step running ``kill -KILL -1; kill -KILL 1`` is then
   followed by ``echo alive``, which answers ``alive`` with status 0.

   Catches: the container's own process run as root beside a root step,
   which the cleanup after each step then kills. Its steps run as root on
   any host, so continuous integration, whose tests do not run as root,
   checks what ``DEC_CONTAINER_OWN_USER_APART`` does for a person who is.

.. test_case:: A step runs as the person's user
   :id: TEST_SANDBOX_STEP_USER
   :verifies: CREQ_SANDBOX_STEP_USER
   :test_kind: positive
   :coverage: partial

   A step running ``id -u; id -g`` answers the user and group of the test's
   own process on Linux, root included, and 1000 and 1000 elsewhere. On Linux
   a file the step writes into a writable folder belongs on the host to the
   test's user.

   Catches: root, for a person who is not. It checks the property
   ``CREQ_SANDBOX_STEP_USER`` states through the user
   ``DEC_STEP_USER_ROOT_INCLUDED`` picks: the test's own on Linux, which is
   not root on CI, and 1000 elsewhere. Where the tests run as root it also
   fails when the step cannot write in the folder the test made
   (``EVD_ROOT_FOLDER_CLOSED_TO_1000``).

.. test_case:: A process's user and group are read from its status file
   :id: TEST_SANDBOX_USER_FROM_STATUS
   :verifies: CREQ_SANDBOX_STEP_USER
   :test_kind: positive
   :coverage: partial

   Texts shaped as ``/proc/self/status`` is, with ``Uid`` and ``Gid`` lines of
   four tab-separated ids whose real and effective ids differ, among lines
   such as ``Umask`` and ``NSpgid`` that begin alike: what is read is the
   effective user and group. A text lacking either line is read as none.

   Catches: the lines of the status file misread.

.. test_case:: Containers a killed run left are removed and no others
   :id: TEST_SANDBOX_LEFTOVERS_REMOVED
   :verifies: CREQ_SANDBOX_REMOVES_LEFTOVERS
   :test_kind: error_path
   :coverage: full

   A running container and a stopped one labelled with a record file's path,
   and a running one labelled with another record file's. Making a container
   for the first record file removes both of its own and leaves the other's
   running.

   Catches: only stopped containers removed, containers of other record files
   removed.

.. test_case:: A command past its time is ended with what it printed
   :id: TEST_SANDBOX_TIME_LIMIT
   :verifies: CREQ_SANDBOX_TIME_LIMIT
   :test_kind: error_path
   :coverage: full

   Under a limit of two seconds, ``echo started; sleep 30; echo never`` is
   handed back in under ten seconds with ``started`` and not ``never``, and
   the status 137; a step after it lists no ``sleep 30`` among the
   container's processes.

   Catches: the limit kept on the host, output lost when a command is ended.

.. test_case:: Nothing a step started is running after it
   :id: TEST_SANDBOX_NOTHING_LEFT_RUNNING
   :verifies: CREQ_SANDBOX_NOTHING_LEFT_RUNNING
   :test_kind: error_path
   :coverage: full

   A step running ``sleep 40 &``, a double fork of ``sleep 50`` ignoring TERM
   and HUP, and ``echo ok``. The next step lists the container's processes:
   the user process 1 runs as has two, no other user's is a sleep, and none
   is a zombie.
   A third step runs, so the container's own process lived through it.

   Catches: a background process left, the container's own process killed by
   the cleanup.

.. test_case:: Output past its limit keeps both ends and says what was cut
   :id: TEST_SANDBOX_OUTPUT_KEEPS_BOTH_ENDS
   :verifies: CREQ_SANDBOX_OUTPUT_LIMIT
   :test_kind: error_path
   :coverage: full

   Under a limit of 100 bytes, outputs of 99, 100, 101 and 1000 bytes. The
   first two are handed back whole. The others are handed back as their first
   50 and last 50 bytes around a line naming 1 and 900 bytes cut. A 1000-byte
   output with a two-byte character across each cut is handed back as text,
   the broken characters replaced.

   Catches: the count of bytes cut wrong, output cut through a character and
   failing, output exactly at the limit cut.

.. test_case:: The engine's own failure is told apart from a command's status
   :id: TEST_SANDBOX_ENGINE_FAILURE_APART
   :verifies: CREQ_SANDBOX_ENGINE_FAILURE_APART
   :test_kind: error_path
   :coverage: full

   A sandbox whose ``docker`` is pointed by ``DOCKER_HOST`` at a closed port
   reports the engine's failure with its message on making a container. A
   container removed from outside between two steps reports the engine's
   failure on the second. Commands exiting 1 and 125 are handed back as those
   statuses with their output - the controls.

   Catches: an unreachable engine reported as a command exiting 1, a command's
   own 125 reported as the engine's failure.

.. test_case:: A container is removed however its call ends
   :id: TEST_SANDBOX_REMOVED_AT_THE_END
   :verifies: CREQ_SANDBOX_REMOVED_AT_THE_END
   :test_kind: error_path
   :coverage: partial

   A sandbox let go after one step, one let go by an early return, and one
   whose owner panics after a step, the panic caught: after each, no container
   with its label exists.

   Catches: a panic or an early return skipping the removal. That a run
   awaiting a person removes its container is
   ``TEST_RUNNER_TOOL_STEPS_END_TO_END``'s.

.. test_case:: An image absent or lacking sh or timeout is reported without a pull
   :id: TEST_SANDBOX_IMAGE_NOT_READY
   :verifies: CREQ_SANDBOX_IMAGE_READY
   :test_kind: error_path
   :coverage: partial

   An image digest present nowhere is reported absent, naming it, and is not
   listed by ``docker image ls`` afterwards. An image imported from an empty
   archive is reported lacking ``sh``; one committed from the pinned image
   with ``timeout`` removed is reported lacking ``timeout``; both are made
   without the network and removed after. The pinned image is ready - the
   control.

   Catches: an image lacking timeout accepted. The image pulled when absent is
   caught only in part: a digest a registry holds would need the network, and
   one present nowhere fails a pull too; the case asserts the report is the
   absence, not a registry's error.

.. test_case:: A run's tool steps are performed and answered, wherever the run was started
   :id: TEST_RUNNER_PERFORMS_TOOL_STEPS
   :verifies: CREQ_RUNNER_PERFORMS_TOOLS
   :test_kind: positive
   :coverage: full

   Against the stand-in: a workflow whose first instance is followed by a ``read``
   tool, a ``run`` tool, a script and a person's step. Started, the run
   awaits the person with the script's output built on both tools' answers,
   having asked the stand-in twice. A record awaiting the ``run`` step,
   resumed, performs it and goes on to the person.

   Catches: a tool step handed back to the person, only the first awaited
   tool step performed.

.. test_case:: A tool step's answer is its output exactly
   :id: TEST_RUNNER_TOOL_TEXT_IS_THE_OUTPUT
   :verifies: FEAT_PERSON_TEXT_IS_THE_OUTPUT
   :test_kind: property
   :coverage: partial

   For any text the stand-in answers a tool step with - ASCII and wider,
   empty, with each kind of line ending - the step's output renders as that
   text and has the type its node type declares.

.. test_case:: A tool step recorded is not performed again on resume
   :id: TEST_RUNNER_RECORDED_TOOL_STEP_NOT_REPEATED
   :verifies: FEAT_RESUME_REPEATS_NO_OUTPUT
   :test_kind: error_path
   :coverage: partial

   A run through two tool steps to a person's step, then resumed from its
   file against a fresh stand-in: the stand-in is asked nothing, and the run
   awaits the same person's step.

.. test_case:: Tool steps count against the run's budget
   :id: TEST_RUNNER_TOOL_STEPS_COUNT_AGAINST_BUDGET
   :verifies: FEAT_RUN_BUDGET_STOPS
   :test_kind: error_path
   :coverage: partial

   A model stub on the loopback interface that calls a tool in every answer,
   under a budget of five: the run ends as having exceeded its budget of
   five, the stand-in having been asked fewer than five times.

.. test_case:: A model's call to a tool is performed and the model goes on with it
   :id: TEST_RUNNER_MODEL_CALLS_A_TOOL
   :verifies: FEAT_YIELD_CALL_PERFORMED
   :test_kind: positive
   :coverage: partial

   A model stub that calls a ``read`` tool twice, then answers with a sentence:
   the stand-in is asked for both reads with the paths the stub gave, the
   stub's third request holds both answers, and the run completes with its
   sentence.

.. test_case:: A run with tools and no readable grants is refused and takes nothing
   :id: TEST_RUNNER_REFUSES_WITHOUT_GRANTS
   :verifies: CREQ_RUNNER_REFUSES_WITHOUT_GRANTS
   :test_kind: error_path
   :coverage: full

   A start, a resume and an answer of a manifest naming a tool, each given no
   grants, and a start given a grants file that cannot be read: each is
   refused, no record file and no lock file exist afterwards, and the
   stand-in was asked nothing. The same manifest without its tool starts with
   no grants - the control.

   Catches: missing grants found at the first tool step, the record file
   taken before the grants are read.

.. test_case:: Every tool the grants do not provide for is named before the run starts
   :id: TEST_RUNNER_REFUSES_UNGRANTED
   :verifies: CREQ_RUNNER_REFUSES_UNGRANTED
   :test_kind: error_path
   :coverage: full

   Against the stand-in: a manifest with two tools whose actions the grants do
   not allow is refused naming both; a ``read`` tool whose node type declares
   no ``path`` is refused naming it; the stand-in reporting the image not
   ready refuses the run with its report. None takes the record file. A
   ``read`` tool declaring ``path``, its image ready, starts - the control.

   Catches: only the first ungranted tool named.

.. test_case:: An engine's failure stops the run awaiting the step, resumable either way
   :id: TEST_RUNNER_ENGINE_FAILURE_LEAVES_THE_STEP
   :verifies: CREQ_RUNNER_ENGINE_FAILURE_STOPS
   :test_kind: error_path
   :coverage: full

   The stand-in reports an engine failure at a ``run`` step. The run stops
   awaiting that step with the failure beside it, and its file holds the
   record awaiting it. Resumed against a stand-in that answers, the step is
   performed and the run goes on; answered by text instead, from a copy of the
   same record, the text is the step's output.

   Catches: the run ended as a failed node, the engine's failure dropped.

.. test_case:: A check reports what would refuse a run's tools and makes no container
   :id: TEST_RUNNER_CHECK_REPORTS_TOOLS
   :verifies: CREQ_RUNNER_CHECKS_TOOLS
   :test_kind: error_path
   :coverage: full

   Against the stand-in: a check of a manifest naming a tool, without grants,
   reports that grants are needed; with grants not allowing its action,
   reports the tool; with the stand-in reporting the image not ready, reports
   that. The stand-in was asked whether the image is ready and never for a
   container.

   Catches: a check that reports nothing about tools, a check that makes the
   run's container.

.. test_case:: A run's tools are performed in a container and it is gone when the run awaits
   :id: TEST_RUNNER_TOOL_STEPS_END_TO_END
   :verifies: FEAT_TOOL_PERFORMED
   :test_kind: positive
   :coverage: partial

   With Docker: a workflow writing a file in a granted folder, running
   ``cat`` on it, and stopping at a person's step. The file is on the host,
   the person's step was given the ``run`` step's output with status 0, and
   no container with the record file's label exists once the run awaits.

.. test_case:: The grants file typed is used by every command
   :id: TEST_COMMAND_GRANTS_HANDED_ON
   :verifies: CREQ_COMMAND_READS_GRANTS
   :test_kind: positive
   :coverage: full

   With Docker: ``check``, ``run``, ``answer`` and ``resume`` of a workflow
   with a ``read`` tool, each with ``--grants``, exit as a check with no
   finding, a run awaiting a person having read the file, an answer
   completing, and a resume of the completed record; ``run`` without
   ``--grants`` exits 4 naming the grants.

   Catches: the grants dropped for one command.

.. test_case:: A step left by the engine's failure is printed with the failure beside it
   :id: TEST_COMMAND_ENGINE_FAILURE_TOLD
   :verifies: CREQ_COMMAND_TELLS_ENGINE_FAILURE
   :test_kind: error_path
   :coverage: full

   With Docker: a run whose ``run`` step sleeps for five seconds has its
   container removed from outside while it sleeps. The command exits 3,
   prints the awaited step to standard output and nothing else there, and
   names the engine's failure and ``resume`` on standard error.

   Catches: a status of its own, the failure on standard output.

.. test_case:: A tool step interrupted by a killed run is performed once more, alone
   :id: TEST_COMMAND_KILLED_TOOL_STEP_PERFORMED_ALONE
   :verifies: FEAT_TOOL_INTERRUPTED_PERFORMED_AGAIN
   :test_kind: error_path
   :coverage: full

   With Docker: a ``run`` step appends ``start`` to a file in a writable
   folder, sleeps five seconds, and appends ``end``. The command is killed
   once ``start`` is written, then the run resumed. The file ends as
   ``start``, ``start``, ``end``: the interrupted performance never wrote its
   ``end``, since its container was removed before the step was performed
   again.

.. test_case:: A run's tool deleting everything changes nothing outside its grant
   :id: TEST_COMMAND_TOOL_KEPT_TO_ITS_GRANT
   :verifies: FEAT_TOOL_KEPT_TO_ITS_GRANT
   :test_kind: error_path
   :coverage: partial

   With Docker: a run whose ``run`` step is given ``rm -rf /work/* /`` as its
   argument, with one folder granted read-only, one writable, and a third
   beside them not granted. The read-only and the ungranted folders are
   unchanged, the writable one is empty, and the run completes with the step's
   status in its result.

.. test_case:: Texts composed for the awaited step become its output and read back the same
   :id: TEST_SCRIPTED_COMPOSED_ANSWER_BECOMES_OUTPUT
   :verifies: CREQ_HOST_TAKES_TEXTS_COMPOSED
   :test_kind: property
   :coverage: partial

   In ``agconflo-lua``: for any texts composed up to three deep, every text
   and separator of any characters, a person's step of a reviewed draft
   answered with them. The run completes; the step's output has their shape,
   each text exactly and every context of the step's declared type, and
   renders as the texts joined; a run resumed from the record after the
   answer completes with the same shape.

   Catches: the shape flattened, a text changed on the way, a context from a
   fresh source (the run would refuse it and the step fail). Revert proof:
   the texts joined into one text, rendering the same, fail it.

.. test_case:: Texts composed are refused for a router's step and for a step not awaited
   :id: TEST_SCRIPTED_COMPOSED_ANSWER_REFUSED
   :verifies: CREQ_HOST_TAKES_TEXTS_COMPOSED
   :test_kind: error_path
   :coverage: partial

   In ``agconflo-lua``: texts composed for a router's step a person performs
   are refused as text for a router, for an instance whose step the run does
   not await as not awaited, naming the step it does offer, and for a run
   that has ended as not awaited with none offered. Each refusal runs no
   script - the closing one fails if it runs - and hands over no record.

   Catches: texts composed taken for a router's step.

.. test_case:: Texts composed with too few identifiers left fail the step
   :id: TEST_SCRIPTED_COMPOSED_ANSWER_EXHAUSTED_SOURCE
   :verifies: CREQ_HOST_TAKES_TEXTS_COMPOSED
   :test_kind: error_path
   :coverage: partial

   In ``agconflo-lua``: a record whose source has two identifiers left,
   answered with the five contexts a run step's output takes. The step fails
   with the source exhausted, no output is reported and no record handed
   over; the same answer to the record as it was completes.

   Catches: an exhausted source met with a panic, or a half-made output
   reported.

.. test_case:: A run step's answer is its status line and its output, rendered as one text was
   :id: TEST_PERFORMER_RUN_STATUS_APART
   :verifies: CREQ_PERFORMER_GIVES_STATUS_APART
   :test_kind: property
   :coverage: partial

   Against the stand-in, for any status and any output - ASCII and wider,
   quotes, every kind of line ending, empty included: a ``run`` step's answer
   is its status line, ``exit status`` and the status composed by a space,
   and the output, composed by a line end. Made into contexts as the script
   host makes them, it renders as ``exit status``, the status, a line end and
   the output, the text a run step was answered with before.

   Catches: the status only inside a text, a rendering that changed.

.. test_case:: A script reads a run step's status and output as parts
   :id: TEST_RUNNER_SCRIPT_READS_STATUS_APART
   :verifies: CREQ_RUNNER_PERFORMS_TOOLS, FEAT_TOOL_STATUS_APART
   :test_kind: positive
   :coverage: partial

   Against the stand-in answering status 3 and ``out``: a workflow whose
   ``run`` step is read by a script taking the status line's second part and
   the output apart. The run completes with ``3`` and ``out``, the stand-in
   asked once for the command.

   Catches: the status only inside a text. It fails on the engine before
   this change, the script finding no parts; revert proof: the run step
   answered with one text again.

.. test_case:: A run step a person answers by hand has no status apart
   :id: TEST_RUNNER_HAND_ANSWERED_RUN_HAS_NO_STATUS
   :verifies: CREQ_RUNNER_PERFORMS_TOOLS
   :test_kind: error_path
   :coverage: partial

   Against a stand-in whose engine fails: the run is left awaiting its
   ``run`` step with the engine's failure, and a person answers it with the
   text a run step renders as. The run goes on, and the script reading the
   step finds no parts and reads the text whole.

   Catches: a hand answer read as a status no command gave, or a reader that
   fails the run where an output has no parts - as a record made before
   runs had parts has none.

.. test_case:: A model calling a run tool is shown what it was shown before
   :id: TEST_RUNNER_MODEL_SEES_RUN_AS_BEFORE
   :verifies: FEAT_TOOL_STATUS_APART
   :test_kind: positive
   :coverage: partial

   A model stub on the loopback interface calls a ``run`` tool the stand-in
   answers with status 3 and ``out``, then answers ``done``. The stub's
   second request holds one tool message for that call, whose content is
   ``exit status 3``, a line end, ``out`` and a line end, byte for byte.

   Catches: a rendering that changed, the status line or the output sent as
   messages of their own. It passes before the change as after it.

.. test_case:: A model's run call read back from the record is shown as it was
   :id: TEST_RUNNER_MODEL_SEES_REPLAYED_RUN_AS_BEFORE
   :verifies: FEAT_TOOL_STATUS_APART
   :test_kind: positive
   :coverage: partial

   A model stub calls a ``run`` tool the stand-in answers with status 3 and
   ``out``, then a node type a person performs, then answers ``done``. The
   run stops awaiting the person in the middle of the model's activation; the
   person's answer replays that activation from the record. The stub's third
   request holds the run call's message, ``exit status 3``, a line end,
   ``out`` and a line end, and the person's ``ok``, in that order.

   Catches: a composed call output read back from the record and sent as
   something else, or as several messages.

.. test_case:: A script reads a command's exit status through the command line
   :id: TEST_COMMAND_SCRIPT_READS_EXIT_STATUS
   :verifies: FEAT_TOOL_STATUS_APART
   :test_kind: positive
   :coverage: partial

   With Docker: ``agconflo run`` of a workflow whose ``run`` step runs
   ``echo hi; exit 7`` and whose script reads the step's status line's
   second part and its output. The command exits 0 and prints ``7``, a bar
   and ``hi``.

   Catches: the status only inside a text, where a person meets it.

.. test_case:: A tool entry's command and named parameters are read as written
   :id: TEST_PROJECT_READS_FIXED_COMMAND
   :verifies: CREQ_PROJECT_READS_FIXED_COMMAND
   :test_kind: positive
   :coverage: full

   A manifest whose ``read`` tool names no command, whose ``save`` fixes
   `` true `` with no arguments, and whose ``exec`` fixes a command naming
   ``path`` and then ``command``. ``fetch`` fixes nothing; ``save`` fixes
   `` true ``, its spaces kept, with no argument; ``exec`` fixes its command
   as written with ``path`` first, and is a run tool.

   Catches: the arguments sorted or read as a set (``command`` sorts
   first); the command trimmed. A command unescaped twice is caught only for
   the quotes the case's command holds.

.. test_case:: A command for a read or write tool and arguments without a command are refused
   :id: TEST_PROJECT_FIXED_COMMAND_FAULTS_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_FIXED_COMMAND
   :test_kind: error_path
   :coverage: full

   A ``read`` tool fixing a command with arguments, and a ``write`` tool
   fixing one, are each refused at the command's value, naming the tool and
   its action in a sentence that says only a run tool runs a command. A run
   tool naming arguments and no command is refused at the arguments,
   naming the tool. Arguments that are not a list, a command that is not a
   string, and a misspelt key are each refused as a manifest fault. With
   each fault removed the manifest reads.

   Catches: a read tool's command run; arguments without a command
   ignored.

.. test_case:: A fixed command is handed its named inputs in order and none of them is shell
   :id: TEST_PERFORMER_FIXED_COMMAND_PERFORMED
   :verifies: CREQ_PERFORMER_RUNS_FIXED_COMMAND, CREQ_SANDBOX_ARGUMENTS_APART
   :test_kind: property
   :coverage: full

   With Docker: ``printf '[%s]\n' "$@"; exit 4`` fixed with ``pattern`` and
   then ``folder``, the step given ``folder`` first as ``-n`` and
   ``pattern`` as a text holding a quote, a semicolon, ``$(...)``,
   backticks and ``-e``. The answer is the status line with ``4``, then the
   pattern and ``-n`` in brackets, in that order. Then eight texts of the
   kind ``any_text`` makes, each handed to ``printf '%s' "$1"``, come back
   as given.

   Catches: the inputs taken in the order the step holds them; a value
   spliced into the command's text; the arguments taken by the wrapper.

.. test_case:: A fixed command's step lacking an input or given a NUL runs nothing and says so
   :id: TEST_PERFORMER_FIXED_COMMAND_FAILURE_ANSWERED_AS_TEXT
   :verifies: CREQ_PERFORMER_RUNS_FIXED_COMMAND, CREQ_PERFORMER_FAILURE_AS_TEXT
   :test_kind: error_path
   :coverage: full

   Against a stand-in: a step given only ``pattern`` of ``pattern`` and
   ``folder`` is answered "the run step was not given its folder, so
   nothing was done", and one whose ``folder`` holds a NUL is answered with
   that, naming the folder; neither asks the stand-in for anything. A
   ``folder`` composed of two parts is handed over as its whole rendering.
   The engine's failure is passed on as such, after one step asked for.

   Catches: a NUL character passed on; an input held as its first part
   only.

.. test_case:: A model's call of a fixed tool runs the fixed command with its value
   :id: TEST_RUNNER_MODEL_CALLS_A_FIXED_TOOL
   :verifies: FEAT_TOOL_COMMAND_FIXED, CREQ_PERFORMER_RUNS_FIXED_COMMAND
   :test_kind: positive
   :coverage: partial

   A model stub on the loopback interface calls ``fetch``, whose command
   is fixed with ``path``, with ``notes/$(echo INJECTED) -n``, then
   answers. Granted ``read`` alone, the run is refused for ``fetch``, which
   would run. Granted ``run``, the run completes with the answer; the
   stand-in was asked for the fixed command with that value as its one
   argument, and the stub's second request holds the step's status line.

   Catches: a fixed tool granted as the read its node type resembles; the
   model's value taken as the command.

.. test_case:: A fixed tool naming a parameter its node type lacks or leaving one out is refused
   :id: TEST_RUNNER_FIXED_TOOL_PARAMETERS_REFUSED
   :verifies: CREQ_RUNNER_REFUSES_UNPASSED_PARAMETER, CREQ_RUNNER_REFUSES_UNGRANTED, CREQ_RUNNER_CHECKS_TOOLS
   :test_kind: error_path
   :coverage: full

   ``exec``, whose node type declares ``command``, fixes a command naming
   ``path``: a check finds both the parameter it lacks and the one it
   leaves out, in one list, the second told in a sentence naming the tool
   and the parameter. A run is refused with the same two before the record
   file is taken. Naming nothing leaves ``command`` out alone, and naming
   ``command`` is found to be right.

   Catches: the parameter dropped at the step; only the first fault named.

.. test_case:: A fixed command runs through the command line with a value that is never shell
   :id: TEST_COMMAND_FIXED_COMMAND_END_TO_END
   :verifies: FEAT_TOOL_COMMAND_FIXED, FEAT_TOOL_COMMAND_FIXED_REFUSED
   :test_kind: positive
   :coverage: partial

   With Docker: ``agconflo check`` of a workflow whose ``run`` step fixes
   ``printf "[%s]" "$1"`` finds nothing, and ``agconflo run`` with a brief
   holding a quote, ``touch`` in ``$(...)`` and in backticks and ``-n``
   exits 0 and prints the status line and the brief in brackets, with none
   of the three files made in the writable folder. Naming ``path`` instead,
   ``check`` says the node type declares no parameter ``path`` and names no
   argument ``command``, and ``run`` exits 4 having made no record.

   Catches: a value spliced into the command's text, where a person meets
   it.

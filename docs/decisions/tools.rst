======================================
Decisions about a tool a model can use
======================================

How a node type reaches the world outside the engine - reading a file,
writing one, running a command - as ``STKH_TOOLS_AS_NODES`` asks, and how what
it can change is kept to what the person running the workflow granted, as
``STKH_TOOLS_CONFINED`` asks: what performs a tool, where a workflow says which
node types are tools and a person says what they may do, what confines them,
and what a person is told when a tool could not be performed.

Thirty-six rest on measurements recorded in ``evidence/tools`` and beside it.
The other thirteen are judgements between the alternatives each names. Four
of the forty-nine are superseded by later ones, and say so.

What they do not settle is named here. Nothing below decides a tool reached
through MCP, a tool of any kind but the three actions, a network reachable
only in part, or a file that is not text. Each is one
more action, or one more field of a grant, of the shape these decisions give,
and waits for a workflow that needs it. Nothing decides how a person reviews
what a tool changed inside a writable grant; ``STKH_TOOLS_CONFINED`` allows
any change there, mistakes included; ``RULE_GRANT_NO_CHECKOUT`` has an agent
grant a copy.

.. dec:: A tool is a node type the runner performs as it would hand a person the step
   :id: DEC_TOOL_PERFORMED_BY_THE_RUNNER
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :supported_by: EVD_ANSWER_COST_FLAT, EVD_CALL_ANSWER_COST_LINEAR
   :statement: Agconflo shall perform a tool as a node type whose activations the runner is handed as a person's step and answers with the text the tool produced.

   ``DEC_PERSON_NAMED_BY_CALLER`` takes which node types a person performs from
   the caller, and its body says the engine cannot tell whether whoever answers
   is a person and does not try. A tool is one more thing the caller answers a
   step with. Everything a step already is comes with it: the tool's output is
   an output of the run, recorded, counted against the budget
   (``DEC_BUDGET_COUNTS_ACTIVATIONS``), and never performed again once
   recorded; a model calls a tool as it calls any node type its instance
   declares (``DEC_CALL_IS_AN_ACTIVATION``); and a node's script keeps
   touching nothing outside the run, as ``DEC_HOST_FUNCTIONS_CONTEXT_API``
   has it.

   Answering from outside the run replays its record each time, and measured
   that costs nothing that matters: 150 answers to a chain of steps took 50 to
   61 ms each, process start included (``EVD_ANSWER_COST_FLAT``), and 40
   answers to one model's calls took 59 to 106 ms, the record growing by about
   2.8 kB a call (``EVD_CALL_ANSWER_COST_LINEAR``).

   Host functions a script calls - ``host.run``, ``host.write`` - were the
   alternative. A file written or a command run from inside a script happens
   inside an activation, which an interruption repeats whole
   (``EVD_WORK_INSIDE_AN_ACTIVATION_REPEATS``), outside the budget, and
   recorded nowhere unless the record gains a kind of entry of its own - the
   shape ``DEC_PERSON_PERFORMS_AN_ACTIVATION`` rejected for a person on the
   same measurement.

.. dec:: Which node types are tools, and what each does, is named in the manifest
   :id: DEC_TOOLS_NAMED_IN_THE_MANIFEST
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :statement: Agconflo shall take the node types a tool performs, and the action each performs, from the manifest, beside its scripts and the node types a person performs.

   What a node type does is part of what the workflow is: a type called
   ``run_tests`` means running a command, whoever runs the workflow. The
   manifest already says what performs every other type - a script or a person
   (``DEC_RUN_FROM_A_MANIFEST``) - and a tool is one more answer to the same
   question.

   The grants file was the alternative, and the first form of this plan. A
   workflow handed to someone else would then not run until they wrote grants
   that also said what its node types mean, and a grants file would be tied to
   the one workflow it was written for. What the person decides - whether a
   tool may do what it does - stays theirs, in the grants
   (``DEC_GRANTS_IN_A_FILE_OF_THEIR_OWN``).

   A node type named as more than one of a script's, a person's and a tool's is
   refused, since which of them performs it would otherwise be decided by the
   order the runner happens to ask in.

.. dec:: A tool reads a file, writes one, or runs a command
   :id: DEC_THREE_TOOL_ACTIONS
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :statement: Agconflo shall give a tool one of three actions, read taking a path, write taking a path and text, and run taking a command, each from the node type's parameter of that name.

   Three are what a model needs to work on a project in a folder: look at it,
   change it, and build or test it. ``read`` gives the file's text; ``write``
   gives a line naming the file and how many bytes were written; ``run`` gives
   a line with the command's exit status and then everything it printed,
   standard output and standard error together as they were printed. The
   status comes first so that an output cut to its limit never hides it.

   Taking the inputs from parameters of fixed names keeps a tool node type an
   ordinary declaration (``STKH_NO_PRIVILEGED_TYPES``): its description and
   parameters are what a model is offered (``DEC_TOOLS_OFFERED_AS_CONTEXTS``),
   and a type lacking the parameter its action needs is refused before the run
   starts. A mapping from action inputs to parameter names in the manifest was
   the alternative; it costs a table per tool for a freedom no workflow has
   asked for.

   ``run`` alone would do everything the other two do. They are kept because
   a grant can allow ``read`` without ``run``, and a model reading a file
   through ``cat`` would be granted everything a shell can do.

.. dec:: What a run's tools may do is read from a grants file of its own
   :id: DEC_GRANTS_IN_A_FILE_OF_THEIR_OWN
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :statement: Agconflo shall read what a run's tools are granted, the image, folders, network, actions and limits, from a grants file named when the run is asked for, apart from its manifest.

   ``STKH_TOOLS_CONFINED`` makes the grant the person's, made when they run the
   workflow, and neither the workflow's nor the model's. A grant inside the
   manifest would arrive with a workflow downloaded from anyone, written by
   its author. It is apart from the model mapping too, as that is apart from
   the manifest (``DEC_MODELS_IN_A_FILE_OF_THEIR_OWN``): which models a
   machine reaches and what a tool may touch on it are two questions, and a
   person may keep one answer for several workflows and change the other.

   The file is asked for on every start, resume and answer of a run whose
   manifest names a tool, and whatever it grants then is what holds. A person
   narrowing a grant between two steps is doing what the goal gives them the
   right to do.

   The limits are the seconds a command may run and the bytes of output a step
   gives back, 60 and 16384 unless the file says otherwise. A command a small
   model makes up can run for ever - ``yes``, a server, ``find /`` - and
   output it cannot use costs the whole of its window.

.. dec:: A grant is read-only and offline unless it says otherwise
   :id: DEC_GRANTS_NARROW_BY_DEFAULT
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :supported_by: EVD_CONTAINER_CONFINES_TO_MOUNTS
   :statement: Agconflo shall mount a granted folder read-only and give a run's tools no network unless the grants file marks that folder writable or grants the network.

   A read-only mount refused ``rm -rf``, and a writable one was emptied through
   the same container on the host (``EVD_CONTAINER_CONFINES_TO_MOUNTS``): the
   container keeps everything it was not given and nothing it was. A folder
   is therefore given for writing only by a line saying so, and forgetting that
   line fails safe.

   The network is off for the same reason, and for one of its own: with it, a
   command a model makes up can fetch and run anything, which no grant of
   folders describes.

.. dec:: The image is named by its digest and never pulled
   :id: DEC_IMAGE_BY_DIGEST_NEVER_PULLED
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :supported_by: EVD_PULL_NEVER_REFUSES_ABSENT, EVD_CONTAINER_START_COST
   :statement: Agconflo shall refuse a grants file naming its image by anything but a digest or an image id, and refuse to start a run whose image is not present, without pulling it.

   An image is what a tool can run, so it is part of the grant, and a tag can
   be moved to another image between two runs without the grants file
   changing. A digest cannot, and an image id names one built locally.

   Whether it is present is found in about 140 ms without anything run in it
   (``EVD_CONTAINER_START_COST``), so it is checked before the run starts,
   with the ``sh`` and ``timeout`` every step needs. Pulling on demand was the
   alternative: it uses the network nobody granted, midway through a run, and
   what arrives is whatever the registry holds that day.

.. dec:: A run's tool steps are performed in one container for each time the run is asked for
   :id: DEC_ONE_CONTAINER_PER_CALL
   :dec_status: superseded
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :supported_by: EVD_EXEC_COST, EVD_CONTAINER_START_COST, EVD_CONTAINER_OUTLIVES_ITS_CLIENT
   :statement: Agconflo shall perform the tool steps of one start, resume or answer of a run in one container, made at its first tool step, labelled with the run's record file, and removed when it stops.

   A command run in a container already running costs about 160 ms
   (``EVD_EXEC_COST``), and starting a container and removing it again adds
   about 500 ms (``EVD_CONTAINER_START_COST``). A model working on a project
   makes tens of calls, and one container for the steps of one call to the
   runner pays the second cost once rather than on every step.

   One container for the whole run was the alternative. A run is resumed in
   another process, hours later by ``STKH_RESUMABLE_RUN``'s own reckoning, and
   a container outlives the process that started it
   (``EVD_CONTAINER_OUTLIVES_ITS_CLIENT``), so one kept between calls is one
   nothing is known to be using. A container per step was the other, and
   costs the second on every step.

   A container is made at the first tool step rather than at the start, so a
   run that reaches no tool, or only persons, starts none.

.. dec:: Containers left by a run that was killed are removed before its next tool step
   :id: DEC_LEFTOVER_CONTAINERS_REMOVED
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :supported_by: EVD_CONTAINER_OUTLIVES_ITS_CLIENT, EVD_EXEC_OUTLIVES_ITS_CLIENT, EVD_FILE_LOCK_DIES_WITH_ITS_PROCESS
   :statement: Agconflo shall remove every container labelled with a run's record file once it holds that file's lock and before it performs any tool step of the run.

   A runner that is killed leaves its container running, and in it whatever
   command was running (``EVD_CONTAINER_OUTLIVES_ITS_CLIENT``,
   ``EVD_EXEC_OUTLIVES_ITS_CLIENT``). A run resumed then performs the
   interrupted step again, and the command from before would still be writing
   into the same folder as the one performing it.

   The record file's lock is what makes removing them safe: it is held by one
   process at a time and freed when that process ends
   (``EVD_FILE_LOCK_DIES_WITH_ITS_PROCESS``), so a container labelled with a
   record file whose lock this process holds belongs to no process still
   running. The label is the record file's full path.

   Removing containers by age was the alternative, and would remove one a run
   in another process is using.

.. dec:: A tool's container is locked down and its steps run as an unprivileged user
   :id: DEC_CONTAINER_LOCKED_DOWN
   :dec_status: superseded
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :supported_by: EVD_CONTAINER_CONFINES_TO_MOUNTS, EVD_KILL_ALL_AFTER_A_COMMAND
   :statement: Agconflo shall start a tool's container with an init process, no capabilities, no new privileges and a read-only root, and perform each tool step in it as an unprivileged user.

   The confinement ``EVD_CONTAINER_CONFINES_TO_MOUNTS`` measured was of this
   container: dropped capabilities, no new privileges, a read-only root with
   a writable ``/tmp``, and only the granted folders mounted. Each is one more
   way a mistaken command reaches less.

   The container's own process runs as root, with no capabilities, and each
   step runs through ``docker exec`` as the unprivileged user. That split is
   what lets a step's leftovers be killed without killing the container: as
   the step's user, killing every process reached everything it left and not
   the container's own, and the init process collected them
   (``EVD_KILL_ALL_AFTER_A_COMMAND``). Without it they stayed as zombies.

   ``STKH_TOOLS_CONFINED`` is met against accident, not attack. None of this
   is claimed against code built to escape a container.

.. dec:: A tool step runs as the person's user on Linux
   :id: DEC_STEP_USER_IS_THE_PERSONS
   :dec_status: superseded
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :supported_by: EVD_MOUNT_OWNERSHIP_ON_LINUX, EVD_UID_READABLE_FROM_PROC
   :statement: Agconflo shall perform tool steps on Linux as the user and group of the process running the run, read from /proc/self/status, and elsewhere as user and group 1000.

   On Linux a file a step writes belongs on the host to the user the step ran
   as (``EVD_MOUNT_OWNERSHIP_ON_LINUX``): as the person, what a tool writes is
   theirs to edit and delete, and what they could not read the tool cannot
   either. ``/proc/self/status`` gives the user and group without the
   ``unsafe`` a system call would need, which the workspace forbids
   (``EVD_UID_READABLE_FROM_PROC``).

   On Windows a mounted folder's files belong to the Windows user whoever
   wrote them (``EVD_CONTAINER_CONFINES_TO_MOUNTS``), so any user but root
   serves, and 1000 is the one every measurement here ran as.

   An engine running without root maps a container's users to others on the
   host, and was not measured; a run on one may find its files owned by
   someone else.

.. dec:: A command is run inside the container under a timeout, and everything it leaves is killed
   :id: DEC_COMMAND_WRAPPED
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :supported_by: EVD_EXEC_OUTLIVES_ITS_CLIENT, EVD_TIMEOUT_SPARES_GRANDCHILDREN, EVD_KILL_ALL_AFTER_A_COMMAND, EVD_STATUS_APART_FROM_DOCKER_FAILURE
   :statement: Agconflo shall run a tool step's command in the container under timeout, kill every process of its user once it ends, and write its output to standard output and its exit status alone to standard error.

   Killing ``docker exec`` leaves its command running
   (``EVD_EXEC_OUTLIVES_ITS_CLIENT``), so a limit kept by the runner would stop
   waiting and leave the command at work. ``timeout`` inside the container
   ends the command, but only the process it started
   (``EVD_TIMEOUT_SPARES_GRANDCHILDREN``); what that process started goes on.
   Killing every process of the step's user once it ends reaches all of them
   (``EVD_KILL_ALL_AFTER_A_COMMAND``). A command that means to leave a server
   running between steps therefore cannot, and that is the cost: each step is
   whole in itself.

   ``docker exec`` exits 1 when the engine cannot be reached, as a command
   exiting 1 does. With the output on standard output and nothing but the
   status on standard error, anything else there is the engine's own failure
   (``EVD_STATUS_APART_FROM_DOCKER_FAILURE``), which
   ``DEC_ENGINE_FAILURE_LEAVES_THE_STEP`` treats as a step not performed. The
   output is written to a file in ``/tmp`` first, so what a command printed
   before it was ended is kept. A command that removes that file leaves the
   wrapper's complaints about it on standard error before the status, and
   those lines are added to the output.

.. dec:: A step's output past its limit keeps its start and its end
   :id: DEC_OUTPUT_KEEPS_BOTH_ENDS
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :supported_by: EVD_EXEC_COST
   :statement: Agconflo shall give a tool step's output whole up to the grant's limit and past it its first and last halves of that limit with a line saying how many bytes were cut between them.

   A build or a test run says what went wrong at its end as often as at its
   start, and a model shown only one of them fixes the wrong thing. Returning
   50 MB took five seconds (``EVD_EXEC_COST``), so the output is cut inside the
   container, where it was written, and only what is kept crosses to the host.

   Cutting at the limit and dropping the rest was the alternative; it keeps the
   start of a compiler's output and loses the summary at its end.

.. dec:: Paths and text reach the container as arguments and input, never as command text
   :id: DEC_PATHS_AS_ARGUMENTS
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :supported_by: EVD_WRITE_THROUGH_EXEC_EXACT
   :statement: Agconflo shall hand a read or write step's path to the container as a separate argument and its text on standard input, never as part of the text of a command.

   A path a model gives may hold a quote, a space or a ``$``. Passed as an
   argument of ``sh -c`` it is never read as shell, and text piped through
   ``docker exec -i`` arrived byte for byte, line endings and UTF-8 included
   (``EVD_WRITE_THROUGH_EXEC_EXACT``). Quoting a path into the command was the
   alternative, and is one escaping mistake from running part of a file name.

   A ``run`` step's command is the one thing that is shell, since running it
   is what was granted.

.. dec:: A path names a granted folder and a place inside it
   :id: DEC_PATHS_IN_GRANTED_FOLDERS
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :supported_by: EVD_LINKS_RESOLVE_IN_THE_CONTAINER
   :statement: Agconflo shall mount each granted folder under /work by its grant's name, run commands in /work, and answer a read or write step whose path is absolute or climbs to a parent folder with its refusal.

   One way of naming a file serves both a command and a read: ``project/src``
   is the same place to ``cat`` in ``/work`` as to a ``read`` step. The folder
   names are the grant's, so a workflow's node type descriptions and a
   person's grants agree on them by name.

   The container is what confines a path (``EVD_CONTAINER_CONFINES_TO_MOUNTS``);
   a link a tool makes leads, inside it, only to what is inside it
   (``EVD_LINKS_RESOLVE_IN_THE_CONTAINER``). The refusal of absolute paths and
   ``..`` is there for the model, which is told plainly what it asked for
   instead of reaching whatever ``/etc`` the image holds.

.. dec:: A tool's own failure is its output
   :id: DEC_TOOL_FAILURE_IS_OUTPUT
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :statement: Agconflo shall answer a tool step whose action failed, by a refused path, a missing file or a command exiting other than 0 among others, with text saying so rather than fail its node.

   The model that called a tool is the one who can do something about a path
   it misspelt or a test that failed, and it can only if it is told. A small
   model mistypes; failing the node on each mistake ends a run that one more
   call would have mended.

   Failing the node was the alternative, and would need a way to fail a step
   from outside the run that the person route does not have: a step handed to
   the caller is answered with text (``DEC_PERSON_SUPPLIES_TEXT``). A wired
   tool whose output only a script reads gets the same text, and a script that
   needs to know can look for it.

.. dec:: A step the container engine could not perform is left awaiting
   :id: DEC_ENGINE_FAILURE_LEAVES_THE_STEP
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :supported_by: EVD_STATUS_APART_FROM_DOCKER_FAILURE
   :statement: Agconflo shall stop a run at a tool step the container engine failed to perform, leaving the step awaiting and telling the person why, rather than end the run.

   An engine that stopped, a container removed from outside: neither says
   anything about the step, and the run is resumable from where it stood. The
   step is awaited as a person's would be, so the person can resume the run
   once the engine is back, which performs the step again, or answer the step
   themselves; ``DEC_PERSON_NAMED_BY_CALLER`` leaves who answers to the caller.

   Ending the run as a failed node was the alternative. It needs a way to fail
   a step handed to the caller, which ``agconflo-lua`` does not give, and
   throws away a run over a failure of the machine rather than of the
   workflow. A new ending of its own was the other: the runner performs a run
   until it ends or awaits a person, and a third way of stopping would be a
   stop neither.

.. dec:: The container engine is reached through its command
   :id: DEC_ENGINE_THROUGH_ITS_COMMAND
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :statement: Agconflo shall reach the container engine by running the docker command, one step at a time on the runner's thread, rather than through a client library.

   The ``docker`` command is what a person installing Docker has, on Windows
   and on Linux alike, and it finds its engine the way the person's own
   commands do - its context, ``DOCKER_HOST`` - with nothing for Agconflo to
   configure. A client library was the alternative: a dependency tree of its
   own, Windows' named pipe and Linux's socket to find, and a second account
   of where the engine is that can disagree with the person's.

   A step's command blocks the runner's thread while it runs. Nothing else runs
   on it meanwhile: a step is performed between two calls into the scripted
   run (``DEC_RUNNER_ON_ONE_THREAD``), not during one.

.. dec:: The tests that confine a tool need Docker and fail without it
   :id: DEC_TESTS_NEED_DOCKER
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_47
   :statement: Agconflo shall need Docker and the image its tests name to run its tests, failing a test that uses them with a message naming what is missing rather than skipping it.

   Whether a tool is kept to its grant is a property of the container, and a
   test that pretends to be one checks the pretence. A skipped test is a gate
   that goes green having checked nothing, which ``RULE_REVERT_PROOF`` names as
   the failure to fear most. The runner's own logic - which steps are tools, what
   is answered, what is refused - is tested without a container, against a
   stand-in, and only what the container does needs one.

   Docker becomes a prerequisite of development like Rust, and the image is
   pulled by its digest in continuous integration, as a step of its own.

.. dec:: A step whose wrapper ended without its status is the engine's failure only once its container is gone
   :id: DEC_KILLED_WRAPPER_TOLD_BY_ITS_CONTAINER
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_48
   :supported_by: EVD_REMOVED_CONTAINER_LOOKS_KILLED
   :statement: Agconflo shall take a tool step whose wrapper was ended by a signal as the step's own result while its container still runs, and as the container engine's failure once it does not.

   ``DEC_COMMAND_WRAPPED`` tells a command's status from the engine's failure
   by what the wrapper writes to standard error. A command can end the
   wrapper itself: it runs as the same user, and a ``kill -9 -1`` or a
   ``pkill`` a model makes up reaches it. ``docker exec`` then reports exactly
   what it reports for a container removed during the step
   (``EVD_REMOVED_CONTAINER_LOOKS_KILLED``), and taking both as the engine's
   failure stops a run over a command, which ``DEC_TOOL_FAILURE_IS_OUTPUT``
   answers with text instead.

   Whether the container still runs tells the two apart, at the cost of one
   ``docker inspect`` for a step that ended so. Once it is the step's own
   doing, whatever the step's user left is killed, as the wrapper would have.
   Running the wrapper as a user the step cannot signal was the alternative:
   switching to the step's user from another needs a capability the container
   drops (``DEC_CONTAINER_LOCKED_DOWN``).

   The status is the last line the wrapper writes to standard error. A command
   that removes the wrapper's output file makes the wrapper say so first, and
   that line is added to the step's output rather than taken for the engine's.

.. dec:: A tool may name its image and its container beside its action
   :id: DEC_TOOL_NAMES_ITS_ENVIRONMENT
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_50
   :statement: Agconflo shall let a manifest name beside a tool's action an image by digest or image id and a container, and perform a tool naming neither in the grants' image and the container every such tool shares.

   ``STKH_TOOL_ENVIRONMENT`` has the workflow name where each tool runs, and
   the manifest is where it already says what each node type does
   (``DEC_TOOLS_NAMED_IN_THE_MANIFEST``). A tool's entry is its action, as
   before, or a table of the action, the image and the container. A tool
   naming no image runs in the grants' image, and one naming no container in
   the container of that name every tool naming none shares, so a manifest
   written for the first slice of tools means what it meant.

   Naming the container apart from the image is what the goal asks for: a
   build and the tests of what it built share one container by naming it,
   while a third tool of the same image names another and sees nothing of
   theirs. A container per node type was the alternative, and no two tools
   could then share what one of them left.

   The grants mapping container names to images was the other, which keeps
   the image wholly the person's but ties a grants file to one workflow's
   names, and puts what a workflow means in a file written for one machine.
   The maintainer chose the manifest; the grants still decide which images a
   run may use at all (``DEC_GRANTS_LIST_IMAGES``).

.. dec:: A tool runs only in an image its grants name
   :id: DEC_GRANTS_LIST_IMAGES
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_50
   :statement: Agconflo shall perform a tool only in an image its grants name as their image or among their images, and refuse before it starts a run whose manifest gives a tool any other.

   An image is what a tool can run, so it stays part of the grant
   (``STKH_TOOLS_CONFINED``): a manifest asking for an image the person has
   not listed is refused, as one asking for an action they have not allowed
   is. The grants' ``image`` stays required and is the image of every tool
   naming none; ``images`` lists the others a tool may name.

   Making ``image`` optional when every tool names its own was the
   alternative, and would change what a grants file lacking one means - a
   refusal today - to save one line.

.. dec:: A tool's manifest entry names how it sees a granted folder, the grants being the most it may have
   :id: DEC_TOOL_NAMES_ITS_FOLDERS
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_123
   :supported_by: EVD_FIRST_FULL_RUN
   :statement: Agconflo shall let a manifest name beside a tool's action the granted folders the tool sees otherwise than granted, and perform it seeing each as named and every other as granted.

   ``STKH_TOOL_GIVEN_LESS_THAN_GRANTED`` has the workflow give a tool less,
   and the manifest is where it already names what each tool is and runs in
   (``DEC_TOOL_NAMES_ITS_ENVIRONMENT``). A tool's entry takes ``folders``, a
   table of a granted folder's name to its view: ``"read-only"`` mounts it
   read-only for that tool's container, and its Docker engine, whatever the
   grants allow. A view is part of the container's environment, as the image
   is: two tools naming one container name one view of each folder, and a
   manifest that does otherwise is refused when it is read. A folder the
   grants do not grant refuses the run before it starts, as an image they do
   not list does (``DEC_GRANTS_LIST_IMAGES``); a view never gives a tool more
   than the grants.

   The grants naming node types or containers and their views was the
   alternative the issue offered: it ties a grants file to one workflow's
   names, the reason the maintainer chose the manifest for images. The
   workflow document naming a view per instance was the second: the core's
   documents know no tools (``DEC_TOOLS_NAMED_IN_THE_MANIFEST``). A view
   given to an invoked workflow by the manifest invoking it was the third: a
   run nobody invokes could not use it, and a single reading tool would need
   a workflow around it. A ``"write"`` view, refusing a run whose grants do
   not let that tool write, was left out: no workflow has needed it.

.. dec:: A run's tool steps are performed in one container for each name, each time the run is asked for
   :id: DEC_ONE_CONTAINER_PER_NAME
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_50
   :supported_by: EVD_EXEC_COST, EVD_CONTAINER_START_COST, EVD_CONTAINER_OUTLIVES_ITS_CLIENT, EVD_CONTAINER_NAME_IN_USE
   :supersedes: DEC_ONE_CONTAINER_PER_CALL
   :statement: Agconflo shall perform the tool steps of one start, resume or answer of a run in one container per container name its tools use, each made at its first step, labelled and named after the run, and removed when the call stops.

   What ``DEC_ONE_CONTAINER_PER_CALL`` decided stands for each name: a
   container made at the first step that needs it, shared by the steps of one
   call to the runner, removed when the call stops, and never kept between
   calls, since nothing could then tell whether another process was using it.
   Its one container becomes one per name, since a tool may now name its own
   (``DEC_TOOL_NAMES_ITS_ENVIRONMENT``).

   Two tools naming one container must name one image, and a manifest that
   does otherwise is refused when it is read: a container has one image.

   Each container is named ``agconflo-``, eight hexadecimal digits of a hash
   of the run's record file, ``-`` and its name, so the person finds a run's
   containers by name in ``docker ps``, as the maintainer asked; the record
   file is the run's identity, since one run at a time holds it. A container
   name is lower-case letters, digits, ``_``, ``.`` and ``-``, beginning with a
   letter or a digit, which the engine accepts in a name. A name in use
   refuses a new container (``EVD_CONTAINER_NAME_IN_USE``), which is why every
   container carrying the run's label is removed before any is made
   (``DEC_LEFTOVER_CONTAINERS_REMOVED``): a killed run's container holds its
   name until then.

.. dec:: A tool step runs as the person's user on Linux unless that is root
   :id: DEC_STEP_USER_NEVER_ROOT
   :dec_status: superseded
   :decided_on: 2026-09-26
   :decided_in: PR_50
   :supported_by: EVD_MOUNT_OWNERSHIP_ON_LINUX, EVD_UID_READABLE_FROM_PROC, EVD_KILL_ALL_AFTER_A_COMMAND
   :supersedes: DEC_STEP_USER_IS_THE_PERSONS
   :statement: Agconflo shall perform tool steps on Linux as the user and group of the process running the run unless that user is root, and otherwise as user and group 1000.

   What ``DEC_STEP_USER_IS_THE_PERSONS`` decided stands for a person who is
   not root: a file a step writes is theirs, and what they could not read the
   step cannot either (``EVD_MOUNT_OWNERSHIP_ON_LINUX``). For a person who is
   root it cannot hold beside ``DEC_CONTAINER_LOCKED_DOWN``, which runs every
   step as an unprivileged user: as root, the step's cleanup - killing every
   process of its user - reaches the container's own process
   (``EVD_KILL_ALL_AFTER_A_COMMAND``), and every later step fails as the
   engine's failure.

   User 1000 serves a root person as it serves anyone off Linux: what it
   writes, root may change, and it can change nothing root could not. The
   code of the first slice already did this; the decision it followed said
   otherwise, which is what this one mends.

.. dec:: A tool step's home folder is /tmp
   :id: DEC_STEP_HOME_IN_TMP
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_50
   :supported_by: EVD_STEP_HOME_NOT_WRITABLE
   :statement: Agconflo shall set the home folder of every tool step to /tmp.

   A step runs as a user no image's passwd names, so its home is ``/`` and
   read-only, and a tool keeping anything in its home fails; with ``/tmp`` it
   writes there (``EVD_STEP_HOME_NOT_WRITABLE``). An environment of its own is
   of little use to a tool that cannot work in it.

   A home in a granted folder was the alternative, and would write a tool's
   caches and settings into the person's project.

.. dec:: A tool container's /tmp is limited by the grants, and a step that fills it is told so
   :id: DEC_TMP_LIMITED_BY_GRANTS
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_50
   :supported_by: EVD_FULL_TMP_LOSES_OUTPUT
   :statement: Agconflo shall limit each tool container's /tmp to the size its grants give, 268435456 bytes unless they say otherwise, and add to the output of a step that ends with /tmp full a line saying so.

   ``/tmp`` is held in memory, and without a limit a command writing without
   end - a runaway build, a log - fills the machine's memory before its time
   runs out. The limit is the person's, beside the grants' others, and 256
   MiB unless they give one: the home folder is there too
   (``DEC_STEP_HOME_IN_TMP``), and caches grow.

   A full ``/tmp`` loses a step's output silently, its own and the next
   one's (``EVD_FULL_TMP_LOSES_OUTPUT``), since the output is written there
   first. The model would read an empty answer as a command that printed
   nothing. The wrapper therefore looks at ``/tmp`` once the command ends and
   says when it is full. Writing the output to a file system of its own was
   the alternative: one more mount, sized apart, to save the output of a
   command that filled ``/tmp`` itself, which the line tells the model to
   stop doing.

.. dec:: An unreachable container engine refuses no run
   :id: DEC_UNREACHABLE_ENGINE_REFUSES_NO_RUN
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_50
   :statement: Agconflo shall start, resume and answer a run whose container engine cannot be reached, leaving the first tool step it reaches awaiting with the engine's failure, and report the unreachable engine to a check.

   An engine that cannot be reached says nothing about the workflow or its
   grants: it is the failure ``DEC_ENGINE_FAILURE_LEAVES_THE_STEP`` leaves a
   step awaiting for, found before the step rather than during it. Refusing
   the run for it refused, too, the answer that decision offers a person for
   a step the engine could not perform - one of its two ways on, and the only
   one that does not wait for the engine.

   Refusing only a start was the alternative: two rules for one failure, and
   a run refused at its start only to stop, a minute later on a resume, at the
   same step with the same failure. A check still reports it, since a person
   checking a workflow wants to know.

.. dec:: A tool's container is locked down and its own process runs as a user its steps do not
   :id: DEC_CONTAINER_OWN_USER_APART
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_52
   :supported_by: EVD_CONTAINER_CONFINES_TO_MOUNTS, EVD_KILL_ALL_AFTER_A_COMMAND, EVD_KILL_ALL_AS_ROOT_BESIDE_65534
   :supersedes: DEC_CONTAINER_LOCKED_DOWN
   :statement: Agconflo shall start a tool's container with an init process, no capabilities, no new privileges and a read-only root, and run its own process as user and group 65534 when its steps run as root and as root otherwise.

   What ``DEC_CONTAINER_LOCKED_DOWN`` decided stands but for the user a step
   runs as. Every step still runs with no capabilities, now as the person's
   own user, which is root for a person who is
   (``DEC_STEP_USER_ROOT_INCLUDED``). Its reason for an unprivileged step was
   the cleanup after each step, which kills every process of the step's user
   (``DEC_COMMAND_WRAPPED``) and must not reach the container's own. What that
   needs is the two users apart, which a root step does not rule out.

   The container's own process runs as root, as it did, beside a step of any
   other user, and as 65534, the user Linux names ``nobody``, beside a root
   step. A root step without capabilities can signal no process of another
   user, and the cleanup then ended everything the step left and nothing of
   the container's, in both images the tests use
   (``EVD_KILL_ALL_AS_ROOT_BESIDE_65534``).

   Running the container's own process as 65534 beside every step was the
   alternative: one rule where this has two, and a collision with a person
   whose own user is 65534. Killing only the step's process group was the
   other, and a process that leaves its group, as ``setsid`` does, would
   outlive the step.

.. dec:: A tool step runs as the person's user on Linux, root included
   :id: DEC_STEP_USER_ROOT_INCLUDED
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_52
   :supported_by: EVD_MOUNT_OWNERSHIP_ON_LINUX, EVD_UID_READABLE_FROM_PROC, EVD_ROOT_FOLDER_CLOSED_TO_1000, EVD_ROOT_STEP_WITHOUT_CAPABILITIES
   :supersedes: DEC_STEP_USER_NEVER_ROOT
   :statement: Agconflo shall perform tool steps on Linux as the user and group of the process running the run, and elsewhere as user and group 1000.

   ``DEC_STEP_USER_NEVER_ROOT`` ran a root person's steps as 1000, and on an
   engine installed on Linux that closes every folder they grant writable to
   the step: root made it, with mode 755, and 1000 can make nothing in it
   (``EVD_ROOT_FOLDER_CLOSED_TO_1000``). The grant says writable and the tool
   cannot write. Its body held that 1000 serves a root person as it serves
   anyone off Linux, where a step as 1000 wrote into its mount
   (``EVD_CONTAINER_CONFINES_TO_MOUNTS``); on Linux it does not.

   As root without the capabilities the container drops
   (``DEC_CONTAINER_OWN_USER_APART``), a step writes where root owns and what
   it writes is root's, and it cannot read a file of another user that root
   reads only by those capabilities (``EVD_ROOT_STEP_WITHOUT_CAPABILITIES``):
   a user whose files the person can change and who can change nothing they
   could not, as ``CREQ_SANDBOX_STEP_USER`` asks. The cleanup that kept
   ``DEC_STEP_USER_IS_THE_PERSONS`` from holding for root is kept from the
   container by moving the container's own process, not the step.

   A root step can set the setuid bit on a file it writes, which on the host
   is then a program running as root for whoever may run it
   (``EVD_ROOT_STEP_WITHOUT_CAPABILITIES``). Any person's step can do the same
   as that person. ``STKH_TOOLS_CONFINED`` is met against accident, not
   attack, and allows any change inside a writable grant, so
   ``RULE_SETUID_AFTER_A_ROOT_STEP`` has an agent look for it rather than the
   sandbox undoing it: clearing the bit would scan every
   writable folder after every step, for a change the goal allows.

   Keeping 1000 and having a root person give their folders to it was the
   alternative. A grant saying writable would work only once the person
   changed its owner, and the tests would change their own folders' owner to
   pass, hiding the gap rather than closing it. Refusing a writable grant to a
   root person was the other: a refusal no requirement makes, leaving tools
   unusable wherever a person works as root, as in a container.

.. dec:: The certificate authorities a tool may trust are the person's to grant
   :id: DEC_TRUST_IN_THE_GRANTS
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_60
   :supported_by: EVD_CONTAINER_TLS_INTERCEPTED, EVD_UBC_IN_A_CONTAINER
   :statement: Agconflo shall read from a run's grants file a file of certificate authorities, and have every tool step of the run trust the authorities it holds.

   Where a machine's outgoing TLS is intercepted, a container on it gets out
   but trusts nothing it reaches (``EVD_CONTAINER_TLS_INTERCEPTED``), and a tool
   needing the network - ``ubc`` fetching its licence determination among them
   - fails there however much network it is granted. Given the machine's own
   bundle it works (``EVD_UBC_IN_A_CONTAINER``).

   Which authorities a machine trusts is a fact about that machine, like the
   folders on it, so it is the person's to grant, in the grants file, and not
   the workflow's (``DEC_GRANTS_IN_A_FILE_OF_THEIR_OWN``). Baking the bundle
   into an image was the alternative: it ties the image to one machine, and a
   workflow's images are meant to be the same on every machine that runs it.
   Naming the machine's proxy to the container was the other, and the proxy
   measured was on the host's loopback, out of the bridge's reach.

   A grants file naming none trusts nothing more, as before: nothing narrows
   by being left out (``DEC_GRANTS_NARROW_BY_DEFAULT``).

.. dec:: The granted authorities are mounted read-only and named in SSL_CERT_FILE
   :id: DEC_TRUST_MOUNTED_READ_ONLY
   :dec_status: accepted
   :decided_on: 2026-09-26
   :decided_in: PR_60
   :supported_by: EVD_UBC_IN_A_CONTAINER, EVD_TRUST_FILE_MOUNTS_READ_ONLY
   :statement: Agconflo shall mount the granted file of certificate authorities read-only in each tool container, outside /work, and run every step there with SSL_CERT_FILE naming it.

   ``ubc`` trusted the bundle named by ``SSL_CERT_FILE`` as it trusted the one
   at the system path (``EVD_UBC_IN_A_CONTAINER``), so the variable is enough.
   Mounted read-only, the file can be neither removed nor changed by a step,
   root included, and the host's file stays as it was
   (``EVD_TRUST_FILE_MOUNTS_READ_ONLY``). It sits at
   ``/etc/agconflo/trust.pem``, outside ``/work``, where a granted folder of
   any name cannot meet it.

   Copying its content into each container's ``/tmp`` was the alternative:
   it mounts nothing, but a step can remove the copy and break its
   container's TLS for every later step there, and it costs a step of the
   engine's per container. A mount follows the file as it is on the host
   when each container is made. Mounting it over the image's own bundle was
   the other, and it would replace the public authorities rather than add to
   them, at a path that differs from image to image.

   Tools reading another variable - ``GIT_SSL_CAINFO``,
   ``REQUESTS_CA_BUNDLE``, ``NODE_EXTRA_CA_CERTS`` - were not measured and
   are not set.

.. dec:: A tool container's Docker engine is its own, beside it
   :id: DEC_ENGINE_BESIDE_EACH_CONTAINER
   :dec_status: superseded
   :decided_on: 2026-12-13
   :decided_in: PR_110
   :supported_by: EVD_ENGINE_BESIDE_A_STEP_CONFINED, EVD_ENGINE_PRIVILEGED_IN_A_CONFINED_DAEMON, EVD_ENGINE_SLOWED_WITHOUT_TLS_OFF
   :statement: Agconflo shall give each tool container whose grants give a container engine a Docker engine of its own, in a container beside it on a network that joins the two alone, which its steps reach through DOCKER_HOST.

   A step stays locked down (``DEC_CONTAINER_LOCKED_DOWN``) and asks another
   container to start its containers. That engine mounts the granted folders
   as the step's container does, at the same paths, so a path a step hands to
   ``docker run`` means there what it means in the step
   (``EVD_ENGINE_BESIDE_A_STEP_CONFINED``); its network is internal, so
   neither it nor anything it starts reaches anything else.

   One engine per container, not per run: tools naming different containers
   see nothing of each other's (``DEC_ONE_CONTAINER_PER_NAME``), and an
   engine shared between them would hold what each one's containers left and
   could share the ``/tmp`` of one of them only. It costs an engine's start
   per container, measured at under two seconds once its daemon is told that
   it listens without TLS on purpose (``EVD_ENGINE_SLOWED_WITHOUT_TLS_OFF``).

   The machine's own engine, its socket mounted into the step, was the first
   alternative: whatever reaches it reaches the whole machine, as root, which
   ``STKH_TOOLS_CONFINED`` refuses. A step performed by the run's caller
   outside any container was the second: the code a model wrote would run
   unconfined. An engine inside the step's own container was the third: the
   step would need root and capabilities, the lock-down given up for every
   step of the container.

.. dec:: A tool container's Docker engine runs under what the grants say confines it
   :id: DEC_ENGINE_CONFINED_AS_GRANTED
   :dec_status: accepted
   :decided_on: 2026-12-13
   :decided_in: PR_110
   :supported_by: EVD_ENGINE_BESIDE_A_STEP_CONFINED, EVD_ENGINE_PRIVILEGED_IN_A_CONFINED_DAEMON
   :statement: Agconflo shall start a tool container's Docker engine under the runtime its grants name or privileged where they say so, refuse grants saying neither, and refuse a run whose runtime the container engine lacks.

   A Docker engine needs privileges to run, and what confines one is a fact
   of the machine. On an engine with Sysbox's runtime, ``sysbox-runc``, it
   runs unprivileged and a privileged container it starts sees the engine's
   root, not the machine's (``EVD_ENGINE_BESIDE_A_STEP_CONFINED``). Where the
   daemon is itself confined - a system container, as dsh's is - it runs
   privileged inside that confinement and is kept to it
   (``EVD_ENGINE_PRIVILEGED_IN_A_CONFINED_DAEMON``).

   Agconflo can check that a runtime exists, and does before the run. It
   cannot check that a daemon is confined, so ``privileged = true`` is the
   person's statement that it is; on a machine whose daemon is not, it gives
   the engine root there, as the grants file's usage says. Detecting either
   was the alternative, and nothing the daemon reports tells a confined one
   apart reliably. Privileged by default was the other, root on every machine
   without Sysbox.

.. dec:: The images a Docker engine needs are loaded into it, never pulled
   :id: DEC_ENGINE_IMAGES_LOADED
   :dec_status: accepted
   :decided_on: 2026-12-13
   :decided_in: PR_110
   :supported_by: EVD_SAVED_IMAGE_LOSES_ITS_DIGEST_NAME, EVD_CLASSIC_STORE_SAVES_ANOTHER_DIGEST
   :statement: Agconflo shall load into a tool container's Docker engine each image its grants name for it, saved from the person's own engine under the reference the grants name it by, and give that engine no network.

   Pulling them would need the network, and then everything the engine
   starts could reach out, though the step was granted no network. Loading
   them from the person's engine keeps the rule every image follows: named by
   its digest and never pulled (``DEC_IMAGE_BY_DIGEST_NEVER_PULLED``).

   An image saved by its digest alone is loaded without its name, and an
   engine asked for it by that digest then tries to pull it
   (``EVD_SAVED_IMAGE_LOSES_ITS_DIGEST_NAME``). The saved archive's index is
   annotated with the reference before it is loaded, and the engine names the
   image by it. An image named by an image id names nothing to load it under,
   so the grants refuse one.

   It holds only where the person's engine keeps images in the containerd
   store, the default of a new install of Docker 29. The classic store saves
   an image under a manifest digest of its own making, not the one it was
   pulled by, and an engine given that under the pulled reference names it
   and still cannot run it (``EVD_CLASSIC_STORE_SAVES_ANOTHER_DIGEST``); a
   check refuses such an engine where images are to be loaded.

.. dec:: The proxy and the addresses a tool step reaches out by are the person's to grant
   :id: DEC_REACH_IN_THE_GRANTS
   :dec_status: accepted
   :decided_on: 2026-12-13
   :decided_in: PR_111
   :supported_by: EVD_UBC_IN_DSH_NEEDS_PROXY_AND_HOST, EVD_UBC_CACHE_DOES_NOT_TRAVEL
   :statement: Agconflo shall read from a run's grants file a proxy and addresses for names, beside a granted network, and give every tool container of the run the proxy in HTTP_PROXY and HTTPS_PROXY and each address as a host entry.

   Inside dsh a container's only way out is a proxy, and ``ubc``, which
   resolves ``github.com`` itself (``EVD_UBC_RESOLVES_GITHUB_ITSELF``),
   needed both the proxy and that name's address to check a project; with
   either alone it could not (``EVD_UBC_IN_DSH_NEEDS_PROXY_AND_HOST``). A
   licence cache carried into a fresh clone did not stand in for the network
   (``EVD_UBC_CACHE_DOES_NOT_TRAVEL``).

   How a machine reaches out is a fact of that machine, like the authorities
   it trusts (``DEC_TRUST_IN_THE_GRANTS``), so it is the person's to grant.
   That decision turned away naming the proxy because the proxy measured
   then was on the host's loopback, out of the bridge's reach; dsh's is on
   its network, in reach. Baking the proxy into an image was the
   alternative, and it ties the image to one machine. Neither adds reach: a
   proxy or hosts without ``network = true`` are refused.

.. dec:: A tool container with a Docker engine shares its /tmp with that engine
   :id: DEC_ENGINE_SHARES_TMP
   :dec_status: accepted
   :decided_on: 2026-12-13
   :decided_in: PR_110
   :supported_by: EVD_ENGINE_BESIDE_A_STEP_CONFINED
   :statement: Agconflo shall give a tool container that has a Docker engine a /tmp in memory, of the size the grants give, that its engine sees at /tmp too.

   What a step's command hands ``docker run`` is often under ``/tmp``, a
   test's scratch folder among them, and a container's own ``/tmp`` is not
   anywhere the engine can mount. A volume held in memory, limited to the
   grants' size, is mounted at ``/tmp`` in both
   (``EVD_ENGINE_BESIDE_A_STEP_CONFINED``), so ``DEC_TMP_LIMITED_BY_GRANTS``
   holds as it did. The volume is the container's alone, like its engine.

.. dec:: A run step's output is its status line and its output, the status line the words and the status
   :id: DEC_RUN_STATUS_A_PART
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_120
   :supported_by: EVD_RUN_PARTS_RENDER_AS_BEFORE, EVD_EXIT_STATUS_READ_FROM_TEXT
   :statement: Agconflo shall answer a run step whose command ran with its status line and its output composed by a line end, the status line the words exit status and the status composed by a space, each part of the step's declared output type.

   Composed so, it renders byte for byte as the one text
   ``DEC_THREE_TOOL_ACTIONS`` gives - the status line first, then everything
   the command printed - and nothing a model calling the tool, a person or a
   reader of the rendering is shown changes
   (``EVD_RUN_PARTS_RENDER_AS_BEFORE``). A script reads the status as the
   status line's second part and the output as the second part of the
   whole. The status is a part made from what the sandbox hands back apart
   from the output (``DEC_COMMAND_WRAPPED``), so no cut of the output can
   reach it.

   A run step whose command did not run - one holding a NUL character - is
   answered with text as before, and has no parts: no parts is the sign that
   no command ran. A record made before holds a run step's output as one
   text and is read so; no reader falls back to parsing it, which would keep
   the parse this removes.

   Lost: two parts, the bare status and the output, which every model
   calling a run tool would be shown as "3" over the output, a change only a
   measurement on a live model could justify. Four parts joined by nothing -
   the words, the status, a line end, the output - which give the same bytes
   with two parts of glue and no part that is the status line. The output
   first with the words in the separator, which puts the status after the
   output, against ``DEC_THREE_TOOL_ACTIONS``'s reason for putting it first.
   A type of the engine's own for the status, where the engine names no type
   (``STKH_NO_PRIVILEGED_TYPES``), as a window takes its prompt's
   (``DEC_WINDOW_IS_A_CONTEXT``). Metadata on one context, of which there is
   none (``DEC_METADATA_TRANSFORMED``). Two outputs, where a node produces
   one thing (``STKH_ONE_OUTPUT``).

   Chosen in the review of the plan for Felix-Ruh/agconflo-issues#8 on this
   evidence.

.. dec:: A tool's answer is described by the runner and made by the script host
   :id: DEC_TOOL_ANSWER_MADE_BY_THE_HOST
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_120
   :supported_by: EVD_RUN_PARTS_RENDER_AS_BEFORE, EVD_RUN_ARGUMENTS_SHARE_IDENTIFIER
   :statement: Agconflo shall answer a tool's step with a text or texts composed that the runner describes and the script host makes into contexts from the source resumed with the run, through an entry of its own beside a person's answer.

   ``DEC_PERSON_SUPPLIES_TEXT`` stands, and its reason holds here: the source
   a context must come from comes back inside the call that resumes the run,
   so the caller cannot make one. What the runner hands over is a
   description - a text, or texts composed with a separator - and the host
   makes every context of it, each of the step's declared type.
   ``DEC_TOOL_PERFORMED_BY_THE_RUNNER`` stands too: a tool's step is handed
   to the runner as a person's is and answered from outside the run, with
   the text the tool produced or, for a run step, texts composed.

   A person's answer stays text. A tool's step a person answers by hand, as
   the command line offers after an engine's failure, has no parts and so no
   status: no command ran.

   Lost: the runner making the contexts, from a source of its own whose
   identifiers the run already holds, so that the run refuses the output
   (``EVD_RUN_ARGUMENTS_SHARE_IDENTIFIER``). A function handed the resumed
   source, the alternative ``DEC_PERSON_SUPPLIES_TEXT`` turned away, which
   no test can compare with what it should have made. A status and an
   output handed to the host as such, which would teach the host a tool's
   text where the tool performer is what knows the actions (``ARCH_TOOLS``).
   The person's entry taking the description, which would give its callers
   and every person's answer a form only a tool gives.

   Chosen in the review of the plan for Felix-Ruh/agconflo-issues#8.

.. dec:: A copy of a granted folder is a volume of its run filled by a one-shot copier
   :id: DEC_COPY_IN_A_VOLUME
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_123
   :supported_by: EVD_COPY_BY_A_ROOT_COPIER, EVD_COPY_SEEN_BY_THE_ENGINE
   :statement: Agconflo shall make a tool's copy of a granted folder as a Docker volume labelled with the run, filled by a one-shot root container of the tool's image with three capabilities and no network, and remove it with the run's containers.

   The volume is filled when that tool's container is made, by a container
   of the tool's image removed as it ends, running ``cp`` as root with no
   capability but ``CHOWN``, ``DAC_OVERRIDE`` and ``FOWNER``, no network, a
   read-only root and the folder bound read-only.

   A volume is on the daemon's disk, so it is a copy wherever the folder is,
   a container's Docker engine can mount it as the container does, and the
   run's label sweeps a killed run's copies with its containers. Filled as
   root with three capabilities, the copy keeps owners, modes and links, a
   file its owner cannot read stays unreadable to the step, and the step
   owns the copy's root and can add files there; one container did it in
   342 ms for a 119 MB clone (``EVD_COPY_BY_A_ROOT_COPIER``). A container
   the step's engine starts reads and writes the copy, and removing the
   volume removes what it wrote, root's files included
   (``EVD_COPY_SEEN_BY_THE_ENGINE``).

   Lost: a copier as the step's user after a root chown, two containers at
   552 to 858 ms that skip a file the person cannot read; ``docker cp``,
   which reads the folder as the client sees it, not the daemon, and left
   the copy's root to root; a copy on the host, which the daemon may not see
   (dsh's sees only ``/tmp``) and nothing removes after a kill; an overlay
   volume, upper and work folders by path on the daemon's machine, not
   tried. The copier is the tool's own image, present and found ready, not a
   pinned image of its own that every person would have to pull.

   Only a folder the grants make writable may be copied: a copy is unbounded
   space on the daemon's disk, and a person who granted no writes would have
   granted that. A copy that cannot be made is the engine's failure, naming
   the folder and what the copier said, with nothing of it left, and the run
   stops awaiting the step as for any engine failure
   (``DEC_ENGINE_FAILURE_LEAVES_THE_STEP``). Its volume is named after its
   container and the folder's place in the grants, not its name, which may
   hold characters Docker refuses in a volume's.

.. dec:: A run tool's manifest entry may fix its command and name the parameters it is handed
   :id: DEC_RUN_COMMAND_FIXED_BY_THE_MANIFEST
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_131
   :supported_by: EVD_SHELL_CALLS_COUNTED, EVD_FIXED_COMMAND_VALUES_LITERAL, EVD_CONTAINER_START_COST
   :statement: Agconflo shall let a run tool's manifest entry fix its command under command and name under arguments the parameters whose inputs it is handed, which the tool then takes in place of command.

   It narrows ``DEC_THREE_TOOL_ACTIONS`` for run: a run tool takes its
   command from the parameter of that name unless its entry fixes one, and
   then takes the parameters the entry names. The grant is still ``run``,
   since a fixed command does whatever its author wrote; what is narrowed is
   the model's part, not the person's (``STKH_TOOL_COMMAND_FIXED``).

   Made for Felix-Ruh/agconflo-issues#42. The issue workflow's reading
   steps need a file with its lines numbered or a part of it, a search, a
   list of files and a query of a requirements graph, each a command whose
   values a model gives. 121 of the 211 calls its model made to read a file
   numbered the lines or took a part (``EVD_SHELL_CALLS_COUNTED``).

   Lost:

   - **The read action**, which gives a file's text whole, with no line
     numbers and no range.
   - **An invoked workflow wrapping each narrow tool**, its script quoting
     the value into a run step's command: the escape
     ``DEC_PATHS_AS_ARGUMENTS`` refuses. An invoked run's tool also sees
     the folders as its own manifest names them
     (``DEC_TOOL_NAMES_ITS_FOLDERS``), so a read from a stage working on a
     copy would read the folder instead. And each call would be a run, a
     record file and a container made and removed, over 650 ms of the
     engine's alone (``EVD_CONTAINER_START_COST``).
   - **A fourth action**: ``CREQ_PROJECT_REFUSES_TOOL_FAULTS`` names the
     three, and the grants would need a name for what is still running a
     command.
   - **The command in the node type's document**: the core's documents know
     no tools (``DEC_TOOLS_NAMED_IN_THE_MANIFEST``).

.. dec:: A fixed command is handed each named input as an argument in the named order, every parameter named
   :id: DEC_ARGUMENTS_NAMED_IN_ORDER
   :dec_status: accepted
   :decided_on: 2026-12-17
   :decided_in: PR_131
   :supported_by: EVD_FIXED_COMMAND_VALUES_LITERAL
   :statement: Agconflo shall hand a fixed command the rendering of each input its entry names as a positional argument of its own, the first named as $1, and refuse an entry that leaves out a parameter of the tool's node type.

   Positional arguments of ``sh -c``, as a read's path is handed over
   (``DEC_PATHS_AS_ARGUMENTS``), are never read as shell, whatever they hold
   (``EVD_FIXED_COMMAND_VALUES_LITERAL``). Named in a list, their order is
   written where the command that reads ``$1`` and ``$2`` is.

   Every parameter is named because a node type declares only parameters it
   cannot run without, and a model is offered each to fill in
   (``DEC_TOOLS_OFFERED_AS_CONTEXTS``): one left out would be filled in on
   every call and dropped.

   Lost: environment variables by parameter name, which a parameter named
   ``IFS`` or ``PATH`` would turn on the shell itself; the node type's
   declaration order, kept in another document, the failure mode
   ``CREQ_PERFORMER_PERFORMS_THE_ACTION`` names for an input taken by
   position; and an empty argument for a parameter left out, of no use
   while every parameter is required.

.. dec:: A tool's secret is a file mounted read-only in its container
   :id: DEC_TOOL_SECRET_AS_A_MOUNTED_FILE
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_146
   :supported_by: EVD_SECRET_FILE_READ_BY_THE_STEP_USER
   :statement: Agconflo shall hand a tool a secret as the file the grants name, mounted read-only at /run/secrets/<name> in the containers of the tools naming it and in no other, and never read the file itself.

   The step user reads a file only its owner may read, cannot write it,
   and another user cannot read it (``EVD_SECRET_FILE_READ_BY_THE_STEP_USER``).
   It is mounted when the container is made, as the folders are, and lies
   outside ``/work``, so no path a read or a write is handed reaches it
   (``DEC_PATHS_IN_GRANTED_FOLDERS``). The engine hands Docker its path
   alone: its bytes pass through no record, no model's context and no log
   of the engine's.

   Lost:

   - **An environment variable**: handed to ``docker exec`` it stands in
     the host's list of processes at every step, and handed to
     ``docker run`` in what ``docker inspect`` shows.
   - **Standard input**: a write's text and a step's input already take it.
   - **A Docker secret**: Docker gives those to swarm services only.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_146``:
   "ok, pls go ahead".

.. dec:: The grants give a secret by name and a tool's entry names the ones it uses
   :id: DEC_TOOL_SECRET_GRANTED_AND_NAMED
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_146
   :statement: Agconflo shall take a secret from the grants file, as a name and the path of its file, and give it only to the tools whose manifest entry names it, the tools of one container naming the same.

   Split as a folder is (``DEC_TOOL_NAMES_ITS_FOLDERS``): what the machine
   holds is the person's to grant (``DEC_GRANTS_IN_A_FILE_OF_THEIR_OWN``),
   which tool uses it the workflow's to say. The issue workflow's key lives
   outside any repository
   (``DEC_WORKFLOW_ACCOUNT_KEPT_OUTSIDE_THE_REPOSITORY``). A container is
   made once with its mounts (``DEC_ONE_CONTAINER_PER_NAME``), so its tools
   name the same secrets.

   Lost: the grants naming the tools, which would have the person's file
   name a workflow's node types; and the manifest naming the path, which
   would have a workflow name a file of the machine's.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_146``:
   "ok, pls go ahead".

.. dec:: No tool of a container holding a secret is offered to a model
   :id: DEC_SECRET_CONTAINER_NEVER_CALLED
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_146
   :supported_by: EVD_SECRET_FILE_READ_BY_THE_STEP_USER
   :statement: Agconflo shall refuse before anything runs a workflow, or a workflow it invokes, an instance of which declares a call to any tool of a container that holds a secret.

   A secret is for the steps a workflow wires, never for a model's call:
   the maintainer approved, on 2026-12-18, that the grants give a named tool
   the app's key and that only wired steps of that tool can use it, no
   model's call ("So the engine needs a new, general capability, and that
   decision changes" ok approved). Any run step in the container can read
   the file (``EVD_SECRET_FILE_READ_BY_THE_STEP_USER``), so the whole
   container is closed to calls, not only the tool naming the secret.

   Lost: refusing only the tool naming it, while a run tool beside it reads
   the file; and refusing at the call, once the run has spent its steps
   and a model has asked for the key.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_146``:
   "ok, pls go ahead".

.. dec:: A container gets the network only where a tool of it asks and the grants grant it
   :id: DEC_NETWORK_ASKED_BY_THE_TOOL
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_146
   :supported_by: EVD_UBC_RESOLVES_GITHUB_ITSELF
   :statement: Agconflo shall give a container the network only where the grants grant it and its tools' manifest entries ask for it, the tools of one container asking alike.

   With the network a command a model makes up can fetch and run anything
   (``DEC_GRANTS_NARROW_BY_DEFAULT``). Granted for a whole run it reaches
   every tool, a model's experiments included; asked for by the tool, it
   reaches the GitHub steps or a web search alone, beside experiments kept
   offline (Felix-Ruh/agconflo-issues#52). A tool asking where the grants
   grant none runs without it, so a workflow runs on machines with and
   without the network; a step needing it fails as it would offline. The
   proxy, the hosts and the trusted certificates still reach every
   container (``CREQ_SANDBOX_STEPS_REACH_AS_GRANTED``,
   ``CREQ_SANDBOX_TRUSTS_GRANTED``); offline they reach nothing. The issue
   workflow's tools running ``ubc`` ask for it, since ``ubc`` looks GitHub
   up before it answers (``EVD_UBC_RESOLVES_GITHUB_ITSELF``).

   Lost:

   - **The grants naming the tools**: the person's file would name a
     workflow's node types.
   - **The run's network with tools opting out**: it fails open for every
     tool written later.
   - **Refusing a tool that asks where the grants grant none**: no workflow
     with such a tool could run offline.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_146``:
   "ok, pls go ahead".

.. dec:: A Docker engine is given only to the containers whose tools ask for it
   :id: DEC_ENGINE_ASKED_BY_THE_TOOL
   :dec_status: accepted
   :decided_on: 2026-12-22
   :statement: Agconflo shall give a tool container a Docker engine of its own only where the grants give one and its tools' manifest entries ask for it, in a container beside it on a network that joins the two alone, reached through DOCKER_HOST.
   :decided_in: PR_175
   :supported_by: EVD_ENGINES_NOBODY_USED, EVD_ENGINE_BESIDE_A_STEP_CONFINED
   :supersedes: DEC_ENGINE_BESIDE_EACH_CONTAINER

   What ``DEC_ENGINE_BESIDE_EACH_CONTAINER`` says of the engine stands: beside
   the step's container, one for each that has one, on a network of the two,
   and why neither the machine's own engine nor one inside the step's
   container. What changes is who gets one. Every container of a run did, once
   the grants gave any, and most of a workflow's tools read a file, ask the
   graph or call GitHub. Each waited for an engine nobody used, and the
   container holding a key had one beside it.

   A tool asking where the grants give none runs without, as with the network
   (``DEC_NETWORK_ASKED_BY_THE_TOOL``), and a step needing it fails as it
   would have.

   The alternatives lose:

   - **An engine for all, with tools opting out.** It fails open for every
     tool written later.
   - **An engine made when a step first reaches for it.** Something would
     have to answer at its address before it is there, and hold the step's
     call meanwhile.
   - **One engine for a run, shared.** What each container's steps left would
     be seen by the others, as the decision before this says.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A project's values for a workflow's tools are settings the grants give by name
   :id: DEC_TOOL_SETTINGS_IN_THE_GRANTS
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_147
   :statement: Agconflo shall take a run's settings from the grants file, each a name and a text, and hand a tool's command only the settings its manifest entry names.

   The issue workflow runs on projects that differ in the commands its
   tools run: Agconflo's graph query, its impact analysis, its graph's
   check and the folder holding its documents. Today ``compose.sh``
   rewrites a copy of the stages for each (Felix-Ruh/agconflo-issues#53);
   the maintainer, on 2026-12-18: "Everything that would need "workarounds"
   outside it should get new engine features instead." Split as a secret is
   (``DEC_TOOL_SECRET_GRANTED_AND_NAMED``): what a run is given is the
   person's, which tool reads it the workflow's. Every command takes the
   grants, ``check`` included, so a check and a run given one grants file
   see the same settings.
   A tool naming a setting the grants do not give is refused, as one
   naming a secret is; a setting may be given as the empty text.

   Lost:

   - **The command line**: ``resume`` and ``answer`` would need the
     settings given again, or the record would keep them, a second place
     for what the person gives beside the grants that ``check`` reads too.
   - **A file of the project's**: the engine knows granted folders, not a
     project, and a tool offered to a model would run a command that the
     run's own edits of the project could change.
   - **A manifest per project invoking the workflow, the tools its
     caller's**: the tools a workflow runs would depend on who invokes it,
     though a manifest two others name is read once
     (``CREQ_PROJECT_READS_WORKFLOWS``).

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_147``:
   "ok, pls build with your recommendations."

.. dec:: A tool's settings reach its command as environment variables of their names
   :id: DEC_SETTING_AS_AN_ENVIRONMENT_VARIABLE
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_147
   :supported_by: EVD_SETTING_RUN_FROM_THE_ENVIRONMENT
   :statement: Agconflo shall hand each setting a tool's manifest entry names to the tool's command as an environment variable of the setting's name, a name of lowercase letters, digits and underscores that the sandbox sets no variable by.

   A setting's text reaches the command as the person wrote it, line ends
   and quotes included, and a setting holding a command runs as one with
   the model's arguments apart: ``sh -c "$graph" graph "$1"``
   (``EVD_SETTING_RUN_FROM_THE_ENVIRONMENT``). Lowercase names stay clear
   of ``HOME``, ``DOCKER_HOST``, ``SSL_CERT_FILE`` and ``PATH``; the
   sandbox also sets ``http_proxy``, ``https_proxy`` and ``no_proxy`` where
   the grants name a proxy (``CREQ_SANDBOX_STEPS_REACH_AS_GRANTED``), so
   those three are refused as names, from the list the sandbox sets them
   by. A setting is not a secret: handed to ``docker exec``, it stands in
   the host's list of processes while the step runs
   (``DEC_TOOL_SECRET_AS_A_MOUNTED_FILE``).

   Lost:

   - **Spliced into the command's text**: each value has to be escaped for
     TOML and for the shell, as ``compose.sh`` does, and a line end is
     refused.
   - **Arguments after the model's**: a setting's position would move with
     every parameter the node type gains.
   - **A file mounted for each**: a mount per setting where a variable
     carries the text, for values that are no secret.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_147``:
   "ok, pls build with your recommendations."

.. dec:: A tool is offered only where the setting its entry names under when is set
   :id: DEC_TOOL_PROVIDED_WHEN_ITS_SETTING_IS_SET
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_147
   :statement: Agconflo shall offer a model a tool whose manifest entry names a setting under when only where the grants give that setting a text that is not empty, and refuse any instance performed by such a tool.

   The issue workflow's ``read``, ``search`` and ``list`` read the folder
   holding the graph's documents to refuse it where one is set and run
   without it where none is (``DEC_ISSUE_WORKFLOW_GRAPH_FILES_REFUSED``),
   while ``graph``, ``impact`` and the need nodes exist only where the
   project has a graph. So naming a setting is not what makes a tool
   absent: ``when`` says so. Such a tool can only be called, never be an
   instance's node type, so a run without it runs every instance a run
   with it does, and the two differ only in what a model is offered,
   which its script reads (``DEC_SCRIPT_READS_ITS_CALLS``). ``check`` with
   each grants file checks each.

   Lost:

   - **A tool absent wherever a setting it names is empty**: ``read``
     would go with the graph's folder.
   - **A call to a node type no tool performs dropped without a word**: a
     misspelt call would never be offered, and no check would say so.
   - **``check`` trying each set of settings by itself**: it would need a
     text for each setting it sets, which only the person has.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_147``:
   "ok, pls build with your recommendations."

.. dec:: A script reads the calls its step offers from the host
   :id: DEC_SCRIPT_READS_ITS_CALLS
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_147
   :statement: Agconflo shall give a script the names of the node types its step's model may call in the run, in the order its instance declares them, without those the run does not provide.

   The issue workflow's prompts name the tools a step may use and say that
   no other exists (``DEC_ISSUE_WORKFLOW_LOOKING_NODES``), and its plan asks
   which requirements change only where ``impact`` is offered
   (``DEC_ISSUE_WORKFLOW_CHANGE_PROCEDURE``). Three modules ``compose.sh``
   writes for each run tell them today, ``lib/offered.lua``,
   ``lib/changing.lua`` and ``lib/impacting.lua``. A step's calls are
   declared on its own instance, so reading them shows the script nothing
   that was not wired to it (``STKH_EXPLICIT_CONTEXT``), and they are the
   very list the model is offered.

   Lost:

   - **Modules written for each run**: the rewriting this decision ends.
   - **The settings handed to scripts**: a script would read the person's
     commands, which are wired to no step.
   - **A context given as the run's argument**: a second place for what the
     grants already say, to be kept the same by hand.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_147``:
   "ok, pls build with your recommendations."

.. dec:: The grants name the folder an engine's data is kept in
   :id: DEC_ENGINE_STORAGE_WHERE_GRANTED
   :dec_status: accepted
   :decided_on: 2026-12-30
   :decided_in: PR_212
   :supported_by: EVD_ENGINE_DATA_WRITES
   :refines: DEC_ENGINE_ASKED_BY_THE_TOOL
   :concerns: COMP_SANDBOX, COMP_GRANTS_READER
   :statement: Agconflo shall bind a folder of its own for each Docker engine, in the one the grants' storage names, at the place the engine keeps its data, and leave that data to a volume where they name none.

   Where the data lies is the machine's matter, as the engine's image and what confines it
   are, so the grants say it and no manifest does. The folder is bound at
   ``/var/lib/docker``, which the engine's image declares a volume, so none is made. It
   holds under sysbox and with a privileged engine alike.

   The alternatives lose:

   - **In memory**, as ``/tmp`` is. The images alone take 600 MB for each engine, and the
     containers of a run of all tests more, beside a model that fills the memory.
   - **One engine's data kept for the next**, whose images would not be loaded again. What
     one container's steps left would be seen by another's, which
     ``DEC_ENGINE_BESIDE_EACH_CONTAINER`` keeps apart.
   - **Left to how the machine's engine is set up**, whose volumes can all lie on another
     disk. That moves every volume of the machine, those worth keeping among them.

   Accepted on 2026-12-30 with ``PR_212``, by the maintainer's word for the
   chat it was made in: "You are again allowed to push and merge in this chat"
   and, of the work it belongs to, "Go ahead in the recommended order".

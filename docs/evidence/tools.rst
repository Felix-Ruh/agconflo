===============================
Evidence about confining a tool
===============================

Measurements taken for ``STKH_TOOLS_CONFINED`` and ``STKH_TOOLS_AS_NODES``
before anything was specified for them: what a container confines a tool to,
what a link a tool makes points at, what passes through a mounted folder, what
outlives the process that started it, what a command inside a container
costs, and what answering a run's steps from outside the run costs as the run
grows.

Each was taken on Windows 10 (19045) with Docker Desktop 29.7.2 running Linux
containers on WSL 2, in the image ``alpine:3``, and the Linux half through
WSL's Ubuntu against the same Docker daemon. The two measurements of
answering a run's steps involved no container. Unless a body says otherwise
the container ran with ``--network none --read-only --tmpfs /tmp --cap-drop ALL
--security-opt no-new-privileges --user 1000:1000``, with a folder of the
scratch directory mounted as ``/work``.

What was not measured is named here: a build that needs a package registry
with no network, and a Docker engine installed on Linux itself and used
without root - rootless Docker or Podman among them. The last eight below
were taken on an engine installed on Linux and used by root, in a cloud
development container whose outgoing TLS is intercepted, and each says so. A
local model calling a node a tool performs was left to the live run of the
feature, which ``EVD_TOOLS_LIVE_RUN`` records; its project needed no package.

.. evd:: A container reaches only the folders mounted into it
   :id: EVD_CONTAINER_CONFINES_TO_MOUNTS
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: In a locked-down container, rm -rf on a read-only mount was refused and rm -rf / reached nothing unmounted, nor did the network, while every file in the one writable mount was deleted on the host.

   One folder was mounted read-only as ``/project`` and one writable as
   ``/work``, each holding one file. ``rm -rf /project/*`` failed with
   "Read-only file system" and the file was unchanged on the host. ``rm -rf /``
   exited 1; the host folders were untouched but the writable one, whose file
   was gone. ``wget`` to a public address failed. A file written to
   ``/work`` appeared on the host, owned by the Windows user.

   A folder on the ``F:`` drive mounted read-only the same way was listed, and
   ``touch`` in it failed with "Read-only file system".

.. evd:: A link a tool makes resolves inside the container
   :id: EVD_LINKS_RESOLVE_IN_THE_CONTAINER
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: Links made in a writable mount to ../outside and to /etc led inside the container to nothing and to its own /etc, where writing passwd was refused; on the host they stayed links Git Bash lists and PowerShell does not follow.

   Inside the container, ``ln -s ../outside /work/up``, ``ln -s /etc
   /work/to-etc`` and a link through ``/work/../outside`` were made, where
   ``outside`` is a host folder beside the mounted one and not mounted.
   Writing through ``up`` failed as a nonexistent directory, reading through
   the third found no file, and appending to ``to-etc/passwd`` was refused
   with "Permission denied" - the refusal of the user the container ran as,
   so what the read-only root would have said was not seen. The host's
   ``outside`` folder was unchanged.

   On the host the three are reparse points. Git Bash lists them as links to
   ``../outside``, ``/etc`` and the third path; PowerShell reports no link type
   for them and failed to read ``up\host.txt`` through the first. A program on
   the host that follows such a link - on Linux, any - reaches what it names
   relative to the host, which is outside the grant.

.. evd:: Text passes through a mounted folder byte for byte
   :id: EVD_LINE_ENDINGS_THROUGH_A_MOUNT
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: A file written on the host with a CRLF and an LF was read in the container as the same five bytes, and one written in the container with an LF and a CRLF was read on the host as the same five bytes.

   ``od -c`` on each side: ``a \r \n b \n`` in, ``c \n d \r \n`` out.

.. evd:: A container outlives the client that started it
   :id: EVD_CONTAINER_OUTLIVES_ITS_CLIENT
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: A container started by an attached docker run was still running after its client was killed, and docker ps found it by the label it was started with.

   ``docker run --label agconflo.run=probe alpine:3 sleep 300`` was started in
   the background and its client killed three seconds later. ``docker
   inspect`` reported the container ``running``, and ``docker ps --filter
   label=agconflo.run=probe`` listed it with the other container carrying the
   label. ``docker rm -f`` on both left none running.

.. evd:: A command in a container outlives the exec that started it
   :id: EVD_EXEC_OUTLIVES_ITS_CLIENT
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: A command started by docker exec kept running after its client was killed, as did one whose reader stopped reading, and one run under timeout -s KILL inside the container was ended after 2.18 s with status 137.

   ``docker exec c sleep 400`` had its client killed after two seconds; ``ps``
   in the container still listed ``sleep 400``. ``docker exec c sh -c yes``
   read through ``head -c 1000`` returned in 217 ms, and ``yes`` was still
   listed afterwards. ``docker exec c timeout -s KILL 2 sh -c 'sleep 30'``
   returned 137 after 2177 ms, and no ``sleep 30`` was left. Removing the
   container ended everything still running in it.

   The command there was a single ``sleep``. One that starts others leaves
   them running, which ``EVD_TIMEOUT_SPARES_GRANDCHILDREN`` measured.

.. evd:: A command in a running container costs about 160 ms
   :id: EVD_EXEC_COST
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: docker exec of a command that does nothing took 161 ms on average over 20, and returning 1, 10 and 50 MB of output took 204, 805 and 4935 ms.

   Measured from Git Bash on the host, the container already running. The
   output was ``yes`` cut to size by ``head -c`` inside the container and
   counted on the host.

.. evd:: A file written in a container on Linux belongs to the user it ran as
   :id: EVD_MOUNT_OWNERSHIP_ON_LINUX
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: Through WSL's Ubuntu, whose user is uid 1000, files written into a mounted folder as uid 1000 and as uid 4242 were owned by 1000 and 4242 on the host, and uid 4242 could not read a host file of mode 600.

   The folder was ``/tmp/agp`` in the Ubuntu distribution, mounted with ``-v``.
   As uid 1000 a file could be made in it at mode 755, and as uid 4242 once it
   was 777; uid 4242 was not tried at 755. ``ls -ln`` gave each file its
   writer's uid and gid. A file the host user made with mode 600 was refused
   to uid 4242 with "Permission denied".

   The daemon was Docker Desktop's, reached from the distribution. An engine
   installed on Linux itself was not measured, with root or without.

.. evd:: Answering a run's steps from outside it costs the same as the run grows
   :id: EVD_ANSWER_COST_FLAT
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: A chain of 150 steps a person performs, each answered by its own agconflo answer process, took 50 ms for the first answer and 61 ms for the last, while the record grew from 419 to 25078 bytes.

   A debug build of the command line, a workflow of one scripted entry and 150
   instances of one node type named in the manifest's ``persons``, each bound
   to the one before. Each answer was under 60 characters. The 10th, 50th
   and 100th answers took 53, 52 and 58 ms: process start and the files read
   dominate, and replaying the record through the run is lost in them.

.. evd:: Answering a model's calls from outside the run grows with the calls made
   :id: EVD_CALL_ANSWER_COST_LINEAR
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: A model making 40 calls to a node type a person performs, each answered with about 2000 bytes by its own agconflo answer process, sent one request per answer counted, took 59 ms to 106 ms, and left a record of 112042 bytes.

   The model was a loopback stub asking for a call until its request held 40
   call results, then answering; no provider key was in the environment. The
   record after the 1st, 10th, 20th, 30th and 40th answer held 3552, 28455,
   56345, 84235 and 112042 bytes, about 2.8 kB per call - the windows recorded
   for earlier calls are not copied into later ones. The request the stub
   received grew by about 2.2 kB per call, to 89579 bytes. The calls already
   answered were answered from the record: at each of the six answers whose
   requests were counted - the 1st, 10th, 20th, 30th, 39th and 40th - the stub
   received exactly one.

.. evd:: Text written through docker exec arrives byte for byte
   :id: EVD_WRITE_THROUGH_EXEC_EXACT
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: Text holding a CRLF, UTF-8, quotes, a dollar sign and backticks, piped into sh -c 'cat > "$1"' through docker exec -i with a path holding spaces as the argument, was byte-identical on the host and read back byte-identical by cat.

   Compared with ``cmp`` on the host against the file piped in. The path was
   passed as the positional argument ``$1`` of ``sh -c`` and never became
   part of the command's text.

.. evd:: A timeout inside the container ends only the command it started
   :id: EVD_TIMEOUT_SPARES_GRANDCHILDREN
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: Under busybox's timeout -s KILL 2, a shell running sleep 30 and then echo, and one that also started sleep 40 in the background, returned 137 with what they printed first, and left both sleeps running.

   ``timeout -s KILL 2 sh -c 'echo started; sleep 30; echo never'`` returned
   137 with ``started`` and ``Killed`` on its output; ``ps`` still listed
   ``sleep 30``. With ``sleep 40 &`` before it, both sleeps were listed. The
   output was written to a file in ``/tmp`` and read back, so what a command
   printed before it was ended was kept.

.. evd:: Killing every process after a command leaves only the container's own
   :id: EVD_KILL_ALL_AFTER_A_COMMAND
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: With --init and the container's own process run as root, kill -KILL -1 as the command's user after each command ended all it had left, double-forked included, left no zombie, and could not signal the container's own processes.

   The container ran ``--init`` with ``sleep 300`` as root, everything else as
   in the header, and ``--tmpfs /tmp:mode=1777``. Each command was run by
   ``docker exec -u 1000:1000``. After a sleep left past its time, a
   background sleep, and one double-forked while ignoring TERM and HUP,
   ``ps`` listed only ``docker-init`` and ``sleep 300``. ``kill -KILL 1`` and a
   kill of the ``sleep 300`` as uid 1000 failed with "Operation not
   permitted", and the container kept running.

   Without ``--init``, the same cleanup in a container whose own process was
   ``sleep`` as uid 1000 left every killed process as a zombie, since
   ``sleep`` collects no child: ``ps`` listed ``[timeout]`` and ``[sleep]``
   entries accumulating with each command.

.. evd:: A command's status and docker's own failure are told apart by where each is written
   :id: EVD_STATUS_APART_FROM_DOCKER_FAILURE
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: docker exec exited 1 for an unreachable daemon and a missing container, as for a command exiting 1, while a wrapper writing the command's output to stdout and only its status to stderr gave 3, 0, 137 and 127 alone there.

   The daemon was made unreachable by pointing ``DOCKER_HOST`` at a closed
   port, which failed in 145 ms with "error during connect" on stderr. The
   container was removed before the exec, which failed with "No such
   container". The wrapper ran the command under ``timeout``, its output and
   errors both to a file, then wrote the file to stdout and the status to
   stderr: a command exiting 3 with a line on each stream, one printing past
   its cap, one past its time and one not found gave ``3``, ``0``, ``137`` and
   ``127``. A command closing its own stderr left the status written.

.. evd:: An image absent locally is found absent before anything runs in it
   :id: EVD_PULL_NEVER_REFUSES_ABSENT
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: docker run --pull never with an image digest not present exited 125 in 139 ms, docker image inspect exited 1 for it and 0 for one present, and alpine:3 held timeout and sh.

   The absent image was ``alpine@sha256:`` followed by 64 zeros; the present
   one ``alpine:3`` by the digest ``docker image inspect`` reported for it. In
   that image ``command -v`` found ``/usr/bin/timeout``, a link to
   ``/bin/busybox``, and ``/bin/sh``.

   The digest of zeros exists in no registry either, so this shows that the
   run failed at once, not that it would have refused an image a registry
   holds.

.. evd:: A process's user and group on Linux are readable from its status file
   :id: EVD_UID_READABLE_FROM_PROC
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: In WSL's Ubuntu, the Uid and Gid lines of /proc/self/status gave 1000 four times each, matching id -u and id -g.

   Kernel ``6.18.33.2-microsoft-standard-WSL2``. The four fields are the real,
   effective, saved and file-system ids.

.. evd:: Starting and removing a locked-down container costs about half a second
   :id: EVD_CONTAINER_START_COST
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: Over five containers started with --init and locked down as a tool's is, docker run -d took 297 to 322 ms, the first exec in each 177 to 182 ms, and docker rm -f 186 to 221 ms, while docker image inspect took 147 ms and 137 ms.

   Each container ran ``sleep 60`` from ``alpine:3`` by its digest with
   ``--pull never``, and its first command was ``true`` as uid 1000. The two
   ``image inspect`` times are for that digest, present, and for a digest of
   zeros, absent.

.. evd:: A container removed during a command looks to docker exec like a command that killed its wrapper
   :id: EVD_REMOVED_CONTAINER_LOOKS_KILLED
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: docker exec exited 137 with nothing on stderr when its container was removed during a sleep and when the command killed every process of its user; docker inspect then failed for the first and gave the second as running.

   The first was ``docker exec -u 1000:1000 c sh -c 'sleep 5'``, with ``docker
   rm -f c`` run 1.5 s in; ``docker inspect`` of the container then exited 1
   with "no such object". The second was the sandbox's own wrapper running
   ``kill -KILL -1; kill -KILL 1`` as uid 1000: the wrapper runs as the step's
   user, so the command's ``kill`` ended it too, and ``docker inspect`` gave
   the container ``running``. Its own process, root's, was out of the
   command's reach, as ``EVD_KILL_ALL_AFTER_A_COMMAND`` found.

   A third, ``rm -rf /`` run through the same wrapper, removed the file in
   ``/tmp`` the wrapper writes the output to. The wrapper then wrote "can't
   open /tmp/out" to standard error before the status, and ``docker exec``
   exited 0.

.. evd:: A local model fixes a failing project through its tools, kept to its grant
   :id: EVD_TOOLS_LIVE_RUN
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: Against qwen3.8-27b-ridge on LM Studio, agconflo ran a model node calling read, write and run tools on a failing shell project in a granted git worktree to completion in 39 s: 6 calls, its 3 tests then passing on the host.

   Taken with the ``agconflo`` binary at ``4a5bc46``, built for debugging,
   from a scratch directory: a manifest naming ``read_file``, ``write_file``
   and ``run_command`` as tools, each a node type with a description; a
   workflow of an entry instance giving a task and one instance of a node
   type whose script asks the model once, declaring twelve calls of each
   tool; a model mapping sending its role to ``openai::qwen3.8-27b-ridge`` at
   LM Studio's endpoint, the one model it had loaded; and grants of the
   pinned ``alpine`` image, all three actions, a limit of 30 seconds and 8000
   bytes, no network, and one folder, ``project``, writable, at a git worktree
   of a scratch repository. Every ``*_API_KEY`` variable was removed from the
   process's environment. ``check`` found nothing first.

   The project was ``slug.sh``, which only turned spaces into hyphens, and
   ``test.sh``, of which two of three cases failed. The task, in English,
   named the folder, the command running the tests, and busybox's ``tr``,
   ``sed`` and ``awk``. The model read ``project/slug.sh`` and
   ``project/test.sh`` in one turn, ran the tests, wrote a ``slug.sh`` whose
   ``sed`` expression was broken, wrote it again mended before running
   anything, ran the tests, which passed, and answered with a paragraph
   saying what was wrong and what it changed. The run exited 0 having spent 8
   of a budget of 60.

   Afterwards, on the host, the tests passed; ``git status`` in the worktree
   named ``slug.sh`` alone, whose diff was the one line the model wrote; the
   repository the worktree came from was unchanged; and no container carried
   the run's label. One run of one model on one small task: it shows the
   feature working end to end, and says nothing of how often such a model
   finds its way, or of a task needing the network.

.. evd:: A step's user has no home it can write unless it is given one
   :id: EVD_STEP_HOME_NOT_WRITABLE
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: Run as uid 1000, which neither image's passwd names, a step in alpine and in python:3.14-slim had HOME set to / and could not write there; given HOME=/tmp, the shell's home and Python's were /tmp and writable.

   Each container was locked down as a tool's is, read-only root and a
   writable ``/tmp`` included. ``cd ~ && touch here`` failed with
   "Read-only file system" in both images. With ``docker exec -e HOME=/tmp``
   the same command succeeded, and in the Python image ``Path.home()`` gave
   ``/tmp`` and a ``.cache`` folder could be made under it. No build tool was
   run: which of them write to the home directory was not measured here.

.. evd:: A full /tmp loses a step's output, and the next step's
   :id: EVD_FULL_TMP_LOSES_OUTPUT
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: With /tmp limited to 1 MiB, a command filling it and then printing came back through the wrapper with status 1 and no output at all, and the next command's output was lost too while /tmp stayed full, with status 0 and no word of it.

   The container was alpine's, locked down, with ``--tmpfs
   /tmp:mode=1777,size=1m``; the wrapper was the sandbox's own, which writes a
   step's output to a file in ``/tmp`` before cutting it. The first command
   wrote 2 MB to ``/tmp/big`` and then echoed a word; the second echoed a
   word and removed the file; the third, with ``/tmp`` free again, echoed the
   word and it came back. Neither the command's own error nor the wrapper's
   reached standard error: only the status did.

.. evd:: A container name in use refuses a new container until the old one is removed
   :id: EVD_CONTAINER_NAME_IN_USE
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: docker run --name exited 125 with a conflict naming the container already holding the name, and the same run succeeded once the containers carrying the first one's label had been removed.

   The first container was left running under the name and a label; the
   second run gave "Conflict. The container name ... is already in use by
   container ..." on standard error. ``docker rm -f`` of every container the
   label filter listed freed the name.

.. evd:: The wrapper behaves the same under dash and GNU coreutils
   :id: EVD_WRAPPER_UNDER_DASH
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: In python:3.14-slim, whose sh is dash and whose timeout is GNU coreutils 9.7, the wrapper gave 3 with both streams, 137 after 2.28 s with what was printed first, 992 bytes named cut from 1092, and left only the container's own processes.

   The container was locked down as a tool's is, with ``--init`` and ``sleep
   infinity`` as root; each command ran through the sandbox's own wrapper as
   uid 1000 under a limit of 2 seconds and 100 bytes. The commands were an
   exit 3 writing a line to each stream, ``echo started; sleep 30; echo
   never``, ``seq 1 300``, and a background sleep beside a double fork
   ignoring TERM and HUP; afterwards ``/proc`` listed only ``docker-init``,
   ``sleep infinity`` and the listing, all root's. A command running ``kill
   -KILL -1`` ended its own wrapper and ``docker exec`` exited 137 with
   nothing on standard error, as in alpine
   (``EVD_REMOVED_CONTAINER_LOOKS_KILLED``).

.. evd:: A local model fixes a failing Python project through a tool of its own image
   :id: EVD_TOOL_ENVIRONMENT_LIVE_RUN
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: Against qwen3.8-27b-ridge on LM Studio, a run whose run_tests tool named python:3.14-slim and a container of its own fixed a failing Python project in a granted worktree in 11 s, over 5 calls, its 3 tests then passing.

   Taken with the ``agconflo`` binary at ``9eb2b37``, built for debugging,
   from a scratch directory: the workflow of ``EVD_TOOLS_LIVE_RUN``, with
   ``read_file`` and ``write_file`` as before and a ``run_tests`` tool
   naming the Python image by its digest and the container ``py``; grants of
   the pinned ``alpine`` as their image, the Python image among their
   images, all three actions, 60 seconds and 8000 bytes, no network, and
   ``project`` writable at a git worktree. Every ``*_API_KEY`` variable was
   removed from the process's environment. ``check`` found nothing; with the
   Python image left out of the grants it named ``run_tests`` and exited 4.

   The project was ``slug.py``, whose ``slug`` only turned spaces into
   hyphens, and ``test_slug.py``, of whose three ``unittest`` cases two
   failed. The model read both files in one turn, ran the tests through
   ``run_tests`` - ``python3`` answered, which the alpine image has not -
   wrote ``"-".join(title.lower().split())``, ran them again, and answered
   with a paragraph saying what was wrong. It spent 7 of a budget of 60.

   Afterwards, on the host, the tests passed; ``git status`` in the worktree
   named ``slug.py`` changed, with the one line the model wrote, and two
   files of ``__pycache__`` Python wrote beside it, inside the grant; the
   repository the worktree came from was unchanged; and no container carried
   the run's label. One run, one small task: it shows two environments
   serving one run, and says nothing of how often a model finds its way.

.. evd:: A step as uid 1000 cannot write in a folder root made, on an engine used by root on Linux
   :id: EVD_ROOT_FOLDER_CLOSED_TO_1000
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: On a Docker engine installed on Linux and used by root, a step run as uid 1000 in a container locked down as a tool's is could make neither a file nor a folder in a writable mount of a folder root had made with mode 755.

   Docker Engine 29.3.1 on Linux 6.18.44, with cgroup v1 and the overlayfs
   snapshotter, in a cloud development container whose every process ran as
   root; the image was the ``alpine`` the tests pin. ``touch w/new`` and
   ``mkdir -p w/d`` each failed with "Permission denied", exit 1. The tests
   make their folders as the test's process, with mode 755, and the nine of
   them that write into a folder granted writable failed the same way there.

.. evd:: A step as root without capabilities reaches what root owns and no more
   :id: EVD_ROOT_STEP_WITHOUT_CAPABILITIES
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: On the same engine, a step run as uid 0 with no capabilities wrote into a mount of a root-owned folder as root, but could not read a mode 600 file of uid 4242, chown, or write the image, and could set the setuid bit on a file it wrote.

   The container was locked down as a tool's is, its own process run as uid
   65534 (``EVD_KILL_ALL_AS_ROOT_BESIDE_65534``), and the step ran through
   ``docker exec -u 0:0``, where ``CapEff`` read ``0000000000000000``. A file
   and a folder it made were ``0:0`` on the host. ``cat`` of the other user's
   file gave "Permission denied", ``chown 4242`` of its own file "Operation not
   permitted", ``touch /etc/x`` "Read-only file system", and ``rm -rf`` in a
   read-only mount the same. ``cp /bin/busybox w/bb && chmod u+s w/bb``
   exited 0, and on the host the file was ``-rwsr-xr-x``, root's. Measured in
   ``alpine`` alone.

.. evd:: A root step's cleanup leaves a container whose own process runs as uid 65534
   :id: EVD_KILL_ALL_AS_ROOT_BESIDE_65534
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: With --init and the container's own process run as uid 65534, kill -KILL -1 as a root step with no capabilities ended all it had left, double-forked included, left no zombie, and could not signal the container's own processes.

   The same engine, and a container locked down as a tool's is but for
   ``--user 65534:65534``. After ``sleep 40 &`` and a double fork of ``sleep
   50`` ignoring TERM and HUP, the cleanup left ``ps`` listing only
   ``docker-init`` and ``sleep infinity``, both ``nobody``'s, and the
   listing; ``kill -KILL 1`` and a kill of the ``sleep infinity`` failed with
   "Operation not permitted", and the container kept running. In the pinned
   ``python:3.14-slim`` a background sleep was ended the same way and
   ``/proc`` listed only the container's own processes.

   With the container's own process left as root, the same cleanup ended it:
   26 tests on that engine then failed at a step after it as the engine's
   failure, ``docker exec`` exiting 137 or the container no longer running.

.. evd:: A container's outgoing TLS is intercepted where the host's is, and trusted only with the host's authority
   :id: EVD_CONTAINER_TLS_INTERCEPTED
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: From a bridge-network container, github.com was reached but refused as a self-signed chain, the host's proxy refused the bridge, and on the host network Python 3.14 refused the authority's certificate for its key usage.

   The engine of ``EVD_ROOT_FOLDER_CLOSED_TO_1000``, where the host's own
   HTTPS goes through a proxy whose certificate authority the host trusts
   from a bundle. Each probe was ``urllib.request.urlopen`` in the pinned
   ``python:3.14-slim``. On the bridge network, direct: "self-signed
   certificate in certificate chain", so the connection left the container
   and was intercepted. On the bridge network with the proxy named at the
   bridge's gateway: "Connection refused", the proxy listening on the host's
   loopback only. On the host network with the proxy and the bundle: "CA cert
   does not include key usage extension", Python's own strictness about that
   authority rather than a route refused.

.. evd:: ubc checks a project in a locked-down container once the container trusts the host's authority
   :id: EVD_UBC_IN_A_CONTAINER
   :concerns: TOOL_UBC, TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: In a locked-down container on the bridge network, ubc 0.35.0 checked a clone's 73 documents and answered a Cypher query when the host's CA bundle was at the system path or named by SSL_CERT_FILE, and without it refused as not open source.

   The image was the pinned ``python:3.14-slim`` with ``ubc`` copied in, built
   locally and named by its image id; the container ran with a read-only
   root, no capabilities, no new privileges and ``HOME=/tmp``, with a full
   clone of this repository mounted. With the bundle mounted over
   ``/etc/ssl/certs/ca-certificates.crt``, or mounted elsewhere and named by
   ``SSL_CERT_FILE``, ``ubc check --deny warning`` found no errors and
   ``query cypher`` counted 27 stakeholder requirements; with neither, the
   check exited 1 with "Not determined to be an open source project", which
   is ubc's answer to a licence determination it could not complete.

.. evd:: ubc does not find its licence in a git worktree mounted into a container
   :id: EVD_UBC_REFUSES_A_WORKTREE
   :concerns: TOOL_UBC, TOOL_GIT
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: With the CA trusted, ubc refused a mounted git worktree as not open source, also with the worktree's git directory mounted read-only at its own path, where the clone it came from passed.

   The worktree's ``.git`` is a file naming a directory outside the mounted
   folder. Mounting that directory at the same absolute path, read-only,
   changed nothing; why ubc still found no licence was not investigated.
   The README advises granting a worktree, so a tool that runs ubc has to be
   granted a clone instead.

.. evd:: ubc looks github.com up itself before it goes through a proxy
   :id: EVD_UBC_RESOLVES_GITHUB_ITSELF
   :concerns: TOOL_UBC, TOOL_DSH
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: Behind a proxy on a network resolving no outside name, ubc 0.35.0 refused a clone as not open source and sent the proxy nothing; with github.com's address in /etc/hosts it went through the proxy and answered.

   Measured in the dsh runtime image on dsh's internal network, whose only
   way out is an allowlisting proxy, in fresh clones whose ``origin`` named the
   repository on GitHub over HTTPS and over SSH alike, the proxy named by its
   host name and by its address alike. The same clone passed on the bridge
   network with no proxy. On the host, given the proxy's address in
   ``HTTPS_PROXY``, ubc connected to the proxy alone after a lookup and
   answered; the proxy's log showed one ``CONNECT github.com:443`` a passing
   run. With an address in ``/etc/hosts`` that was not GitHub's, it refused
   again and sent the proxy nothing. A dsh session in the repository
   therefore needs github.com resolving to GitHub's address for ``ubc`` to
   answer.

.. evd:: The issue workflow's image builds behind a proxy only when given it
   :id: EVD_ISSUE_IMAGE_NEEDS_THE_PROXY
   :concerns: TOOL_DOCKER, WORKFLOW_ISSUE
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: Behind dsh's proxy, the apt-get of the issue workflow's Dockerfile exited 100; given the proxy variables of the environment as build arguments, the image built in 22 s, and with none set they passed nothing.

   ``workflows/issue/prepare.sh`` run in a dsh session's container, whose only
   way out is the proxy its environment names: a container a build runs gets
   none of the environment, so ``apt-get update`` reached nothing. A build
   argument named without a value takes the value of the environment and is
   left out when the variable is unset; on the development machine, with no
   proxy set, the image built as before. Every build gives a new image id,
   the old script's too, since the build attaches its provenance with a time:
   whether the workflow is prepared cannot be read from the id staying the
   same.

.. evd:: Docker in a dsh session writes only its /tmp and its caches
   :id: EVD_DSH_DOCKER_CONFINED
   :concerns: TOOL_DSH, TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: Through the Docker daemon dsh's sessions reach, a container could not write the projects' folder, a privileged one saw the daemon's own root, none reached the outside but through the proxy, and the 440 tests passed.

   On the development machine dsh's sessions are given a Docker daemon of
   their own in a system container, which sees the projects' folder
   read-only, and dsh's ``/tmp`` and cache folder at the paths dsh sees them
   at; nothing of the host. A ``touch`` in a mounted projects' folder failed;
   ``--privileged`` with ``/`` mounted listed the daemon's container, not the
   host; ``wget`` straight out failed and through the proxy reached only what
   the proxy allows; a file a container wrote as root into ``/tmp`` came out
   owned by root, as with a daemon on the host. In a clone under ``/tmp`` the
   workspace's tests ran against it and passed, and the issue workflow ran on
   its ``wrap`` fixture through understanding the task, the checks on the
   untouched code and confirming the defect before it was stopped.

.. evd:: A single file bind-mounted read-only into a locked-down container stays unchanged and is trusted by ubc
   :id: EVD_TRUST_FILE_MOUNTS_READ_ONLY
   :concerns: TOOL_DOCKER, TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: A CA bundle bind-mounted read-only at /etc/agconflo/trust.pem into a read-only-root container could be neither removed nor written by a root or a 1000 step, and ubc trusted it through SSL_CERT_FILE.

   The engine of ``EVD_UBC_IN_A_CONTAINER``, and a container made as the
   sandbox makes one: ``--init``, the bridge network, a read-only root, a
   ``/tmp`` in memory, no capabilities, no new privileges and its own process
   as 65534, with a full clone mounted writable at ``/work/repo``. The host's
   bundle, copied to a path holding a comma and a space, was mounted with
   ``readonly`` at a target outside ``/work`` that the image does not hold;
   the engine made the mount point on the read-only root itself.

   As root and as 1000, ``rm`` answered "Read-only file system"; appending
   answered the same for root and "Permission denied" for 1000; the host file
   compared equal afterwards. ``docker inspect`` listed the two mounts, the
   file's as not writable.

   With the licence cache in the clone's ``docs/.ub_cache`` removed first,
   ``ubc check --deny warning`` without ``SSL_CERT_FILE`` exited with "Not
   determined to be an open source project", and then with it set found no
   errors, and ``query cypher`` counted 27 stakeholder requirements. Two
   confounds were met on the way and removed: a clone whose ``origin`` named
   the local path rather than the GitHub repository was refused whatever was
   trusted, and a run after a passing one passed without the file, answered
   from that cache.

.. evd:: A workflow's tool runs ubc through agconflo once the grants name the host's authorities
   :id: EVD_UBC_THROUGH_AGCONFLO
   :concerns: TOOL_UBC, TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-09-26
   :observation: Through agconflo at bbc6f2c, a DeepSeek model ran ubc check and a Cypher query in a tool container in 6 s, "No errors found." and 27 goals; with the grants' trust line removed, both answered "Not determined to be an open source project".

   Taken with the ``agconflo`` binary built for debugging, from a scratch
   directory, as ``EVD_TOOLS_LIVE_RUN`` was: a manifest naming one tool,
   ``run_ubc``, running commands in the image of ``EVD_UBC_IN_A_CONTAINER``
   in a container of its own; a workflow of an entry instance giving a task
   and one instance whose script asks the model once, declaring four calls
   of the tool; ``deepseek/deepseek-v4.1-flash`` through OpenRouter, allowed
   by the maintainer for testing, its key given to that one process; and
   grants of the network, the ``run`` action, a limit of 120 seconds, and
   one folder, ``repo``, writable, at a fresh clone of this repository whose
   ``origin`` names it on GitHub. ``trust`` named the host's bundle. ``check``
   found nothing first.

   The task named the two commands. The model called the tool twice in one
   turn, with each command as written, and answered with what each printed:
   the check's "No errors found." over 74 files, and the query's one row,
   27. The run exited 0; no container carried its label afterwards.

   The control was the same run with the clone's ``docs/.ub_cache``, which
   the first run had written, removed, and the grants without ``trust``: it
   exited 0 too, the model reporting both commands answering "Not determined
   to be an open source project" after "No license provided or found".

.. evd:: A tool step could run only part of Agconflo's commit gate
   :id: EVD_GATE_NEEDS_A_CONTAINER_ENGINE
   :concerns: TOOL_DOCKER, TOOL_NEXTEST
   :evd_kind: measurement
   :observed_on: 2026-12-12
   :observation: In the issue workflow's tool image, cargo fmt and clippy passed and the workspace built offline in 20 s, while cargo nextest failed every sandbox test, each starting containers, and the documentation gates could not run.

   Measured for ``Felix-Ruh/agconflo-issues#7``, in a tool container as the
   sandbox makes one, with no network and no container engine. The issue
   workflow commits only when the project's checks pass on the final state,
   so on Agconflo itself it could commit a change that had not passed the
   gate the repository requires; a stopgap kept it from being run there
   until ``EVD_GATE_RUNS_IN_A_TOOL_STEP``.

.. evd:: Agconflo's whole commit hook ran in a tool step of the issue workflow, and refused when it failed or skipped
   :id: EVD_GATE_RUNS_IN_A_TOOL_STEP
   :concerns: TOOL_DOCKER, TOOL_DSH, TOOL_UBC, TOOL_NEXTEST
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: run.sh --gate with Agconflo's profile passed the whole hook, 456 tests and every docs gate, in 64 s on this machine and 66 s from dsh; a failing test and a clone without ubc each came to exit 4.

   On this machine the step's engine ran under ``sysbox-runc``; from dsh,
   through its daemon, privileged with ``--privileged-engine``, the proxy
   and ``github.com``'s address from dsh's container. The tool image held
   Docker's command line and ``jq``; the clone, ``tools/ubc`` and
   ``tools/cargo-nextest`` copied in and its ``origin`` on GitHub; the crate
   cache was warm. ``ubc check`` found no errors, the Cypher gates and the
   test runs' check passed, and the engine tests ran inside the step's
   engine, starting engines of their own there; two older container tests
   took over 10 s of the 20 s nextest allows.

   The controls: a clone whose one commit made ``classic_store_told`` fail
   ended "tests failed" and exit 4; a profile copying no ``ubc`` made the
   hook print "ubc is not installed - skipping the docs gate" and then
   "pre-commit: ok", and the profile's gate failed it, exit 4.

.. evd:: A locked-down step used a Docker engine beside it that reached only what the step was granted
   :id: EVD_ENGINE_BESIDE_A_STEP_CONFINED
   :concerns: TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: A locked-down step's docker:dind engine under sysbox-runc on an internal network saw the granted folders and a shared /tmp at the step's paths, kept a read-only folder read-only even to privileged remounts, and nothing more.

   On Linux 7.3 with Docker 29.10.2 and Sysbox CE 0.7.2, in throwaway
   containers. The step ran as 1000 in the sandbox's lock-down, with
   ``DOCKER_HOST`` naming the engine; the engine, ``docker:dind`` 29.10.2,
   mounted the same folders at the same paths and a volume on ``tmpfs`` of 16
   MiB and mode 1777 at ``/tmp``, which the step mounted too, both on a
   network created ``--internal``.

   A container the engine started read a granted file and a file the step had
   written in ``/tmp``, and the step read back what it wrote there. Writing
   into the folder granted read-only answered "Read-only file system", and so
   did it from a privileged container after ``mount -o remount,rw``. A
   privileged container mounting ``/`` listed the engine's files; ``wget`` to
   a public name found no address, and pulling an image failed to resolve the
   registry. A file a container wrote as root into the writable folder was
   root's on the host.

.. evd:: A privileged Docker engine inside a confined daemon was kept to it
   :id: EVD_ENGINE_PRIVILEGED_IN_A_CONFINED_DAEMON
   :concerns: TOOL_DOCKER, TOOL_DSH
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: Through dsh's Docker daemon, a Sysbox container without sysbox-runc, a docker:dind engine started privileged answered in 16 s, ran a loaded image, and a privileged container it started saw the engine's root, not the machine's.

   The daemon of ``EVD_DSH_DOCKER_CONFINED``, Docker 29.10.2; the step was
   ``docker:cli`` locked down as the sandbox locks one, on an internal network
   with the engine. Its runtimes listed no ``sysbox-runc``, so the engine
   could not be started under it there. The 16 s were before the engine was
   told that it listens without TLS on purpose
   (``EVD_ENGINE_SLOWED_WITHOUT_TLS_OFF``).

.. evd:: An image saved by its digest alone was loaded without its name
   :id: EVD_SAVED_IMAGE_LOSES_ITS_DIGEST_NAME
   :concerns: TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: An image saved by its digest reference was loaded by ID alone, and running that reference with no network failed to reach the registry; with io.containerd.image.name set in the saved index, it was loaded under the reference and ran.

   Saved from Docker 29.10.2 and loaded into ``docker:dind`` 29.10.2 under
   Sysbox. The archive's ``index.json`` listed one manifest, the image's
   index, with no annotation naming it. Annotated with the reference in full,
   ``docker.io/library/alpine@sha256:...``, in a fresh engine, it was named
   and ran with ``--pull never``; annotated with it as the grants write it,
   ``alpine@sha256:...``, the engine reported loading it under that
   reference too. The tests' Python image, 44 MB saved, was saved and loaded
   in a second each way.

.. evd:: An image saved from Docker's classic store carried another digest than the one it was pulled by
   :id: EVD_CLASSIC_STORE_SAVES_ANOTHER_DIGEST
   :concerns: TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: Saved from a daemon on the classic store, alpine@sha256:294b... came as a manifest of sha256:d1e0...; annotated with its reference and loaded, an engine said it loaded it under that reference and could not run it.

   First seen in CI, where the engine tests found the loaded image missing;
   GitHub's runners keep images in the classic store. Reproduced under
   Sysbox with two ``docker:dind`` 29.10.2 engines, one started with
   ``--feature containerd-snapshotter=false``, whose ``docker info`` gave the
   driver ``overlay2`` with no ``driver-type``, where the containerd store
   gave ``overlayfs`` and ``io.containerd.snapshotter.v1``. The classic one
   pulled the image by its digest and saved an index listing a single
   manifest of its own digest; the other ran ``--pull never`` of the
   reference and was told "No such image". The same run there also showed
   ``docker info`` against an unreachable daemon exiting 0 with no runtimes.

.. evd:: A run folder the Docker daemon could not write failed the run late and unclearly
   :id: EVD_RUN_FOLDER_UNSHARED_FAILS_LATE
   :concerns: TOOL_DSH, TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: From dsh, run.sh --gate with its run folder in the checkout, which dsh's daemon mounts read-only, ran 7 s and ended "the project's checks do not pass (exit status 128)"; with the folder checked first, it was refused at once naming why.

   The maintainer's words of 2026-12-13, of the prompt "Use the new workflow
   to fix issue 2" typed in dsh: "I always want to run it from the dsh
   agconflo workspace, that's the point. I don't want to run something
   extra", and "the prompt I said in the last dsh chat should just work". So
   nothing a run needs may hang on the agent choosing it right. Measured with ``AGCONFLO_DAEMON_CONFINED=true``
   in place of ``--privileged-engine``: with no ``--out`` the run folder was
   made under ``/tmp``, which dsh shares with its daemon, and the checks
   passed in 30 s; with neither the variable nor the flag, the run was
   refused naming both. A shell command of a dsh session that outlasts its
   limit is made a background job, not ended (``promoteOnTimeout`` in
   ``dsh-tool-bash``), and the ``agconflo`` built on this machine runs in
   dsh's container, needing glibc 2.39 of its 2.41.

.. evd:: ubc in a container of dsh's daemon checked a project only given both the proxy and github.com's address
   :id: EVD_UBC_IN_DSH_NEEDS_PROXY_AND_HOST
   :concerns: TOOL_UBC, TOOL_DSH, TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: In a locked-down container on the bridge of dsh's daemon, ubc check found no errors given HTTPS_PROXY and a host entry for github.com, and with either alone answered "Not determined to be an open source project".

   A fresh clone of this repository whose ``origin`` names it on GitHub,
   its licence cache removed before each run, mounted writable, in the pinned
   Python image as 1000 with no capabilities and a read-only root. The proxy
   was dsh's, by its address; ``github.com``'s address was the one dsh's
   container resolves it to.

.. evd:: A licence cache carried into a fresh clone did not let ubc check without the network
   :id: EVD_UBC_CACHE_DOES_NOT_TRAVEL
   :concerns: TOOL_UBC
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: With no network, ubc answered "Not determined to be an open source project" in a fresh clone, and again with the main checkout's docs/.ub_cache copied into it.

   A clone whose ``origin`` names the repository on GitHub, in a container
   with ``--network none``, as 1000. The cache held two version folders and
   its tag file; whatever it holds was not found for the clone's path.

.. evd:: A Docker daemon listening without TLS slowed its own start by 15 s unless told so
   :id: EVD_ENGINE_SLOWED_WITHOUT_TLS_OFF
   :concerns: TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-13
   :observation: docker:dind 29.10.2 started with DOCKER_TLS_CERTDIR empty logged "Startup is intentionally being slowed down" and answered after 17 s; started as dockerd --host=tcp://0.0.0.0:2375 --tls=false it answered after 1.7 s.

   Under Sysbox, timed from ``docker run`` to the first ``docker info`` that
   answered, asked every quarter second. The log named the way out: "You can
   override this by explicitly specifying '--tls=false'". The engine listens
   on a network that joins it to one container alone
   (``DEC_ENGINE_BESIDE_EACH_CONTAINER``).

.. evd:: A Docker engine holding the issue workflow's three images took 6.4 s to make
   :id: EVD_ENGINE_COST_PER_CONTAINER
   :concerns: TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: An engine beside a container as the sandbox makes one, under Sysbox, answered after 1.9 s and held alpine, python and docker:dind after 0.25 s, 1.6 s and 2.6 s more: 6.4 s in all.

   A shell script doing what the sandbox does for a container whose grants
   give an engine: an internal network, a volume in memory for ``/tmp``, the
   pinned ``docker:dind`` 29.10.2 created under ``sysbox-runc`` as
   ``dockerd --host=unix:///var/run/docker.sock --host=tcp://0.0.0.0:2375
   --tls=false``, started, asked ``docker info`` every quarter second, then
   each image of the issue workflow's profile for Agconflo saved and loaded
   into it in turn: alpine (14 MB), python (176 MB) and docker:dind
   (442 MB). Run once, on 4 cores of a machine shared with other work. Every
   container, network and volume it made was removed after.

.. evd:: A run step's output composed of its status line and its output renders as the one text did
   :id: EVD_RUN_PARTS_RENDER_AS_BEFORE
   :concerns: TOOL_DOCKER, TOOL_NEXTEST
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: With a run step answered by its status line and its output composed, 284 tests of three crates passed, a stub model calling the step was sent exit status 3 and the output as before, and a script read the status as a part.

   A prototype on c026ca7, rolled back afterwards, measured before the
   build. The three crates were agconflo-runner, agconflo-lua and
   agconflo-cli; the stub was sent the tool message ``exit status 3``, a
   line end, ``out`` and a line end, the bytes it was sent before. The
   tests ran under nextest with Docker, the end-to-end ones in
   real containers; the only tests touched were the tool performer's own,
   made to compare the rendering of the new answer, and every assertion of
   the runner's and the command line's on ``exit status N`` followed by the
   output ran untouched. An output with nothing printed rendered
   ``exit status 0`` and a line end, as before. A record whose run step's
   output was composed was answered by the binary of c026ca7, and one whose
   output was text by the prototype's: both runs completed, the first
   keeping the parts, the second reading text. The record of the issue
   workflow's edit stage, six run steps, grew from 18524 to 19768 bytes.
   With the composition taken out again, a script reading the status line's
   parts failed with "attempt to index a nil value (local 'line')", and the
   test of the stub's message still passed.

.. evd:: A root copier with three capabilities copied a clone into a volume exactly in 342 ms
   :id: EVD_COPY_BY_A_ROOT_COPIER
   :concerns: TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: A root copier with only CHOWN, DAC_OVERRIDE and FOWNER, no network and the folder read-only copied a 119 MB clone into a volume in 342 ms, owners, modes and links kept; a copier as the person skipped an unreadable file.

   The copier was a container of the pinned alpine running ``cp -a /from/.
   /to/`` into an empty volume. The copy kept a mode-000 file unreadable to
   the step and the copy's root owned by the person. A copier as the person
   after a root chown took 552 to 858 ms and skipped the unreadable file;
   ``docker cp -a`` took 181 ms but left the copy's root owned by root, where
   the step could not add a file.

   On the development machine, Docker's root on btrfs on one disk and the
   clone on btrfs on another, so the volume is a real copy, not a reflink.
   The same copier in the pinned python image, GNU cp where alpine's is
   busybox's, gave the same copy. The clone held 536 entries, most of the
   bytes the two tool binaries a profile copies into it. Copying the folder
   itself into ``/work`` was refused by Docker on a read-only root. The
   step then wrote a file at the copy's root in each case but ``docker
   cp``'s ("touch: project/probe_x: Permission denied").

.. evd:: A container a step's Docker engine started read and wrote the step's copy and the folder stayed as it was
   :id: EVD_COPY_SEEN_BY_THE_ENGINE
   :concerns: TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: A container a step's Docker engine started under Sysbox read and wrote the step's copy volume, its file owned by 0:0 as the step saw it; the folder was unchanged, and removing the volume removed all of it.

   The copy volume was mounted at ``/work/project`` in the step's container
   and in its engine; the container the engine started was given it with
   ``-v /work/project:/p`` and wrote ``inner.txt``. A shell script did what
   the sandbox does for a container whose grants give an engine, with the
   copy made by the copier of ``EVD_COPY_BY_A_ROOT_COPIER`` first. Run once;
   every container, network and volume it made was removed after.

.. evd:: Values handed to a fixed command as arguments reached it unchanged and ran nothing of their own
   :id: EVD_FIXED_COMMAND_VALUES_LITERAL
   :concerns: TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-17
   :observation: Through agconflo run, a command fixed as printf "[%s]" "$1" and handed x"; touch w/injected; $(touch w/substituted) `touch w/ticked` -n printed it unchanged and made no file; eight texts of quotes, $ and line endings came back exact.

   Taken on the development machine by the tests ``fixed_command_end_to_end``
   of ``agconflo-cli`` and ``fixed_command_performed`` of
   ``agconflo-runner``, in the image the tests pin and the container the
   sandbox makes. The second also handed eight texts of the kind ``any_text``
   makes (CRLF and CR line endings, UTF-8, quotes, ``$``, backticks) to
   ``printf '%s' "$1"``, and each came back byte for byte.

   Before the engine had it, the drafted ``read``, ``search`` and ``list``
   commands of Felix-Ruh/agconflo-issues#42 were run the same way in the
   issue workflow's image on a read-only clone. They took ``x"; echo
   INJECTED; "`` as a path (``no such file``), and ``$(echo INJECTED)``
   and ``--files`` as patterns that matched nothing; none of them ran.

.. evd:: An engine removed without -v leaves its Docker volume behind
   :id: EVD_ENGINE_REMOVAL_LEAVES_ITS_VOLUME
   :concerns: TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: The pinned docker image declares /var/lib/docker a volume; a container given an anonymous volume and removed by docker rm -f left it, by docker rm -f -v did not; the machine held 1,620 dangling volumes, 28.88 GB.

   ``docker image inspect`` of the issue workflow's ``ENGINE`` gave
   ``{"/var/lib/docker":{}}``; the removal was tried on a container of the
   pinned ``alpine`` run with ``-v /probe-volume``. ``Sandbox`` removes the
   containers it made, the engine beside a tool container among them, and
   clears leftovers, with ``docker rm -f`` and no ``-v``
   (``crates/agconflo-runner/src/sandbox.rs`` on ``main`` at af61d56), so
   each engine of a test or of a run's tool step leaves its
   ``/var/lib/docker`` behind. ``docker system df`` read 1,630 local volumes,
   10 in use, 28.88 GB of 50.67 GB reclaimable (Felix-Ruh/agconflo-issues#34).

.. evd:: A file only its owner may read, mounted read-only, is read by the step user and by no other
   :id: EVD_SECRET_FILE_READ_BY_THE_STEP_USER
   :concerns: TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: A dummy key of mode 600, bound read-only at /run/secrets/demo into a container made as the sandbox makes its own, was read by the caller's user and could not be written; as user 1234 it could not be read.

   The container was the pinned ``alpine`` run with ``--network none
   --read-only --cap-drop ALL --security-opt no-new-privileges`` and
   ``--user`` the caller's ids, as ``Sandbox`` runs its steps
   (``CREQ_SANDBOX_STEP_USER``), and the file bound with ``--mount
   type=bind,...,dst=/run/secrets/demo,readonly``. ``cat`` printed the
   dummy value, ``ls -l`` showed it owned by the caller with mode
   ``-rw-------``, and a write gave ``Read-only file system``. Run as user
   1234, ``cat`` gave ``Permission denied``. Docker made the mount point on
   the read-only root by itself. Measured while planning
   Felix-Ruh/agconflo-issues#51.

.. evd:: A command handed as an environment variable runs as its text says, its arguments kept apart
   :id: EVD_SETTING_RUN_FROM_THE_ENVIRONMENT
   :concerns: TOOL_DOCKER
   :evd_kind: measurement
   :observed_on: 2026-12-18
   :observation: Agconflo's GRAPH and IMPACT commands, handed with docker run -e and run as sh -c "$graph" graph "$1", answered a query holding quotes and an impact analysis; a value holding line ends, both quotes, a backslash and $ ran as its own text.

   Taken on Linux, the container run as the caller's user with
   ``HOME=/tmp`` and the project mounted read-only at ``/work/project``,
   with Docker's default network, which ``ubc`` needs
   (``EVD_UBC_RESOLVES_GITHUB_ITSELF``), and none of the flags above.
   The query ``MATCH (w:workflow) WHERE w.title CONTAINS "issue" RETURN
   w.id, w.path``, handed as ``$1``, returned ``WORKFLOW_ISSUE``; ``impact``
   of ``DEC_ISSUE_WORKFLOW_GRAPH_NODE`` printed its directions. In the
   pinned ``alpine``, a value of two lines holding ``'``, ``"``, ``\`` and
   ``$HOME``, run as ``sh -c "$setting" s "$1"``, ran as that shell text,
   and an argument holding a quote, a line end and ``$e`` reached it as
   data. The commands are those ``workflows/issue/compose.sh`` writes into
   the manifests on ``main`` at 4911e56, which refuses a command holding a
   line end and escapes ``"`` and ``\`` for TOML first. Measured while
   planning Felix-Ruh/agconflo-issues#53.

.. evd:: One run of all tests in a tool's engine wrote 4 to 5 GB to the disk of the machine's engine
   :id: EVD_ENGINE_DATA_WRITES
   :evd_kind: measurement
   :observed_on: 2026-12-29
   :concerns: COMP_SANDBOX
   :observation: On a machine whose engine keeps its volumes on btrfs, a run of all of Agconflo's tests in a tool's engine wrote 4 to 5 GB there in some 600 commits; 20 empty containers wrote 326 MB, and 131 MB with the data on another disk.

   The first three times, by the disk's own count over the minutes of the run, as the
   step that writes the old behaviour back tried its edits; the 20 containers once each, in
   an engine under ``sysbox-runc``, 12 s and 11 s. Each container that ends has the file
   system write its state out, 25 to 30 MB on that machine, whatever the container did.

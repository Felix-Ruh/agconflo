====================================
A tool in its environment test cases
====================================

How each requirement in ``components/environment`` and
``features/environment`` is to be checked, and the case that checks the
narrowing of ``CREQ_RUNNER_REFUSES_UNGRANTED``. Results are never written
here: they are imported from the test runner.

A case's id is the path of the Rust test that implements it, uppercased. The
cases live in ``agconflo-runner``'s modules ``grants``, ``project``,
``sandbox`` and ``runner``, and in ``agconflo-cli``'s integration test file
``command``.

A case about what a container does uses Docker, the image the tests pin by its
digest, and ``python:3.14-slim`` pinned by its own, both named in
``evidence/tools``, and a case of a Docker engine ``docker:dind`` 29.10.2,
pinned too, under ``sysbox-runc`` where the engine has it and privileged
elsewhere; it fails with a message naming what is missing when any is
(``DEC_TESTS_NEED_DOCKER``). The runner's handling of environments is checked
against the stand-in for the sandbox, which records the container and the
image each step was asked in. No case reaches the network or a provider.

.. test_case:: A grants file gives the images it allows beside its image
   :id: TEST_GRANTS_READS_IMAGES
   :verifies: CREQ_GRANTS_READS_IMAGES
   :test_kind: positive
   :coverage: full

   A grants file naming its image and two images by digest gives both, in its
   order, beside the image; one naming no ``images`` gives none.

   Catches: the images dropped, the grants' own image counted among them.

.. test_case:: An image the grants allow by tag is refused at that image
   :id: TEST_GRANTS_TAGGED_IMAGES_REFUSED
   :verifies: CREQ_GRANTS_REFUSES_TAGGED_IMAGES
   :test_kind: error_path
   :coverage: full

   ``images`` holding a pinned image then ``python:3``, and one holding
   ``python:3`` alone, are each refused at ``python:3``, its line and column;
   one holding only pinned images is read - the control.

   Catches: only the first of the images checked.

.. test_case:: A grants file gives the size of /tmp, 256 MiB unless it says
   :id: TEST_GRANTS_TMP_LIMIT_READ
   :verifies: CREQ_GRANTS_READS_TMP_LIMIT
   :test_kind: positive
   :coverage: full

   ``tmp = 1048576`` under ``limits`` gives 1048576; no ``tmp`` gives
   268435456; ``tmp = 0`` is refused as the other limits' zero is.

   Catches: an absent size read as none.

.. test_case:: A manifest gives each tool its image and container, or the shared one
   :id: TEST_PROJECT_READS_TOOL_ENVIRONMENT
   :verifies: CREQ_PROJECT_READS_TOOL_ENVIRONMENT
   :test_kind: positive
   :coverage: full

   A ``[tools]`` table with one tool as a string, one as a table naming only
   its action, one naming an image and the container ``py``, and two naming
   the container ``build`` and no image. What is read gives the first two no
   image and the container ``tools``, the third its image and ``py``, and the
   last two no image and ``build``.

   Catches: an entry written as a string refused, a tool naming no container
   given one of its own.

.. test_case:: A tool's environment named wrongly is refused at that tool
   :id: TEST_PROJECT_ENVIRONMENT_FAULTS_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_ENVIRONMENT_FAULTS
   :test_kind: error_path
   :coverage: full

   Each refused at the tool: an image ``python:3``; containers named
   ``Build``, ``a b``, ``-x``, ``.x``, ``a/b`` and the empty name; two tools
   naming ``build`` with two different images; one naming ``build`` with an
   image and another naming it with none; and one naming an image and no
   container beside one naming neither, the two then sharing ``tools``. ``b.u_i-l0`` is read, and two
   tools naming ``build`` with one image are - the controls.

   Catches: a tagged image accepted, a container name the engine refuses
   passed on, two images in one container accepted.

.. test_case:: Each container name has its own container, made from its image and named after the run
   :id: TEST_SANDBOX_CONTAINER_PER_NAME
   :verifies: CREQ_SANDBOX_CONTAINER_PER_NAME
   :test_kind: positive
   :coverage: full

   With Docker: a step in ``a`` of the pinned image writes a file in
   ``/tmp``; a second step in ``a`` reads it; a step in ``b`` of the Python
   image finds no such file and runs ``python3``, which ``a`` has not. Two
   containers carry the run's label, named ``agconflo-``, eight hexadecimal
   digits the same for both, ``-a`` and ``-b``. A container left under the
   name ``-a`` by a killed run, carrying the label, is removed before ``a`` is
   made rather than refusing it.

   Catches: every step in one container, a container made at every step, a
   killed run's container of the same name left.

.. test_case:: Two runs' containers of one name are apart and released apart
   :id: TEST_SANDBOX_RUNS_RELEASED_APART
   :verifies: CREQ_SANDBOX_CONTAINER_PER_NAME, CREQ_SANDBOX_RELEASES_A_RUN
   :test_kind: positive
   :coverage: full

   With Docker, one sandbox asked for the container ``tools`` of the run it
   was made for and of an invoked run's record file: a file the first writes
   in ``/tmp`` the second does not see, and the two are named apart, each by
   its own run's eight digits. Released, the invoked run's container is gone
   and the other still answers with its file; asked again, the invoked run's
   is made anew, empty. Then two runs' containers ``build`` with a Docker
   engine each, both alive at once and both answering; released, the invoked
   run's container, engine, network and volume are gone and the other's
   remain and answer. Dropping the sandbox removes the rest.

   Catches: a container of the name made for another run used, the invoking
   run's container removed, an engine, network or volume of the released run
   left, two runs' engines of one name refused for their names.

.. test_case:: The wrapper keeps its statuses, limits and cleanup in the Python image
   :id: TEST_SANDBOX_WRAPPER_IN_ANOTHER_IMAGE
   :verifies: CREQ_SANDBOX_CONTAINER_PER_NAME
   :test_kind: error_path
   :coverage: partial

   With Docker, in the Python image, whose ``sh`` is dash and whose
   ``timeout`` is GNU's: an exit 3 comes back as 3 with both streams; a
   command past a limit of two seconds as 137 with what it printed first; an
   output past 100 bytes cut to both ends naming the bytes cut; and a
   background process and a double fork are gone by the next step.

   Catches: a step made in another image that works in the letter and loses
   its limits.

.. test_case:: A step's home folder is one it can write
   :id: TEST_SANDBOX_STEP_HOME
   :verifies: CREQ_SANDBOX_STEP_HOME
   :test_kind: positive
   :coverage: full

   With Docker, in both images: ``cd ~ && touch here`` succeeds, and a second
   step finds the file there.

   Catches: the image's home left.

.. test_case:: A container's /tmp holds no more than the grants give it
   :id: TEST_SANDBOX_TMP_LIMITED
   :verifies: CREQ_SANDBOX_TMP_LIMIT
   :test_kind: error_path
   :coverage: full

   With Docker, under a ``tmp`` of 1 MiB: writing 2 MB to ``/tmp`` fails,
   and ``df`` gives ``/tmp`` a size of 1 MiB. Under the default, ``df`` gives
   256 MiB - the control.

   Catches: no limit.

.. test_case:: A step ending with /tmp full is told so, and no other
   :id: TEST_SANDBOX_FULL_TMP_TOLD
   :verifies: CREQ_SANDBOX_TELLS_FULL_TMP
   :test_kind: error_path
   :coverage: full

   With Docker, under a ``tmp`` of 1 MiB: a step filling ``/tmp`` and
   echoing a word comes back with its status and the line saying ``/tmp`` is
   full; the next step, while it stays full, too. A step printing nothing
   with ``/tmp`` not full comes back empty, without the line - the control.

   Catches: nothing said, the line said when ``/tmp`` is not full.

.. test_case:: Each image is found ready or reported by its name
   :id: TEST_SANDBOX_EACH_IMAGE_READY
   :verifies: CREQ_SANDBOX_EACH_IMAGE_READY
   :test_kind: error_path
   :coverage: partial

   With Docker: the pinned image and the Python image are each ready; a
   digest present nowhere is reported absent, naming that digest, and is not
   pulled.

   Catches: a report without the image it is about. Only the grants' image
   asked about is the runner's to catch, in
   ``TEST_RUNNER_REFUSES_UNGRANTED_IMAGE``.

.. test_case:: A step is performed in its tool's container and image
   :id: TEST_RUNNER_STEPS_IN_THEIR_ENVIRONMENT
   :verifies: CREQ_RUNNER_STEPS_IN_THEIR_ENVIRONMENT
   :test_kind: positive
   :coverage: full

   Against the stand-in: a workflow of a ``read`` tool naming nothing, a
   ``run`` tool naming the container ``build`` and an image, and a model
   calling a third tool naming the container ``other``. Each step was asked
   in its tool's container and image: ``tools`` and the grants' image, then
   ``build`` and its image, then ``other`` - the called tool's, not its
   caller's.

   Catches: every step in the grants' image, a call's step in its caller's
   environment.

.. test_case:: A tool whose image the grants do not name or the sandbox does not find is refused
   :id: TEST_RUNNER_REFUSES_UNGRANTED_IMAGE
   :verifies: CREQ_RUNNER_REFUSES_UNGRANTED_IMAGE
   :test_kind: error_path
   :coverage: full

   Against the stand-in: two tools naming images the grants do not list are
   refused naming both; a tool naming an image the grants list, which the
   stand-in finds absent, is refused naming that image, and the stand-in was
   asked about each distinct image once. None takes the record file. A tool
   naming the grants' image by its digest starts - the control.

   Catches: an image outside the grants performed in, only the first such
   tool named, only the grants' image asked about.

.. test_case:: An engine out of reach refuses no run, and its first tool step is left awaiting
   :id: TEST_RUNNER_UNREACHABLE_ENGINE_NOT_REFUSED
   :verifies: CREQ_RUNNER_REFUSES_UNGRANTED
   :test_kind: error_path
   :coverage: partial

   Against a stand-in reporting the engine out of reach, and failing every
   step as the engine's failure: a start goes on to its first tool step and
   stops awaiting it with the failure beside it; an answer of that step, with
   the engine still out of reach, is taken, and the run goes on to its next
   tool step and stops there alike. The check of the same project reports
   the engine.

   Catches: a run refused for an engine out of reach, which is what the
   revision in ``DEC_CHANGE_RUNNER_REFUSES_UNGRANTED`` removes; against the
   code before it, both are refused.

.. test_case:: A check reports a tool's image the grants do not name
   :id: TEST_RUNNER_CHECK_REPORTS_TOOL_ENVIRONMENT
   :verifies: CREQ_RUNNER_CHECKS_TOOL_ENVIRONMENT
   :test_kind: error_path
   :coverage: full

   Against the stand-in: a check of a manifest whose tool names an image the
   grants do not list reports that tool; with the stand-in finding that image
   absent once it is listed, reports that image; and was asked for no
   container.

   Catches: a check reporting only the grants' image.

.. test_case:: A tool's steps run in the image the manifest names for it
   :id: TEST_RUNNER_ENVIRONMENTS_END_TO_END
   :verifies: FEAT_TOOL_WORKS_IN_ITS_ENVIRONMENT
   :test_kind: positive
   :coverage: partial

   With Docker: a workflow whose ``run`` tool naming the Python image runs
   ``python3 -c`` printing a sum, and whose ``run`` tool naming nothing runs
   ``command -v python3``. The first step's output holds the sum, the second
   says ``python3`` is not there, and each wrote into ``/tmp`` through
   ``~``.

.. test_case:: Tools naming one environment share what they leave, and no other tool sees it
   :id: TEST_RUNNER_ENVIRONMENT_SHARED_END_TO_END
   :verifies: FEAT_TOOL_ENVIRONMENT_SHARED_BY_NAME
   :test_kind: positive
   :coverage: partial

   With Docker: a workflow whose ``make`` and ``use`` tools name the
   container ``build`` and whose ``peek`` tool names ``other``, all of the
   pinned image. ``make`` writes a file in ``/tmp``; ``use`` reads it; ``peek``
   finds none. Once the run awaits its person, no container carries its
   label.

.. test_case:: An invoked workflow's tool runs in its own environment, apart from its invoker's of the same name
   :id: TEST_RUNNER_INVOKED_TOOL_IN_ITS_OWN_ENVIRONMENT
   :verifies: FEAT_TOOL_ENVIRONMENT_SHARED_BY_NAME, FEAT_TOOL_WORKS_IN_ITS_ENVIRONMENT, CREQ_RUNNER_STEPS_IN_THEIR_RUNS_CONTAINERS
   :test_kind: positive
   :coverage: partial

   With Docker, the shape of ``EVD_INVOKED_TOOL_RAN_IN_ITS_INVOKERS_IMAGE``:
   a workflow whose tool names the container ``c`` in the pinned image
   writes a file in ``/tmp``, then a step another workflow performs whose one
   tool names ``c`` with the Python image reads that file and runs
   ``python3``. It finds no file and prints 42, and once the run completes no
   container carries its label. Against the sandbox finding containers by
   name alone it finds the file and no ``python3``.

   Catches: an invoked run's step in its invoker's container of the same
   name, its image and its leftovers (Felix-Ruh/agconflo-issues#31).

.. test_case:: One run holds a tool that cannot change a granted folder and one that can
   :id: TEST_RUNNER_VIEWS_END_TO_END
   :verifies: FEAT_TOOL_FOLDER_KEPT_READ_ONLY, FEAT_TOOL_FOLDER_COPIED
   :test_kind: positive
   :coverage: full

   With Docker: a folder granted writable, a tool ``look`` naming it
   read-only and a tool ``make`` naming nothing, in one run. ``look`` reads
   the seed file and its write is refused, "Read-only file system"; ``make``
   writes its file. A third tool, ``try``, naming a copy of it, writes a file
   and appends to the seed in its copy and reads both back. On the host
   ``made.txt`` is there, ``look.txt`` and ``try.txt`` are not, and the seed
   is unchanged. Against c026ca7 the manifest is refused; with the mount or
   the runner's views reverted, ``look.txt`` is written, and with the copy
   mounted as granted, ``try.txt`` is.

   Catches: the views read and not handed on, the folder mounted writable as
   granted, a copy that is the folder.

.. test_case:: A manifest gives each tool the views of the folders its entry names
   :id: TEST_PROJECT_READS_TOOL_FOLDERS
   :verifies: CREQ_PROJECT_READS_TOOL_FOLDERS
   :test_kind: positive
   :coverage: full

   A tool naming two folders read-only gives both; a tool written as a
   string, and one with an empty ``folders``, give none. A tool naming a
   copy of one folder and the other read-only gives both views.

   Catches: the views dropped, a tool naming none given a view.

.. test_case:: A view there is none of, or two views in one container, are refused at the tool
   :id: TEST_PROJECT_TOOL_FOLDER_FAULTS_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_FOLDER_FAULTS
   :test_kind: error_path
   :coverage: full

   The views ``read_only``, ``rw``, ``write``, ``READ-ONLY`` and the empty
   one are each refused naming the tool, the folder and the view, at the
   tool's line; ``folders`` given a number, a string, a table holding a
   number and one holding a list are refused as the wrong kind under
   ``tools.exec.folders``. Two tools of one container, one naming a view
   and one none, are refused at the second, and so are two naming different
   folders read-only, and one naming a view and no container beside a tool
   naming neither, the two then sharing ``tools``. Two tools of one container
   naming the same view are read - the control.

   Catches: a misspelt view read as none, two views in one container
   accepted.

.. test_case:: Each step's container sees the folders as its tool names them
   :id: TEST_RUNNER_STEPS_IN_THEIR_FOLDERS
   :verifies: CREQ_RUNNER_STEPS_IN_THEIR_FOLDERS
   :test_kind: positive
   :coverage: full

   With the stand-in: a tool naming a folder read-only in the container
   ``look`` and one naming nothing. The first step is asked for with that
   view and the second with none.

   Catches: the views read and not handed on.

.. test_case:: A tool naming a folder the grants do not grant refuses the run
   :id: TEST_RUNNER_REFUSES_UNGRANTED_FOLDER
   :verifies: CREQ_RUNNER_REFUSES_UNGRANTED_FOLDER, CREQ_RUNNER_REFUSES_UNGRANTED_COPY
   :test_kind: error_path
   :coverage: full

   Two tools naming folders the grants lack, one beside a folder they grant:
   the start is refused naming each tool and folder, "the tool fetch names
   the folder notes, which the grants do not grant", with no step asked
   for, no record file and no lock taken; a check reports the same two. A
   copy of the folder they grant read-only is refused with them, "the tool
   exec works on a copy of the folder project, which the grants do not make
   writable", and reported by the check too. A read-only view of a folder
   granted read-only starts, and so does a copy of one granted writable -
   the controls.

   Catches: a view of a folder nobody granted ignored, only the first such
   tool named, a copy of a read-only grant made.

.. test_case:: A folder a container's tool names read-only is read-only there and in its engine
   :id: TEST_SANDBOX_READ_ONLY_VIEW
   :verifies: CREQ_SANDBOX_FOLDER_READ_ONLY
   :test_kind: positive
   :coverage: full

   With Docker, a folder granted writable: in the container ``look``, whose
   tool names it read-only, the seed file reads and a write fails, "Read-only
   file system"; in ``make`` a write succeeds; their mounts list the folder
   read-only and writable. With a Docker engine, a container the read-only
   container's engine starts cannot write the folder either.

   Catches: the folder mounted writable as granted, the folder read-only in
   the container and writable in its engine.

.. test_case:: A folder a container's tool names a copy of is a copy of its run's own there and in its engine
   :id: TEST_SANDBOX_COPY_VIEW
   :verifies: CREQ_SANDBOX_FOLDER_COPY, CREQ_SANDBOX_COPIER_CONFINED
   :test_kind: positive
   :coverage: partial

   With Docker, a folder granted writable holding a seed file, a file in a
   subfolder, an executable, a file of mode 000 and a link; a killed run's
   copy volume of the same name holding a stale file. In the container
   ``try``, whose tool names a copy: the files read, the link is a link, the
   mode-000 file stays unreadable, the stale file is gone, and the folder's,
   the executable's and the unreadable file's owners and modes are the
   host's; the step writes a file, appends to the seed and deletes the
   subfolder's file. The next step of the run finds its changes; a step of
   another run in a container of the same name finds a fresh copy. On the
   host nothing changed. The copy is the only mount, writable; both runs'
   copies are labelled with the run, the other run's release removes its
   copy alone, and the drop removes the rest. With a Docker engine, a
   container the engine starts reads the copy and writes into it, and the
   folder stays as it was.

   Partial for the copier's confinement: what it keeps (owners, modes, an
   unreadable file) is seen; its network and root are not.

   Catches: the folder mounted as granted; one copy for every run; owners
   or modes lost; a copy left after its run; a killed run's copy reused;
   the copy in the container and the folder in its engine.

.. test_case:: A copy that cannot be made is the engine's failure, with nothing left
   :id: TEST_SANDBOX_COPY_FAILURE_REPORTED
   :verifies: CREQ_SANDBOX_COPY_FAILURE
   :test_kind: error_path
   :coverage: full

   With Docker, the pinned alpine with ``/bin/cp`` removed as the tool's
   image and a copy of a writable folder: the step is not performed and the
   engine's failure begins "the folder w could not be copied: " and names
   ``cp``; no container, network or volume labelled with the run is left,
   and the folder is unchanged.

   Catches: the step performed on an empty copy, a half-made volume left.

.. test_case:: A tool's environment the grants do not allow is refused before the run
   :id: TEST_COMMAND_ENVIRONMENT_UNGRANTED_REFUSED
   :verifies: FEAT_TOOL_ENVIRONMENT_UNGRANTED_REFUSED
   :test_kind: error_path
   :coverage: full

   With Docker: a run whose tool names an image the grants do not list exits
   4 naming the tool; one whose grants list an image present nowhere exits 4
   naming that image; one whose two tools name one container with two images
   exits 4 naming the second tool. No record file is left by any. The same
   run with the Python image listed and present completes - the control.

.. test_case:: A grants file gives the path of the trust file it names
   :id: TEST_GRANTS_TRUST_READ
   :verifies: CREQ_GRANTS_READS_TRUST
   :test_kind: positive
   :coverage: full

   A grants file in one directory naming ``certs/ca.pem`` beside it, read from
   another working directory, gives that file's path, absolute and without
   the verbatim prefix Windows puts on a resolved path; naming a link to it
   gives the file's path, not the link's. A grants file naming none gives
   none.

   Catches: the path read from the working directory; a link given as the
   path.

.. test_case:: A trust file that is missing, a directory or not text refuses the grants at its key
   :id: TEST_GRANTS_TRUST_REFUSED
   :verifies: CREQ_GRANTS_REFUSES_BAD_TRUST
   :test_kind: error_path
   :coverage: full

   ``trust`` naming a file that is not there, naming a directory, and given a
   number: each refuses the grants at the ``trust`` key, the first two naming
   the path as written.

   Catches: a missing file read as no trust; a directory accepted.

.. test_case:: A step trusts the granted authorities, mounted read-only
   :id: TEST_SANDBOX_TRUST_GIVEN
   :verifies: CREQ_SANDBOX_TRUSTS_GRANTED
   :test_kind: positive
   :coverage: full

   Under grants naming a trust file, a step printing ``$SSL_CERT_FILE`` and
   the file it names prints a path outside ``/work`` and the granted content
   exactly, in the shared container and in a container of another name, and
   a step appending to that file fails and leaves the host's file unchanged.
   Each container's mounts are the granted folder and that file, the file's
   not writable. Under grants naming none, ``SSL_CERT_FILE`` is unset and the
   mounts are the granted folder alone.

   Catches: the file mounted writable; the variable without the mount, or the
   mount in one container only; trust given where none was granted.

.. test_case:: A grants file gives the Docker engine it grants, and none otherwise
   :id: TEST_GRANTS_DOCKER_READ
   :verifies: CREQ_GRANTS_READS_DOCKER
   :test_kind: positive
   :coverage: full

   A ``docker`` table naming a pinned image, ``sysbox-runc`` and two images to
   load gives all three, the images in order and not privileged; one written
   inline with ``privileged = true`` and nothing to load gives that and no
   runtime; a grants file without the table gives no engine.

   Catches: an engine read where none is granted; the images dropped.

.. test_case:: A Docker engine granted in a way it cannot be made is refused at its key
   :id: TEST_GRANTS_DOCKER_REFUSED
   :verifies: CREQ_GRANTS_REFUSES_BAD_DOCKER
   :test_kind: error_path
   :coverage: full

   Refused, each where the fault is: a table without ``image``; ``image =
   "docker:dind"``, at that line; neither a runtime nor privileged, and
   ``privileged = false`` alone, each at the table's name; the runtimes ``""``,
   ``-v``, ``sysbox runc`` and ``a,b``, at that line; an image id among the
   images to load, at that line and naming it; a tagged image to load; and a
   key the table does not hold, ``network``, named as ``docker.network``.

   Catches: an unconfined engine accepted; a tagged image accepted; an image
   id loaded under no name.

.. test_case:: A step starts containers through its engine, which see what it sees and no more
   :id: TEST_SANDBOX_ENGINE_RUNS_CONTAINERS
   :verifies: CREQ_SANDBOX_ENGINE_BESIDE, CREQ_SANDBOX_ENGINE_LOADED
   :test_kind: positive
   :coverage: full

   With Docker and the engine image the tests pin, under ``sysbox-runc``
   where the engine has it and privileged elsewhere: a step in the engine's
   image, granted one folder writable and one read-only, prints a
   ``DOCKER_HOST`` naming its container's engine, and a container it starts
   with ``--pull never`` from the loaded test image reads a granted file and
   a file the step wrote in ``/tmp`` and writes a file the host then holds.
   Writing into the read-only folder fails with "Read-only file system" and
   leaves nothing on the host. A privileged container mounting ``/`` finds
   the granted file there and not a file of the scratch directory outside the
   grants. The engine and the container are each on one network, the run's,
   and it is internal.

   Catches: the engine on the bridge; a read-only folder writable through
   it; the container's ``/tmp`` not the engine's; an image loaded without its
   name.

.. test_case:: Engines are named apart from every container
   :id: TEST_SANDBOX_ENGINES_NAMED_APART
   :verifies: CREQ_SANDBOX_ENGINE_BESIDE
   :test_kind: positive
   :coverage: partial

   With Docker: steps in the containers ``build``, ``build-engine`` and
   ``engine`` each reach an engine of their own and find no mark the others
   left in ``/tmp``, and six containers carry the run's label.

   Catches: an engine named as another container is, and refused for its
   name (found in review: ``build``'s engine took ``build-engine``'s name).

.. test_case:: Where the network is granted and asked for the container reaches it and its engine does not
   :id: TEST_SANDBOX_ENGINE_OFF_THE_BRIDGE
   :verifies: CREQ_SANDBOX_ENGINE_BESIDE
   :test_kind: positive
   :coverage: partial

   With Docker: under grants of the network and an engine, a step whose tool
   asks for the network has ``docker version`` answer through the engine, its
   container on the bridge and the run's network, and the engine on the
   run's network alone. A container of the same run asking for none is on
   its engine's network alone.

   Catches: the engine on the bridge; a granted network lost to the engine's;
   a container asking for none joined to the bridge.

.. test_case:: An engine is removed with its network and volume, and a killed run's before the first
   :id: TEST_SANDBOX_ENGINE_REMOVED
   :verifies: CREQ_SANDBOX_ENGINE_REMOVED
   :test_kind: positive
   :coverage: full

   With Docker: a network, a volume and a stopped container of the engine
   image labelled with the run's record file, as a killed run would leave
   them, and a network labelled with another run's, exist before the first
   step. After it, the run's only network and volume are its engine's, beside
   two containers of the engine image, each with its ``/var/lib/docker``
   volume, and the killed run's container's is gone; once the sandbox is
   dropped no container, network or volume carries the label, the two
   containers' volumes are gone, and the other run's network is still there.

   Catches: a network or volume left; a killed run's left; another run's
   removed; the volume the engine image declares left behind each engine,
   killed or not (Felix-Ruh/agconflo-issues#34).

.. test_case:: An engine that cannot be made, does not start or cannot be loaded is the engine's failure
   :id: TEST_SANDBOX_ENGINE_FAILURE_REPORTED
   :verifies: CREQ_SANDBOX_ENGINE_FAILURE
   :test_kind: error_path
   :coverage: full

   With Docker, three engines that cannot serve a step: one of an image
   holding no ``dockerd``, one of the engine image under the plain runtime
   ``runc``, whose daemon stops for want of privileges, and one asked to load
   an image that is nowhere. Each step comes to the engine's failure, saying
   ``dockerd``, "stopped before it answered", and "could not be loaded"
   naming the image; after each, nothing carries the run's label.

   Catches: a step performed without its engine; a wait without end; a
   failure without the engine's words; what was made left behind.

.. test_case:: A container gets no engine where the grants give none
   :id: TEST_SANDBOX_NO_ENGINE_UNGRANTED
   :verifies: CREQ_SANDBOX_ENGINE_BESIDE
   :test_kind: positive
   :coverage: partial

   With Docker: under grants without a ``docker`` table, a step finds
   ``DOCKER_HOST`` unset, one container carries the run's label, and no
   network or volume does.

   Catches: an engine made where none was granted.

.. test_case:: A container that asks for no engine gets none where the grants give one
   :id: TEST_SANDBOX_NO_ENGINE_UNASKED
   :test_kind: positive
   :coverage: partial
   :verifies: CREQ_SANDBOX_ENGINE_BESIDE

   With Docker, under grants giving an engine: a container not asking finds
   ``DOCKER_HOST`` unset and a ``/tmp`` it can write, one container carries the
   run's label, and no network or volume does. One of the same run that asks
   is given its own.

   Catches: an engine started for every container.

.. test_case:: A Docker engine's missing runtime and absent images are reported without making anything
   :id: TEST_SANDBOX_DOCKER_READY
   :verifies: CREQ_SANDBOX_DOCKER_READY
   :test_kind: error_path
   :coverage: full

   With Docker: an engine under ``no-such-runtime`` loading the test image
   and an image present nowhere is reported for the runtime and that image,
   in that order; one under ``runc`` loading both pinned images, and a
   privileged one, report nothing. Against an engine that cannot be reached,
   one fault is reported, the engine's, though the runtime named is missing
   too.

   Catches: a missing runtime found at the first step; only the first absent
   image reported; an unreachable engine reported as lacking a runtime.

.. test_case:: A grants file gives the proxy and the hosts it names
   :id: TEST_GRANTS_REACH_READ
   :verifies: CREQ_GRANTS_READS_REACH
   :test_kind: positive
   :coverage: full

   Beside a granted network, an http proxy and two hosts, one IPv4 and one
   IPv6, are given as written, in order; an https proxy alone gives no
   hosts; a network alone gives neither.

   Catches: an address kept as text; the hosts' order lost.

.. test_case:: A proxy or a host that cannot be used refuses the grants at its key
   :id: TEST_GRANTS_REACH_REFUSED
   :verifies: CREQ_GRANTS_REFUSES_BAD_REACH
   :test_kind: error_path
   :coverage: full

   Refused at its line: a proxy without ``network`` and with it false, and
   hosts without it; the proxies ``172.30.47.2:3128``, ``http://``,
   ``socks5://p:1``, one holding a space and two joined by a comma; the
   host names empty, ``-x``, ``.x``, ``a b``, ``a=b`` and ``a:b``; the
   addresses ``github.com``, ``300.1.1.1`` and empty.

   Catches: a proxy accepted without the network; a name holding what the
   engine's argument splits on.

.. test_case:: A step gets the granted proxy and hosts, its engine reached directly
   :id: TEST_SANDBOX_REACH_GIVEN
   :verifies: CREQ_SANDBOX_STEPS_REACH_AS_GRANTED
   :test_kind: positive
   :coverage: full

   With Docker: under grants of the network, a proxy at a documentation
   address and two hosts, a step finds the proxy in all four variables, the
   loopback in both ``NO_PROXY`` variables and the two host entries; with an
   engine as well, ``NO_PROXY`` names the engine too and ``docker version``
   answers through it. Under grants of the network alone, no variable is
   set.

   Catches: one spelling set; the engine left to the proxy; reach given
   where none was named.

.. test_case:: A classic image store is told from the containerd one
   :id: TEST_SANDBOX_CLASSIC_STORE_TOLD
   :verifies: CREQ_SANDBOX_DOCKER_READY
   :test_kind: error_path
   :coverage: partial

   The driver status ``docker info`` gave for each store in
   ``EVD_CLASSIC_STORE_SAVES_ANOTHER_DIGEST``: the containerd store's is
   found to keep digests, the classic store's and an empty one not.

   Catches: a classic image store accepted.

.. test_case:: A saved archive is copied whole but for its index, every manifest named
   :id: TEST_SANDBOX_NAMED_ANNOTATES_ONLY_THE_INDEX
   :verifies: CREQ_SANDBOX_ENGINE_LOADED
   :test_kind: property
   :coverage: full

   For archives of any number of entries of any content before and after an
   ``index.json`` of two manifests, the archive copied holds every other
   entry unchanged and in order, each header's checksum right, and both
   manifests annotated with the reference, an annotation already there and
   the digests kept.

   Catches: the archive changed beyond its index; a manifest left unnamed;
   a size or checksum left stale.

.. test_case:: A saved archive without an index, cut short or with no image index is refused
   :id: TEST_SANDBOX_NAMED_REFUSES_BROKEN_ARCHIVES
   :verifies: CREQ_SANDBOX_ENGINE_FAILURE
   :test_kind: error_path
   :coverage: partial

   An archive without ``index.json``, one cut inside an entry, one cut
   inside a header and one whose index is a JSON list are each refused saying
   which; the same entries whole are copied.

   Catches: a broken archive passed on as loaded.

.. test_case:: A run whose Docker engine cannot be made is refused, and a check reports it
   :id: TEST_RUNNER_DOCKER_NOT_READY_REFUSED
   :verifies: CREQ_RUNNER_REFUSES_UNREADY_DOCKER, CREQ_RUNNER_CHECKS_DOCKER
   :test_kind: error_path
   :coverage: full

   Against the stand-in for the sandbox, finding the engine's runtime
   missing: a start is refused for that fault alone and leaves no record
   file, having asked after the image and then the engine; a check hands
   back that fault. Under grants without the engine the same stand-in is
   never asked about one and the run starts; with the engine found makeable,
   it starts too.

   Catches: a run started whose engine cannot be made; a check that passes
   for it; an engine asked about where none is granted.

.. test_case:: A grants file gives each secret it names with its file's path
   :id: TEST_GRANTS_SECRETS_READ
   :verifies: CREQ_GRANTS_READS_SECRETS
   :test_kind: positive
   :coverage: full

   A grants file naming two secrets in a folder beside it gives both, in
   order, each with its file's resolved path, and gives one by its name and
   none by another; naming a link gives the file's path, not the link's. A
   grants file naming none gives none.

   Catches: the path read from the working directory; a link given as the
   path; a secret lost or found by the wrong name.

.. test_case:: A secret that is missing, a folder or wrongly named refuses the grants at it
   :id: TEST_GRANTS_SECRET_REFUSED
   :verifies: CREQ_GRANTS_REFUSES_BAD_SECRET
   :test_kind: error_path
   :coverage: partial

   A secret granted a missing file or a folder is refused at its path,
   naming the secret and the path; one named ``a/b``, ``..`` or nothing is
   refused at its name; one given a number is refused as the wrong kind; and
   the message names the secret and its path.

   Catches: a name climbing out of ``/run/secrets``; a missing file or a
   folder accepted and failing only as the container is made. Not covered: a
   file the caller cannot read, which a test run as root could open.

.. test_case:: A manifest gives each tool its secrets, sorted and each once, and whether it asks for the network
   :id: TEST_PROJECT_READS_TOOL_SECRETS_AND_NETWORK
   :verifies: CREQ_PROJECT_READS_TOOL_SECRETS_AND_NETWORK
   :test_kind: positive
   :coverage: full

   A tool naming ``search``, ``github`` and ``github`` again and asking for
   the network gives ``github`` and ``search`` and the network; a tool table
   naming neither and a tool written as a string give none and no network.

   Catches: the secrets compared as written; a tool asking for nothing
   given the network.

.. test_case:: A tool's asking for a Docker engine is read, and no where it says nothing
   :id: TEST_PROJECT_READS_TOOL_ENGINE
   :test_kind: positive
   :coverage: full
   :verifies: CREQ_PROJECT_READS_TOOL_ENGINE

   Of three tools, one says ``docker = true``, one says nothing in its table
   and one is a string: the first asks, the others do not. A text in place of
   the boolean is refused, naming the key.

   Catches: a tool that never named the key given an engine.

.. test_case:: Tools of one container asking for other secrets or network refuse the manifest at the second
   :id: TEST_PROJECT_TOOL_SECRETS_AND_NETWORK_DIFFERING_REFUSED
   :verifies: CREQ_PROJECT_REFUSES_CONTAINER_DISAGREEING
   :test_kind: error_path
   :coverage: full

   In one named container, a tool naming a secret beside one naming none,
   two naming different secrets, and one asking for the network beside one
   asking not are each refused at the second, naming the first and what
   differs; a tool asking for the network in the shared container is refused
   at the first tool written as a string. Secrets written as a string or a
   list of numbers, and the network as a string, are refused as the wrong
   kind; the message names both tools and the container; two tools asking
   alike are read.

   Catches: a tool never naming the key mounted with it; a tool asking for
   no network given it; the shared container forgotten.

.. test_case:: Two tools of one container of which one asks for a Docker engine are refused
   :id: TEST_PROJECT_TOOL_ENGINE_DIFFERING_REFUSED
   :test_kind: error_path
   :coverage: full
   :verifies: CREQ_PROJECT_REFUSES_ENGINE_DIFFERING

   The second tool of the container ``gate`` says nothing of the engine the
   first asks for: the manifest is refused at it, naming both, the container
   and the engine as what they differ in. Both asking is read.

   Catches: the container made as the tool whose step comes first says.

.. test_case:: A tool naming a secret the grants do not give refuses the run, and a check reports it
   :id: TEST_RUNNER_REFUSES_UNGRANTED_SECRET
   :verifies: CREQ_RUNNER_REFUSES_UNGRANTED_SECRET
   :test_kind: error_path
   :coverage: full

   Grants giving ``github``, and a tool naming ``search`` and ``github``: a
   start is refused for ``search`` alone, naming the tool and the secret, runs
   no step and leaves no record file; a check reports the same fault. The
   tool naming ``github`` alone starts.

   Catches: a run started that would fail where the key is needed; a check
   that passes for it.

.. test_case:: A model offered a tool of a container holding a secret refuses the run, an invoked workflow's too
   :id: TEST_RUNNER_REFUSES_CALLED_SECRET
   :verifies: CREQ_RUNNER_REFUSES_CALLED_SECRET
   :test_kind: error_path
   :coverage: full

   An instance offering its model a read tool and a run tool of the
   container holding ``github`` is refused for both, naming the instance,
   each tool and the container, runs no step and leaves no record file. A
   call to a tool of another container is reported by no check. In a
   workflow the run invokes, the same call is reported within that
   workflow's manifest.

   Catches: a model handed the key through a tool beside the one using it;
   an invoked workflow's calls left unchecked.

.. test_case:: A tool's step is handed the secrets its tool names and whether it asks for the network
   :id: TEST_RUNNER_HANDS_THE_TOOL_ITS_REACH
   :verifies: CREQ_RUNNER_HANDS_THE_TOOL_ITS_REACH
   :test_kind: positive
   :coverage: full

   Against the stand-in for the sandbox: a read tool naming nothing is
   handed no secret and no network, and a run tool naming ``github`` and
   asking for the network is handed both.

   Catches: the tool's entry read and never handed on.

.. test_case:: A tool's step is handed whether its tool asks for a Docker engine
   :id: TEST_RUNNER_HANDS_THE_ENGINE_ASKED
   :test_kind: positive
   :coverage: full
   :verifies: CREQ_RUNNER_HANDS_THE_ENGINE_ASKED

   Against the stand-in for the sandbox: a read tool naming nothing is handed
   no asking for an engine, and a run tool saying ``docker = true`` is.

   Catches: the tool's entry read and never handed on.

.. test_case:: A secret is mounted read-only in the container naming it and in no other
   :id: TEST_SANDBOX_SECRET_MOUNTED_WHERE_NAMED
   :verifies: CREQ_SANDBOX_MOUNTS_NAMED_SECRETS
   :test_kind: error_path
   :coverage: full

   With Docker, a dummy key of mode 600 granted as ``github``: the container
   naming it reads it at ``/run/secrets/github`` and cannot write it; another
   container of the run, the shared one, and the container of the same name
   in another run have none there. ``docker inspect`` of the first names the
   path and holds no byte of the key. A secret the grants do not give is the
   engine's failure, naming it.

   Catches: the key in a container whose tools do not name it; the key in
   another run; the key written; its value in how the container was made.

.. test_case:: A container gets the network only where it asks and the grants grant it
   :id: TEST_SANDBOX_NETWORK_WHERE_ASKED
   :verifies: CREQ_SANDBOX_NETWORK_WHERE_ASKED
   :test_kind: error_path
   :coverage: partial

   With Docker, under grants of the network: a container asking lists an
   interface beside ``lo``, and one of the same run asking for none lists
   ``lo`` alone. Under grants of none, a container asking lists ``lo`` alone.
   ``TEST_SANDBOX_ENGINE_OFF_THE_BRIDGE`` covers a container with an engine.

   Catches: the grants' network in every container; a container asking
   given the network the grants do not grant.

.. test_case:: A grants file gives each setting it names with its text as written
   :id: TEST_GRANTS_SETTINGS_READ
   :verifies: CREQ_GRANTS_READS_SETTINGS
   :test_kind: positive
   :coverage: full

   A grants file naming three settings gives them in order: one a
   multi-line literal holding quotes, a backslash and ``$1``, byte for byte;
   one ``docs``; one the empty text. One is found by its name and none by
   another. A grants file naming none gives none.

   Catches: a text trimmed or unescaped; a setting lost or found by the
   wrong name; the empty text taken for no setting.

.. test_case:: A setting named as no variable of its own refuses the grants at it
   :id: TEST_GRANTS_SETTING_REFUSED
   :verifies: CREQ_GRANTS_REFUSES_BAD_SETTING
   :test_kind: error_path
   :coverage: full

   Settings named ``Graph``, ``graph-files``, ``1st``, nothing and
   ``_graph`` are refused at their name as no such name; ``http_proxy`` and
   ``no_proxy`` as variables the sandbox sets; one given a number as the
   wrong kind; the message of each kind of name names the setting.

   Catches: a setting overriding the proxy; a name no command reads as a
   variable.

.. test_case:: A manifest gives each tool its settings, sorted and each once, and the one it is offered with
   :id: TEST_PROJECT_READS_TOOL_SETTINGS_AND_WHEN
   :verifies: CREQ_PROJECT_READS_TOOL_SETTINGS
   :test_kind: positive
   :coverage: full

   A run tool naming ``graph_files``, ``graph`` and ``graph`` again, and
   ``when = "graph"``, gives ``graph`` and ``graph_files`` and ``graph``; a
   read tool naming one setting gives it and no ``when``; a tool written as
   its action alone gives neither. ``settings`` written as one string and
   ``when`` as a list are refused as the wrong kind, at their keys.

   Catches: a setting or ``when`` lost; the names kept twice or out of
   order.

.. test_case:: A step's command reads the settings it is given, and another step of its container none
   :id: TEST_SANDBOX_SETTINGS_HANDED_WHERE_NAMED
   :verifies: CREQ_SANDBOX_HANDS_NAMED_SETTINGS
   :test_kind: error_path
   :coverage: full

   With Docker: a step given ``graph``, a command over two lines holding
   both quotes, and ``t`` and ``c``, prints ``t`` and ``c`` as given and
   runs ``sh -c "$graph" graph "$1"`` with an argument holding quotes and
   ``$e`` kept as data. A later step of the same container, given none,
   finds none of the three set.

   Catches: a setting left in the container; a setting overwritten by the
   step's wrapper; a text or an argument read as other shell.

.. test_case:: A tool's step is handed the settings its tool names and no other
   :id: TEST_RUNNER_HANDS_THE_TOOL_ITS_SETTINGS
   :verifies: CREQ_RUNNER_HANDS_THE_TOOL_ITS_SETTINGS
   :test_kind: positive
   :coverage: full

   Against the stand-in for the sandbox, under grants giving ``graph`` and
   ``other``: the read step, naming none, is handed none; the run step,
   naming ``graph``, is handed ``graph`` with its text and not ``other``.

   Catches: every setting handed to every tool; a named setting dropped.

.. test_case:: A setting a tool names that the grants do not give refuses the run, and a check reports it
   :id: TEST_RUNNER_REFUSES_SETTING_NOT_GIVEN
   :verifies: CREQ_RUNNER_REFUSES_SETTING_NOT_GIVEN
   :test_kind: error_path
   :coverage: full

   Under grants giving ``graph`` alone: a read tool naming ``graph`` and
   ``graph_files``, and a run tool naming ``impact`` under ``settings`` and
   ``when``, refuse a start for ``graph_files`` and for ``impact`` once,
   naming the tool, before a record file is made; a check reports both.

   Catches: a misspelt setting run as an empty one; a setting named twice
   reported twice.

.. test_case:: An instance performed by a tool offered only where set refuses the run, its setting set or not
   :id: TEST_RUNNER_REFUSES_WHEN_PERFORMED
   :verifies: CREQ_RUNNER_REFUSES_WHEN_PERFORMED
   :test_kind: error_path
   :coverage: full

   The chain's ``executed`` instance is of a run tool naming ``when =
   "graph"``; under grants setting ``graph``, a start is refused naming the
   instance, the tool and the setting, and a check reports it.

   Catches: an instance a run without the setting could not perform let
   through because the run checked had it.

.. test_case:: A model is offered a tool only where the grants give its setting a text
   :id: TEST_RUNNER_OFFERS_A_TOOL_ONLY_WHERE_SET
   :verifies: CREQ_RUNNER_DROPS_UNPROVIDED_CALLS
   :test_kind: error_path
   :coverage: partial

   A step calling ``fetch`` and ``exec``, ``exec`` naming ``when = "graph"``:
   with ``graph`` set, the stub model is sent both as tools; with ``graph``
   given ``""``, ``fetch`` alone.

   Catches: a tool offered on a project that cannot serve it; the empty
   text taken for a set one.

.. test_case:: A call to a tool whose setting has no text is dropped in an invoked workflow too
   :id: TEST_RUNNER_DROPS_UNPROVIDED_CALLS_IN_INVOKED_WORKFLOWS
   :verifies: CREQ_RUNNER_DROPS_UNPROVIDED_CALLS
   :test_kind: error_path
   :coverage: partial

   A workflow invoking a stage whose step calls ``fetch`` and ``exec``,
   ``exec`` naming ``when = "graph"``: the stage's step keeps both calls
   where ``graph`` is set, keeps ``fetch`` alone where it is ``""``, and
   ``fetch`` alone where no grants were read. Not covered: the drop on
   resuming and answering, which read the projects the same way.

   Catches: the drop made in the run's own workflow alone.

.. test_case:: A grants file gives the folder for an engine's data, or is refused where it is not there
   :id: TEST_GRANTS_DOCKER_STORAGE_READ_OR_REFUSED
   :test_kind: positive
   :coverage: full
   :verifies: CREQ_GRANTS_READS_ENGINE_STORAGE, CREQ_GRANTS_REFUSES_BAD_ENGINE_STORAGE

   ``storage`` named relative to the grants file and by its whole path gives the same
   folder; one that is not there and one that is a file are each refused at their line and
   column, naming the path and what is wrong. ``TEST_GRANTS_DOCKER_READ`` has engines
   without it, which give none.

   Catches: the path read from the working directory; a folder that is not there made or
   taken.

.. test_case:: An engine's data is in a folder of its own while it is there, and gone with it
   :id: TEST_SANDBOX_ENGINE_STORAGE
   :test_kind: positive
   :coverage: full
   :verifies: CREQ_SANDBOX_ENGINE_STORAGE

   With Docker: the folder the grants name holds what a killed engine of the run left, and
   a folder of another run. Once a step has run a container in its engine, the first is
   gone, the other there, and the engine's own bound at its ``/var/lib/docker``; a second
   container's engine has one beside it and holds its image. Once the sandbox is dropped
   only the other run's is left.

   Catches: the data in the image's volume all the same; one folder for two engines; what
   an engine or a killed one leaves; another run's folder removed.

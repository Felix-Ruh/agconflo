=======================================
Components of a tool in its environment
=======================================

The requirements ``ARCH_TOOL_ENVIRONMENT`` allocates to the four components it
uses, each defined where its first feature put it: the project reader and the
runner in ``components/runner``, the grants reader and the sandbox in
``components/tools``. Each title is the grammatical subject of the requirements
allocated to it, and the gate in ``scripts/gates`` refuses a component
requirement whose subject is anything else.

Two requirements of ``components/tools`` are revised in the same change, each
by its record in ``decisions/changes``: ``CREQ_SANDBOX_STEP_USER`` and
``CREQ_RUNNER_REFUSES_UNGRANTED``.

The three after them are ``ARCH_TOOL_TRUST``'s, allocated to the grants reader
and the sandbox, the nine after them ``ARCH_TOOL_CONTAINERS``', allocated to
the grants reader, the sandbox and the runner, and the last three
``ARCH_TOOL_REACH``'s. Those of a folder seen otherwise than granted are
``ARCH_TOOL_FOLDERS``', and those of a copy ``ARCH_TOOL_FOLDER_COPIES``',
each beside the requirement of its component that it narrows. Those at the
end are ``ARCH_TOOL_SECRETS``' and ``ARCH_TOOL_NETWORK_ASKED``'.

.. comp_req:: A manifest gives each tool the image and the container its entry names
   :id: CREQ_PROJECT_READS_TOOL_ENVIRONMENT
   :derived_from: FEAT_TOOL_WORKS_IN_ITS_ENVIRONMENT, FEAT_TOOL_ENVIRONMENT_SHARED_BY_NAME
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: event
   :statement: When a manifest is read, Project reader shall give for each tool the image its entry names or none and the container its entry names or the one named tools.

   ``DEC_TOOL_NAMES_ITS_ENVIRONMENT``: a tool's entry is its action, as
   before, or a table of ``action``, ``image`` and ``container``, the last two
   optional. A tool naming no container shares the one named ``tools`` with
   every other that names none, so a manifest of the first slice of tools
   means what it meant.

   Failure modes:

   - **An entry written as a string refused**, and every manifest written
     before this feature with it.
   - **A tool naming no container given one of its own**, and two tools that
     named nothing no longer sharing what they did.

.. comp_req:: A tool's environment named wrongly is refused at that tool
   :id: CREQ_PROJECT_REFUSES_ENVIRONMENT_FAULTS
   :derived_from: FEAT_TOOL_ENVIRONMENT_UNGRANTED_REFUSED
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: unwanted
   :statement: If a manifest gives a tool an image not named by digest or image id or a malformed container name or gives two tools one container but different images, then Project reader shall refuse the manifest at that tool.

   An image by tag could name another image by the next run
   (``DEC_IMAGE_BY_DIGEST_NEVER_PULLED``), and a container has one image
   (``DEC_ONE_CONTAINER_PER_NAME``). A container name is well formed when it
   is lower-case letters, digits, ``_``, ``.`` and ``-``, beginning with a
   letter or a digit. Two tools' images are compared as written: one naming
   the grants' image by its digest and one naming none are different, since
   the project reader does not read the grants.

   Failure modes:

   - **A tagged image accepted here** and refused only when the grants are
     read, or never.
   - **A container name the engine refuses** passed on, and failing as the
     engine's failure at the first step.
   - **Two images in one container accepted**, and the second tool run in
     the first one's image.

.. comp_req:: A manifest gives each tool the views of the granted folders its entry names
   :id: CREQ_PROJECT_READS_TOOL_FOLDERS
   :derived_from: FEAT_TOOL_FOLDER_KEPT_READ_ONLY
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: event
   :statement: When a manifest is read, Project reader shall give for each tool every folder its entry names with the view it names, and none where it names none.

   ``DEC_TOOL_NAMES_ITS_FOLDERS``: ``folders`` beside ``action``, ``image``
   and ``container``, a table of a folder's name to ``"read-only"``. Whether
   the grants grant the folder is not the project reader's to know.

   Failure modes:

   - **The views dropped**, and a tool meant to read writing what it was
     granted.
   - **A tool naming none given a view**, and a manifest written before
     this feature meaning something else.

.. comp_req:: A view there is none of, or two views in one container, are refused at that tool
   :id: CREQ_PROJECT_REFUSES_FOLDER_FAULTS
   :derived_from: FEAT_TOOL_ENVIRONMENT_UNGRANTED_REFUSED
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: unwanted
   :statement: If a manifest gives a tool's folder a view there is none of or gives two tools one container but different views of the granted folders, then Project reader shall refuse the manifest at that tool.

   ``DEC_TOOL_NAMES_ITS_FOLDERS``: a container is made seeing the folders one
   way, as it has one image, and a tool naming no container shares the one
   named ``tools`` with every other naming none. A view is compared exactly
   as written: ``"read_only"`` is no view.

   Failure modes:

   - **A misspelt view read as none**, and the tool given the grant's write.
   - **Two views in one container accepted**, and the second tool run
     seeing the folders as the first one's container does.

.. comp_req:: A grants file gives the images it allows beside its image
   :id: CREQ_GRANTS_READS_IMAGES
   :derived_from: FEAT_TOOL_ENVIRONMENT_UNGRANTED_REFUSED
   :allocated_to: COMP_GRANTS_READER
   :ears_pattern: event
   :statement: When a grants file is read, Grants reader shall give the images it names beside its image, none unless it names some.

   ``DEC_GRANTS_LIST_IMAGES``: ``images``, a list, beside ``image``, which
   stays the image of every tool naming none.

   Failure modes:

   - **The grants' image left out of what a tool may name**, refusing a tool
     that names it by its digest.

.. comp_req:: An image the grants allow by tag is refused
   :id: CREQ_GRANTS_REFUSES_TAGGED_IMAGES
   :derived_from: FEAT_TOOL_ENVIRONMENT_UNGRANTED_REFUSED
   :allocated_to: COMP_GRANTS_READER
   :ears_pattern: unwanted
   :statement: If a grants file names one of its images by anything but a digest or an image id, then Grants reader shall refuse it at that image.

   What ``CREQ_GRANTS_REFUSES_TAGGED_IMAGE`` holds of the image, for each of
   the others (``DEC_IMAGE_BY_DIGEST_NEVER_PULLED``).

   Failure modes:

   - **Only the first of the images checked.**

.. comp_req:: A grants file gives the size of /tmp
   :id: CREQ_GRANTS_READS_TMP_LIMIT
   :derived_from: FEAT_TOOL_KEPT_TO_ITS_GRANT
   :allocated_to: COMP_GRANTS_READER
   :ears_pattern: event
   :statement: When a grants file is read, Grants reader shall give the size its limits name for /tmp or 268435456 bytes when they name none.

   ``DEC_TMP_LIMITED_BY_GRANTS``: ``tmp`` under ``limits``, beside ``seconds``
   and ``output``, a whole number of bytes from 1. The parent keeps a tool from
   changing anything outside its grant, and ``/tmp`` is held in the machine's
   memory: filled without end, it takes that memory from everything else the
   machine runs.

   Failure modes:

   - **An absent size read as none**, and ``/tmp`` left without a limit.

.. comp_req:: A step is performed in the one container of its name and run, made from its image
   :id: CREQ_SANDBOX_CONTAINER_PER_NAME
   :derived_from: FEAT_TOOL_WORKS_IN_ITS_ENVIRONMENT, FEAT_TOOL_ENVIRONMENT_SHARED_BY_NAME
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When a step is asked for in a container name and image for a run, Sandbox shall perform it in the one container of that name it has made for that run, making it from that image at the first such step.

   ``DEC_ONE_CONTAINER_PER_NAME``, ``DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN``:
   every container is locked down as ``CREQ_SANDBOX_LOCKED_DOWN`` says,
   labelled with the record file of the run the sandbox was made for and with
   its name, and named ``agconflo-``, eight hexadecimal digits of a hash of
   the path of its own run's record file, ``-`` and its name. Everything
   carrying the label is removed before the first is made, as
   ``CREQ_SANDBOX_REMOVES_LEFTOVERS`` says, and every container made is
   removed at the end, as ``CREQ_SANDBOX_REMOVED_AT_THE_END`` says of one.
   Changed by ``DEC_CHANGE_SANDBOX_CONTAINER_PER_NAME``.

   Failure modes:

   - **Every step in one container** whatever its name: a build's leftovers
     seen by every tool.
   - **A container made at every step**, and nothing shared at all.
   - **A killed run's container of the same name left**, and the new one
     refused for its name (``EVD_CONTAINER_NAME_IN_USE``).
   - **A container of the name made for another run used**, and a step run
     in the image and among the leftovers of a workflow that is not its own
     (``EVD_INVOKED_TOOL_RAN_IN_ITS_INVOKERS_IMAGE``).

.. comp_req:: A run's containers are removed when it is released, and no other run's
   :id: CREQ_SANDBOX_RELEASES_A_RUN
   :derived_from: FEAT_TOOL_ENVIRONMENT_SHARED_BY_NAME
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When a run is released, Sandbox shall remove every container, Docker engine, network and volume it made for that run and keep those it made for any other.

   ``DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN``: the runner releases an
   invoked run when it returns, so what its tools left is kept from every
   later step, and a run invoked many times in one call does not keep a
   container for each time. What the sandbox could not remove is left for the
   next call of the run, which removes it first
   (``CREQ_SANDBOX_REMOVES_LEFTOVERS``).

   Failure modes:

   - **The invoking run's container removed** mid-run, and its next step
     made a new one without what the last left.
   - **An engine, network or volume of the released run left**, the machine
     filling with them as a loop invokes a workflow again and again.

.. comp_req:: A folder a step's tool names read-only is mounted read-only
   :id: CREQ_SANDBOX_FOLDER_READ_ONLY
   :derived_from: FEAT_TOOL_FOLDER_KEPT_READ_ONLY
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When a container is made for a step whose tool names a granted folder read-only, Sandbox shall mount that folder read-only in it and in its Docker engine.

   ``DEC_TOOL_NAMES_ITS_FOLDERS``: at ``/work`` under the folder's name, as
   every granted folder is; the grants' other folders as they grant them.

   Failure modes:

   - **The folder mounted writable as granted**, and the step changing it.
   - **The folder read-only in the container and writable in its engine**,
     and a container the step starts changing it.

.. comp_req:: A folder a step's tool names a copy of is mounted as a copy of its run's own
   :id: CREQ_SANDBOX_FOLDER_COPY
   :derived_from: FEAT_TOOL_FOLDER_COPIED
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When a container is made for a step whose tool names a copy of a granted folder, Sandbox shall mount in it and in its Docker engine, where the folder would be, a copy of the folder made for that run alone and removed with it.

   ``DEC_COPY_IN_A_VOLUME``. The copy is the folder as it is when the
   container is made, its files' contents, owners, modes and links kept. The
   run's next steps in that container find what the last left in the copy;
   a step of another run, the same tool included, finds a copy of its own.

   Failure modes:

   - **The folder mounted as granted**, and an experiment's probe files in
     the change under review.
   - **One copy for every run of the call**, and two invoked checks seeing
     each other's probes.
   - **The copy losing owners or modes**, and the step unable to add a file
     at its root or reading a file its owner cannot.
   - **The copy left behind**, the daemon's disk filling with one per run.
   - **The copy in the container and the folder in its engine**, and a
     container the step starts changing the folder.

.. comp_req:: A copy that cannot be made is the engine's failure with nothing of it left
   :id: CREQ_SANDBOX_COPY_FAILURE
   :derived_from: FEAT_TOOL_FOLDER_COPIED
   :allocated_to: COMP_SANDBOX
   :ears_pattern: unwanted
   :statement: If a copy of a granted folder cannot be made, then Sandbox shall give the engine's failure naming the folder and what the copier said, and leave nothing of the copy.

   ``DEC_COPY_IN_A_VOLUME``. An image without ``cp`` is the plainest way it
   happens.

   Failure modes:

   - **The step performed on an empty copy**, and the model told the project
     holds nothing.
   - **The failure given as the step's output**, and the model answered with
     a failure that is not its command's.
   - **A half-made volume left**, and the next call finding a copy that is
     not one.

.. comp_req:: A copier is given no more than a copy needs
   :id: CREQ_SANDBOX_COPIER_CONFINED
   :derived_from: FEAT_TOOL_FOLDER_COPIED
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When a copy of a granted folder is made, Sandbox shall make it in a container removed as it ends, with no network, a read-only root, the folder bound read-only and no capability a copy keeping owners and modes does not need.

   ``DEC_COPY_IN_A_VOLUME``: a container of the tool's image, as root with
   ``CHOWN``, ``DAC_OVERRIDE`` and ``FOWNER``, running ``cp`` and nothing the
   step names. The step's own
   container is made as every container is (``CREQ_SANDBOX_LOCKED_DOWN``).

   Failure modes:

   - **The copier given the step's container's lockdown**, and files its
     owner cannot read skipped.
   - **The copier given the folder writable or a network**, and a copy
     whose making could change or send the folder.

.. comp_req:: A step has a home folder it can write
   :id: CREQ_SANDBOX_STEP_HOME
   :derived_from: FEAT_TOOL_WORKS_IN_ITS_ENVIRONMENT
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When a step is run, Sandbox shall give it a home folder its user can write.

   ``DEC_STEP_HOME_IN_TMP``: ``HOME`` is ``/tmp``
   (``EVD_STEP_HOME_NOT_WRITABLE``).

   Failure modes:

   - **The image's home left**, ``/`` for a user no passwd names, and
     read-only.

.. comp_req:: A container's /tmp is kept to the size the grants give
   :id: CREQ_SANDBOX_TMP_LIMIT
   :derived_from: FEAT_TOOL_KEPT_TO_ITS_GRANT
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When a container is made for a run, Sandbox shall limit its /tmp to the size the grants give.

   ``DEC_TMP_LIMITED_BY_GRANTS``: the size of the file system in memory
   ``/tmp`` is.

   Failure modes:

   - **No limit**, and a command writing without end taking the machine's
     memory.

.. comp_req:: A step that ends with /tmp full is told so
   :id: CREQ_SANDBOX_TELLS_FULL_TMP
   :derived_from: FEAT_TOOL_PERFORMED
   :allocated_to: COMP_SANDBOX
   :ears_pattern: unwanted
   :statement: If a step's command ends with the container's /tmp full, then Sandbox shall add to its output a line saying /tmp is full and output may have been lost.

   ``DEC_TMP_LIMITED_BY_GRANTS``: a full ``/tmp`` loses a step's output
   without a word (``EVD_FULL_TMP_LOSES_OUTPUT``), and the parent continues
   the run with the tool's result as the step's output. An empty output from
   a command that printed is not its result, and the model reading it takes
   it for one.

   Failure modes:

   - **Nothing said**, the model reading an empty output as a command that
     printed nothing.
   - **The line said when /tmp is not full**, a command that printed nothing
     reported as having lost its output.

.. comp_req:: Each image asked about is found present with sh and timeout, or reported
   :id: CREQ_SANDBOX_EACH_IMAGE_READY
   :derived_from: FEAT_TOOL_ENVIRONMENT_UNGRANTED_REFUSED
   :allocated_to: COMP_SANDBOX
   :ears_pattern: unwanted
   :statement: If an image the sandbox is asked about is not present or holds no sh or timeout, then Sandbox shall report which it lacks for that image without pulling it.

   What ``CREQ_SANDBOX_IMAGE_READY`` holds of the grants' image, for each image
   a run's tools name (``DEC_IMAGE_BY_DIGEST_NEVER_PULLED``), asked once for
   each image however many tools name it.

   Failure modes:

   - **Only the grants' image asked about**, and a tool's own image absent
     found at its first step.
   - **A report without the image it is about.**

.. comp_req:: A step is performed in its tool's container and image
   :id: CREQ_RUNNER_STEPS_IN_THEIR_ENVIRONMENT
   :derived_from: FEAT_TOOL_WORKS_IN_ITS_ENVIRONMENT, FEAT_TOOL_ENVIRONMENT_SHARED_BY_NAME
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a tool step is performed, Runner shall have the sandbox perform it in its tool's container and image, the grants' image for a tool naming none.

   ``DEC_TOOL_NAMES_ITS_ENVIRONMENT``. A step a model's call makes is its
   called tool's, so it runs in that tool's container and image, not the
   caller's.

   Failure modes:

   - **Every step in the grants' image**, a tool's own ignored.
   - **A call's step in its caller's environment** rather than its tool's.

.. comp_req:: A tool step is performed in a container of its own run
   :id: CREQ_RUNNER_STEPS_IN_THEIR_RUNS_CONTAINERS
   :derived_from: FEAT_TOOL_ENVIRONMENT_SHARED_BY_NAME
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a tool step is performed, Runner shall have the sandbox perform it in a container of the run whose step it is.

   ``DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN``: the run is named to the
   sandbox by its record file, the invoked run's own for a step of a workflow
   a step invokes, and a model's call is its caller's run's.

   Failure modes:

   - **An invoked run's step in its invoker's container** of the same name,
     its image and its leftovers (``EVD_INVOKED_TOOL_RAN_IN_ITS_INVOKERS_IMAGE``).
   - **The run asked for named for every step**, and nothing apart.

.. comp_req:: An invoked run's containers are released when it returns
   :id: CREQ_RUNNER_RELEASES_INVOKED
   :derived_from: FEAT_TOOL_ENVIRONMENT_SHARED_BY_NAME
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When an invoked run returns to the step that invoked it, Runner shall have the sandbox release that run.

   ``DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN``: whether it ended or stopped
   awaiting a step; a stopped one ends the call, which removes everything in
   any case.

   Failure modes:

   - **No release**, and every invoked run's containers kept until the call
     stops.
   - **The invoking run released**, and its next step's container made anew.

.. comp_req:: A tool step is performed seeing the granted folders as its tool names them
   :id: CREQ_RUNNER_STEPS_IN_THEIR_FOLDERS
   :derived_from: FEAT_TOOL_FOLDER_KEPT_READ_ONLY
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a tool step is performed, Runner shall have the sandbox perform it seeing each granted folder as its tool names it.

   ``DEC_TOOL_NAMES_ITS_FOLDERS``. A step a model's call makes is its called
   tool's, so it sees the folders as that tool names them.

   Failure modes:

   - **The views read and not handed on**, every step seeing the folders as
     granted.

.. comp_req:: A tool naming a folder its grants do not grant is refused
   :id: CREQ_RUNNER_REFUSES_UNGRANTED_FOLDER
   :derived_from: FEAT_TOOL_ENVIRONMENT_UNGRANTED_REFUSED
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If a tool a run's manifests name names a folder its grants do not grant, then Runner shall refuse the run before any node runs and report it when checked, naming the tool and the folder.

   ``DEC_TOOL_NAMES_ITS_FOLDERS``, found before the record file is taken, with
   the other faults ``CREQ_RUNNER_REFUSES_UNGRANTED`` finds, in an invoked
   workflow as in the run's own.

   Failure modes:

   - **A view of a folder nobody granted ignored**, and the tool's workflow
     believing it kept the tool from a folder that was never there.
   - **Only the first such tool named.**

.. comp_req:: A tool naming a copy of a folder its grants do not make writable is refused
   :id: CREQ_RUNNER_REFUSES_UNGRANTED_COPY
   :derived_from: FEAT_TOOL_FOLDER_COPIED
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If a tool a run's manifests name names a copy of a folder its grants grant read-only, then Runner shall refuse the run before any node runs and report it when checked, naming the tool and the folder.

   ``DEC_COPY_IN_A_VOLUME``: a copy is space on the daemon's disk with no
   bound, which a person granting no writes did not grant. Found with
   ``CREQ_RUNNER_REFUSES_UNGRANTED_FOLDER``'s faults, by the same pass, so a
   run and a check cannot disagree on it.

   Failure modes:

   - **A copy of a read-only grant made**, and unbounded writes on the
     daemon's disk granted by nobody.
   - **The copy refused at its first step instead**, and a run that could
     not have done its work started and stopped halfway.

.. comp_req:: A tool asking for an image its grants do not allow or the sandbox does not find is refused
   :id: CREQ_RUNNER_REFUSES_UNGRANTED_IMAGE
   :derived_from: FEAT_TOOL_ENVIRONMENT_UNGRANTED_REFUSED
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If a tool the manifest names asks for an image its grants do not name or one the sandbox finds absent or lacking sh or timeout, then Runner shall refuse the run before any node runs naming each tool and why.

   ``DEC_GRANTS_LIST_IMAGES``, found before the record file is taken, as
   ``CREQ_RUNNER_REFUSES_UNGRANTED`` finds the rest. An engine that cannot be
   reached refuses nothing (``DEC_UNREACHABLE_ENGINE_REFUSES_NO_RUN``).

   Failure modes:

   - **An image outside the grants performed in**, which is performing a
     tool with a grant nobody gave.
   - **Only the first such tool named.**

.. comp_req:: A check reports every tool whose image the grants do not allow
   :id: CREQ_RUNNER_CHECKS_TOOL_ENVIRONMENT
   :derived_from: FEAT_RUNNER_CHECKS_WITHOUT_RUNNING
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a check is asked for of a manifest naming a tool, Runner shall also hand back every tool whose image its grants do not name and every image the sandbox does not find ready.

   What a run would be refused for is what a check reports, and it is refused
   for these.

   Failure modes:

   - **A check reporting only the grants' image**, and a tool's own absent
     image found by starting a run.

.. comp_req:: A grants file gives the certificate authorities it names
   :id: CREQ_GRANTS_READS_TRUST
   :derived_from: FEAT_TOOL_TRUSTS_GRANTED_AUTHORITIES
   :allocated_to: COMP_GRANTS_READER
   :ears_pattern: event
   :statement: When a grants file names a trust file, Grants reader shall give that file's path, read relative to the grants file's directory.

   ``DEC_TRUST_IN_THE_GRANTS``. The path is the file itself, a link resolved,
   so what is mounted is the file the grants name and not whatever a link
   names later; the file is checked with the grants, like a granted folder.

   Failure modes:

   - **The path read from the working directory**, and a run started elsewhere
     trusting another file or none.
   - **A link given as the path**, and the mount following it to another file.

.. comp_req:: A trust file that cannot be read refuses the grants at its key
   :id: CREQ_GRANTS_REFUSES_BAD_TRUST
   :derived_from: FEAT_TOOL_GRANTS_UNREADABLE_REFUSED
   :allocated_to: COMP_GRANTS_READER
   :ears_pattern: unwanted
   :statement: If a grants file names a trust file that is not a readable file, then Grants reader shall refuse it at that key naming the path.

   A grant that cannot be honoured refuses the run before anything runs, as a
   folder that is not there does.

   Failure modes:

   - **A missing file read as no trust**, and a run that needed it failing
     later at the first tool reaching the network, far from the cause.
   - **A directory accepted** as the file.

.. comp_req:: A step runs trusting the granted authorities mounted read-only
   :id: CREQ_SANDBOX_TRUSTS_GRANTED
   :derived_from: FEAT_TOOL_TRUSTS_GRANTED_AUTHORITIES
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When a step is run under grants that name a trust file, Sandbox shall run it with SSL_CERT_FILE naming that file mounted read-only in its container.

   ``DEC_TRUST_MOUNTED_READ_ONLY``: the file is mounted when the container is
   made, which ``CREQ_SANDBOX_LOCKED_DOWN`` allows since the grants name it.

   Failure modes:

   - **The file mounted writable**, and a step able to change what every later
     step of the container trusts, or the host's file.
   - **The variable set without the mount**, or the mount made in one
     container of a run and not in another.
   - **A step without trust given one**, where the grants name none.

.. comp_req:: A grants file gives the Docker engine it grants
   :id: CREQ_GRANTS_READS_DOCKER
   :derived_from: FEAT_TOOL_RUNS_CONTAINERS, FEAT_TOOL_CONTAINERS_CONFINED
   :allocated_to: COMP_GRANTS_READER
   :ears_pattern: event
   :statement: When a grants file is read, Grants reader shall give the Docker engine it grants, as its image, the runtime it names or whether it is privileged and the images to load into it, and none when it grants none.

   ``DEC_ENGINE_CONFINED_AS_GRANTED``, ``DEC_ENGINE_IMAGES_LOADED``: a
   ``docker`` table of ``image``, ``runtime``, ``privileged`` and ``images``,
   the last three optional, written as a table or inline.

   Failure modes:

   - **An engine read where none is granted**, and every run made to start
     one.
   - **The images to load dropped**, and a step's ``docker run --pull never``
     failing in an empty engine.

.. comp_req:: A Docker engine granted in a way it cannot be made is refused at its key
   :id: CREQ_GRANTS_REFUSES_BAD_DOCKER
   :derived_from: FEAT_TOOL_CONTAINERS_CONFINED, FEAT_TOOL_GRANTS_UNREADABLE_REFUSED
   :allocated_to: COMP_GRANTS_READER
   :ears_pattern: unwanted
   :statement: If a grants file grants a Docker engine with no pinned image or nothing confining it or a runtime that is no plain name or an image to load named by an image id, then Grants reader shall refuse it at that key.

   A key the table does not hold is refused as any other is
   (``CREQ_GRANTS_REFUSES_UNREADABLE``). An engine confined by nothing would run either without the privileges a
   Docker engine needs, failing at the first step, or with privileges nobody
   granted; the grants say which (``DEC_ENGINE_CONFINED_AS_GRANTED``). An image
   id names nothing to load an image under (``DEC_ENGINE_IMAGES_LOADED``). A
   runtime is passed to the engine as an argument, and a name with a space or
   a comma, or one starting with ``-``, is not one.

   Failure modes:

   - **An unconfined engine accepted**, and found only when it fails to start.
   - **A tagged engine image accepted**, and another image run by the next
     run (``DEC_IMAGE_BY_DIGEST_NEVER_PULLED``).
   - **An image id among the images to load accepted**, and loaded under no
     name a step can ask for.

.. comp_req:: A container is made with a Docker engine beside it when the grants give one
   :id: CREQ_SANDBOX_ENGINE_BESIDE
   :derived_from: FEAT_TOOL_RUNS_CONTAINERS, FEAT_TOOL_CONTAINERS_CONFINED, FEAT_TOOL_ENGINE_ASKED
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When a container asking for a Docker engine is made for a run whose grants give one, Sandbox shall first make it an engine of its own that sees the granted folders and its /tmp as it does, runs as the grants say and reaches nothing else.

   ``DEC_ENGINE_BESIDE_EACH_CONTAINER``, ``DEC_ENGINE_CONFINED_AS_GRANTED``,
   ``DEC_ENGINE_SHARES_TMP``: the container's steps reach the engine through
   ``DOCKER_HOST``. It is ``dockerd`` of the grants' image,
   told it listens without TLS on purpose, named ``agconflo-engine-``, the
   run's eight digits, ``-`` and its container's name, which no container's
   name can equal, labelled with the run's record file, on an internal network
   named after the container, with a volume in memory named after it with
   ``-tmp``. Where the network is granted, the container is joined to the
   bridge as well; the engine never is.

   Failure modes:

   - **The engine on the bridge**, and everything a step starts reaching out
     though no network was granted.
   - **A folder mounted writable in the engine** that the grants made
     read-only for the step.
   - **The container's /tmp not the engine's**, and a test's scratch folder
     handed to ``docker run`` found empty.
   - **One engine for every container of a run**, and one tool seeing what
     another's containers left.

.. comp_req:: A Docker engine holds the images the grants name for it
   :id: CREQ_SANDBOX_ENGINE_LOADED
   :derived_from: FEAT_TOOL_RUNS_CONTAINERS
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When a Docker engine is made, Sandbox shall load into it each image the grants name for it, under the reference the grants name it by, without pulling any.

   ``DEC_ENGINE_IMAGES_LOADED``: each is saved from the container engine the
   sandbox uses, its archive's index annotated with the reference, and loaded
   before any step runs.

   Failure modes:

   - **An image loaded without its name** (``EVD_SAVED_IMAGE_LOSES_ITS_DIGEST_NAME``),
     and a step asking for it by digest failing to pull it.
   - **The saved archive changed beyond its index**, and the image loaded
     altered or refused.

.. comp_req:: A Docker engine that cannot be made or loaded is the engine's failure
   :id: CREQ_SANDBOX_ENGINE_FAILURE
   :derived_from: FEAT_TOOL_ENGINE_FAILURE_LEAVES_THE_STEP
   :allocated_to: COMP_SANDBOX
   :ears_pattern: unwanted
   :statement: If a Docker engine cannot be made or stops or does not answer within 120 seconds or an image cannot be loaded into it, then Sandbox shall report the engine's failure naming the engine or the image and what was said.

   What ``CREQ_SANDBOX_ENGINE_FAILURE_APART`` holds of a container, for its
   engine: the step was never performed, so it has no status or output. An
   engine that stopped is told by its log's last lines.

   Failure modes:

   - **A step performed without its engine**, and its ``docker run`` failing
     as the step's own error.
   - **A wait without end** for an engine that stopped at its start.
   - **A failure without the engine's own words**, leaving its cause unknown.

.. comp_req:: A Docker engine is removed with its network and its /tmp
   :id: CREQ_SANDBOX_ENGINE_REMOVED
   :derived_from: FEAT_TOOL_KEPT_TO_ITS_GRANT
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When the start or resume or answer that made a Docker engine stops, Sandbox shall remove it with its network and volume, and remove every network and volume labelled with a run's record file before its first container.

   What ``CREQ_SANDBOX_REMOVED_AT_THE_END`` and
   ``CREQ_SANDBOX_REMOVES_LEFTOVERS`` hold of a container, for what is made
   beside it, whatever made the call stop, and however far the making got; a
   killed run's engine is a container labelled as the run's, and goes with
   them.

   Failure modes:

   - **A network or volume left** after every call, and the machine filling
     with them.
   - **The volume the engine's image declares left**, ``/var/lib/docker``,
     which a container's removal takes only when asked to
     (``EVD_ENGINE_REMOVAL_LEAVES_ITS_VOLUME``).
   - **A killed run's network left**, and the next call refused for its name.
   - **Another run's network or volume removed.**

.. comp_req:: A Docker engine that cannot be made is reported before the run
   :id: CREQ_SANDBOX_DOCKER_READY
   :derived_from: FEAT_TOOL_ENVIRONMENT_UNGRANTED_REFUSED
   :allocated_to: COMP_SANDBOX
   :ears_pattern: unwanted
   :statement: If the grants give a Docker engine whose image or an image to load is absent or whose runtime or image store the container engine lacks, then Sandbox shall report each such fault when asked without pulling or making anything.

   What ``CREQ_SANDBOX_EACH_IMAGE_READY`` holds of a tool's image, for the
   engine's (``DEC_IMAGE_BY_DIGEST_NEVER_PULLED``,
   ``DEC_ENGINE_CONFINED_AS_GRANTED``). The image store is the containerd
   one where images are to be loaded (``DEC_ENGINE_IMAGES_LOADED``). An
   engine that cannot be reached is reported once, and nothing more asked.

   Failure modes:

   - **A missing runtime found at the first step**, after every step before
     it was paid for.
   - **Only the first absent image reported.**
   - **A classic image store accepted**, and every loaded image missing in
     the engine.
   - **An engine out of reach reported as lacking a runtime**, where
     ``docker info`` answers without its server.

.. comp_req:: A run whose Docker engine cannot be made is refused
   :id: CREQ_RUNNER_REFUSES_UNREADY_DOCKER
   :derived_from: FEAT_TOOL_ENVIRONMENT_UNGRANTED_REFUSED
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If a run naming a tool has grants giving a Docker engine the sandbox reports cannot be made, then Runner shall refuse the run before any node runs naming each fault.

   Found with the tools' images, before the record file is taken, as
   ``CREQ_RUNNER_REFUSES_UNGRANTED_IMAGE`` finds those. An engine that
   cannot be reached refuses nothing (``DEC_UNREACHABLE_ENGINE_REFUSES_NO_RUN``),
   and a run naming no tool asks nothing about it.

   Failure modes:

   - **A run started whose first tool step cannot be performed.**
   - **A run naming no tool refused** for an engine it would never make.

.. comp_req:: A check reports a Docker engine that cannot be made
   :id: CREQ_RUNNER_CHECKS_DOCKER
   :derived_from: FEAT_RUNNER_CHECKS_WITHOUT_RUNNING
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a check is asked for of a manifest naming a tool under grants giving a Docker engine, Runner shall also hand back every fault the sandbox reports of that engine.

   What a run would be refused for is what a check reports, and it is refused
   for these.

   Failure modes:

   - **A check that passes** for a run then refused for its engine.

.. comp_req:: A grants file gives the proxy and the hosts it names
   :id: CREQ_GRANTS_READS_REACH
   :derived_from: FEAT_TOOL_REACHES_AS_GRANTED
   :allocated_to: COMP_GRANTS_READER
   :ears_pattern: event
   :statement: When a grants file is read, Grants reader shall give the proxy it names and each host's name with the IP address it gives, none unless it names them.

   ``DEC_REACH_IN_THE_GRANTS``: ``proxy``, a string, and ``hosts``, a table
   of names to addresses, both beside ``network``.

   Failure modes:

   - **A host's address kept as text**, and a malformed one passed to the
     engine.
   - **The hosts' order lost**, where two give the same name.

.. comp_req:: A proxy or a host that cannot be used refuses the grants at its key
   :id: CREQ_GRANTS_REFUSES_BAD_REACH
   :derived_from: FEAT_TOOL_REACHES_AS_GRANTED, FEAT_TOOL_GRANTS_UNREADABLE_REFUSED
   :allocated_to: COMP_GRANTS_READER
   :ears_pattern: unwanted
   :statement: If a grants file names a proxy or hosts without the network or a proxy that is no http or https address or a host whose name or address is malformed, then Grants reader shall refuse it at that key.

   A proxy without the network would read as reach it does not give. A name
   holds letters, digits, ``-`` and ``.``, not first; an address is IPv4 or
   IPv6; a proxy is ``http://`` or ``https://`` and something after it, with
   no space or comma, as the variables tools read take one address.

   Failure modes:

   - **A proxy accepted without the network**, the person believing a step
     reaches out that cannot.
   - **A host name passed to the engine** holding what its argument splits
     on.

.. comp_req:: A step reaches the network through the granted proxy and resolves the granted hosts
   :id: CREQ_SANDBOX_STEPS_REACH_AS_GRANTED
   :derived_from: FEAT_TOOL_REACHES_AS_GRANTED
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When a container is made under grants naming a proxy or hosts, Sandbox shall give it the proxy in the variables tools read one from, its Docker engine reached directly, and each host's name resolving to its address.

   ``DEC_REACH_IN_THE_GRANTS``: ``HTTP_PROXY``, ``HTTPS_PROXY`` and their
   lower-case twins; ``NO_PROXY`` and its twin name the loopback and the
   container's engine, if it has one; each host is a host entry of the
   container. Nothing is given where the grants name neither.

   Failure modes:

   - **Only one spelling of the variables set**, and a tool reading the
     other going direct and failing.
   - **The engine reached through the proxy**, and a step's ``docker``
     failing wherever a proxy is granted.

.. comp_req:: A grants file gives each secret it names by its name and its file
   :id: CREQ_GRANTS_READS_SECRETS
   :derived_from: FEAT_TOOL_SECRET_OF_ITS_OWN
   :allocated_to: COMP_GRANTS_READER
   :ears_pattern: event
   :statement: When a grants file names secrets, Grants reader shall give each by its name with its file's path, read relative to the grants file's directory with any link resolved, and none unless it names some.

   ``DEC_TOOL_SECRET_GRANTED_AND_NAMED``: ``[secrets]`` holds a name and a
   path each. The path is the file itself, as a trust file's is, so what is
   mounted is the file the grants name and not whatever a link names later.

   Failure modes:

   - **The path read from the working directory**, and a run started
     elsewhere mounting another file or none.
   - **A link given as the path**, and the mount following it to another
     file.

.. comp_req:: A secret whose name or file cannot be used refuses the grants at it
   :id: CREQ_GRANTS_REFUSES_BAD_SECRET
   :derived_from: FEAT_TOOL_SECRET_OF_ITS_OWN
   :allocated_to: COMP_GRANTS_READER
   :ears_pattern: unwanted
   :statement: If a grants file names a secret whose name is not a single plain part of a path or whose path is not a file that can be read, then Grants reader shall refuse it at that secret.

   The name becomes a part of the path ``/run/secrets/<name>``, so it is
   one plain part, as a folder's name is. The file is opened and closed and
   nothing of it read (``DEC_TOOL_SECRET_AS_A_MOUNTED_FILE``).

   Failure modes:

   - **A name climbing out of** ``/run/secrets``, mounting the secret over
     another path.
   - **A missing file or a folder accepted**, and the run failing only when
     the container is made.

.. comp_req:: A manifest gives each tool the secrets it names and whether it asks for the network
   :id: CREQ_PROJECT_READS_TOOL_SECRETS_AND_NETWORK
   :derived_from: FEAT_TOOL_SECRET_OF_ITS_OWN, FEAT_TOOL_NETWORK_ASKED
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: event
   :statement: When a manifest is read, Project reader shall give for each tool the secrets its entry names, sorted and each once, and whether it asks for the network, none and no where its entry says nothing.

   ``DEC_TOOL_SECRET_GRANTED_AND_NAMED``, ``DEC_NETWORK_ASKED_BY_THE_TOOL``:
   ``secrets`` is a list of names and ``network`` a boolean, beside the
   tool's other keys. Sorted and each once, the secrets of two tools compare
   as sets.

   Failure modes:

   - **A tool written as a string given the network**, and every tool of a
     manifest written before this asking for it.
   - **Secrets compared as written**, and two tools naming the same in
     another order refused.

.. comp_req:: A tool's asking for a Docker engine is read from its entry
   :id: CREQ_PROJECT_READS_TOOL_ENGINE
   :ears_pattern: event
   :statement: When a manifest is read, Project reader shall give for each tool whether it asks for a Docker engine, no where its entry says nothing.
   :derived_from: FEAT_TOOL_ENGINE_ASKED
   :allocated_to: COMP_PROJECT_READER

   ``docker`` is a boolean beside the tool's other keys
   (``DEC_ENGINE_ASKED_BY_THE_TOOL``).

   Failure modes:

   - **A tool written as a string given an engine**, and every tool of a
     manifest that never names the key asking for one.
   - **Another kind of value read as yes or no.**

.. comp_req:: Tools of one container asking for other secrets or network refuse the manifest
   :id: CREQ_PROJECT_REFUSES_CONTAINER_DISAGREEING
   :derived_from: FEAT_TOOL_SECRET_OF_ITS_OWN, FEAT_TOOL_NETWORK_ASKED
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: unwanted
   :statement: If two tools running in one container name other secrets or differ in asking for the network, then Project reader shall refuse the manifest at the second tool, naming the first and the container.

   A container is made once, with its mounts and its network, for all its
   tools (``DEC_ONE_CONTAINER_PER_NAME``), as it sees the granted folders one
   way.

   Failure modes:

   - **The second tool given the first one's secrets**, a tool never naming
     the key reading it.
   - **The second tool's asking taken**, and a tool asking for no network
     given it, or one asking given none.

.. comp_req:: Two tools of one container that differ in asking for a Docker engine are refused
   :id: CREQ_PROJECT_REFUSES_ENGINE_DIFFERING
   :ears_pattern: unwanted
   :statement: If two tools running in one container differ in asking for a Docker engine, then Project reader shall refuse the manifest at the second tool, naming the first and the container.
   :derived_from: FEAT_TOOL_ENGINE_ASKED
   :allocated_to: COMP_PROJECT_READER

   A container is made once, for all its tools, and its engine before it
   (``DEC_ONE_CONTAINER_PER_NAME``).

   Failure modes:

   - **The tool whose step comes first deciding**, and the other's steps
     finding an engine in one run and none in the next.
   - **Told as another difference**, the network's or the secrets'.

.. comp_req:: A tool naming a secret the grants do not give refuses the run
   :id: CREQ_RUNNER_REFUSES_UNGRANTED_SECRET
   :derived_from: FEAT_TOOL_SECRET_OF_ITS_OWN
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If a tool a run's manifests name names a secret its grants do not give, then Runner shall refuse the run before any node runs and report it when checked, naming the tool and the secret.

   ``DEC_TOOL_SECRET_GRANTED_AND_NAMED``, as a folder the grants do not
   grant refuses the run (``CREQ_RUNNER_REFUSES_UNGRANTED_FOLDER``).

   Failure modes:

   - **The run started**, and the step that needs the key failing hours in.
   - **The fault named in no check**, and a person learning of it only from
     a refused run.

.. comp_req:: A model offered a tool of a container holding a secret refuses the run
   :id: CREQ_RUNNER_REFUSES_CALLED_SECRET
   :derived_from: FEAT_TOOL_SECRET_OF_ITS_OWN
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If an instance of any workflow a run performs declares a call to a tool whose container holds a secret, then Runner shall refuse the run before any node runs and report it when checked, naming the instance, the tool and the container.

   ``DEC_SECRET_CONTAINER_NEVER_CALLED``: any step in the container can read
   the secret, so every tool of it is closed to calls. An invoked workflow's
   containers are its own (``DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN``), so
   each workflow's calls are checked against its own tools.

   Failure modes:

   - **Only the tool naming the secret refused**, and a run tool beside it
     handing a model the file.
   - **An invoked workflow left unchecked**, and a model three levels down
     offered the key.

.. comp_req:: A tool's step is handed the secrets its tool names and whether it asks for the network
   :id: CREQ_RUNNER_HANDS_THE_TOOL_ITS_REACH
   :derived_from: FEAT_TOOL_SECRET_OF_ITS_OWN, FEAT_TOOL_NETWORK_ASKED
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When the runner has a tool's step performed, Runner shall hand the sandbox the secrets that tool names and whether it asks for the network, with the container and the folders' views.

   Failure modes:

   - **Nothing handed**, and every container made with no secret and no
     network whatever its tools ask.

.. comp_req:: A tool's step is handed whether its tool asks for a Docker engine
   :id: CREQ_RUNNER_HANDS_THE_ENGINE_ASKED
   :ears_pattern: event
   :statement: When the runner has a tool's step performed, Runner shall hand the sandbox whether that tool asks for a Docker engine.
   :derived_from: FEAT_TOOL_ENGINE_ASKED
   :allocated_to: COMP_RUNNER

   Failure modes:

   - **Nothing handed**, and no container given an engine whatever its tools
     ask.

.. comp_req:: A container holds the granted secrets its tools name, read-only, and no other
   :id: CREQ_SANDBOX_MOUNTS_NAMED_SECRETS
   :derived_from: FEAT_TOOL_SECRET_OF_ITS_OWN
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When a container is made for a step, Sandbox shall mount each granted secret the step names read-only at /run/secrets/<name> in it and mount no other secret.

   ``DEC_TOOL_SECRET_AS_A_MOUNTED_FILE``: the file is bound as the trust file
   is, outside ``/work``; the sandbox hands Docker its path and never reads
   it. A secret the grants do not give, which the runner refuses before any
   step, is the engine's failure here.

   Failure modes:

   - **Every granted secret in every container**, and a model's experiment
     reading the app's key.
   - **The file mounted writable**, and a step overwriting the key.

.. comp_req:: A container gets the network only where its tools ask for it and the grants grant it
   :id: CREQ_SANDBOX_NETWORK_WHERE_ASKED
   :derived_from: FEAT_TOOL_NETWORK_ASKED
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When a container is made for a step, Sandbox shall give it the bridge network, and join its Docker engine's container to it, only where the grants grant the network and the step asks for it.

   ``DEC_NETWORK_ASKED_BY_THE_TOOL``. ``CREQ_SANDBOX_LOCKED_DOWN`` still holds:
   no network unless granted. The proxy and the hosts still reach every
   container (``CREQ_SANDBOX_STEPS_REACH_AS_GRANTED``); offline they reach
   nothing.

   Failure modes:

   - **The grants' network given to every container**, and the commands a
     model makes up fetching what they like.
   - **A step asking given the network the grants do not grant.**

.. comp_req:: A grants file gives each setting it names by its name and its text
   :id: CREQ_GRANTS_READS_SETTINGS
   :derived_from: FEAT_TOOL_SETTINGS
   :allocated_to: COMP_GRANTS_READER
   :ears_pattern: event
   :statement: When a grants file names settings, Grants reader shall give each by its name with its text as the file writes it, in the order written, and none unless it names some.

   ``DEC_TOOL_SETTINGS_IN_THE_GRANTS``: ``[settings]`` holds a name and a
   text each; the empty text is a setting given.

   Failure modes:

   - **A text trimmed or unescaped twice**, and a command given as a
     setting running other shell than the person wrote.
   - **A setting lost or found by the wrong name.**

.. comp_req:: A setting whose name cannot be a variable of its own refuses the grants at it
   :id: CREQ_GRANTS_REFUSES_BAD_SETTING
   :derived_from: FEAT_TOOL_SETTINGS
   :allocated_to: COMP_GRANTS_READER
   :ears_pattern: unwanted
   :statement: If a grants file names a setting whose name is not lowercase letters and digits and _ beginning with a letter or is a variable the sandbox sets itself, then Grants reader shall refuse it at that setting.

   ``DEC_SETTING_AS_AN_ENVIRONMENT_VARIABLE``: the name becomes a variable
   of the step's environment; the sandbox's own are taken from the list it
   sets them by, so the two cannot drift apart.

   Failure modes:

   - **A setting named** ``http_proxy``, overriding the proxy for the tools
     naming it.
   - **A name no shell reads as a variable**, such as one holding a dash,
     and a command never seeing its setting.

.. comp_req:: A manifest gives each tool the settings it names and the one it is offered with
   :id: CREQ_PROJECT_READS_TOOL_SETTINGS
   :derived_from: FEAT_TOOL_SETTINGS, FEAT_TOOL_OFFERED_WHERE_SET
   :allocated_to: COMP_PROJECT_READER
   :ears_pattern: event
   :statement: When a manifest is read, Project reader shall give for each tool the settings its entry names, sorted and each once, and the setting it names under when, none where its entry names none.

   ``DEC_TOOL_SETTINGS_IN_THE_GRANTS``, ``DEC_TOOL_PROVIDED_WHEN_ITS_SETTING_IS_SET``:
   ``settings`` is a list of names, ``when`` one name; neither need name
   the other.

   Failure modes:

   - **A setting the entry names lost**, and its command reading an empty
     variable.
   - **``when`` lost**, and a tool offered on a project that cannot serve
     it.

.. comp_req:: A step's command is handed each setting its tool names as a variable of that name
   :id: CREQ_SANDBOX_HANDS_NAMED_SETTINGS
   :derived_from: FEAT_TOOL_SETTINGS
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When a step is performed, Sandbox shall hand its command each setting its environment names as a variable of the setting's name holding its text, and no other setting.

   ``DEC_SETTING_AS_AN_ENVIRONMENT_VARIABLE``: each is ``-e name=text`` on
   the step's ``docker exec``, so another step of the same container sees
   only its own. The step's wrapper names its own variables in capitals,
   which no setting's name holds, so none is overwritten before the command
   runs.

   Failure modes:

   - **A setting left in the container for its later steps**, and a tool
     reading what it never named.
   - **A setting overwritten by the wrapper**, such as ``t`` by its time
     limit.

.. comp_req:: A tool's step is handed the settings its tool names with the texts the grants give
   :id: CREQ_RUNNER_HANDS_THE_TOOL_ITS_SETTINGS
   :derived_from: FEAT_TOOL_SETTINGS
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When the runner has a tool's step performed, Runner shall hand the sandbox each setting that tool names with the text the grants give it, and no other setting.

   ``DEC_TOOL_SETTINGS_IN_THE_GRANTS``.

   Failure modes:

   - **Every setting handed to every tool**, and a command reading values
     it never named.
   - **A named setting dropped**, and its command running with an empty
     variable.

.. comp_req:: A setting a tool names that the grants do not give refuses the run
   :id: CREQ_RUNNER_REFUSES_SETTING_NOT_GIVEN
   :derived_from: FEAT_TOOL_SETTINGS
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If a tool a run's manifests name names a setting under settings or when that its grants do not give, then Runner shall refuse the run before any node runs and report it when checked, naming the tool and the setting.

   ``DEC_TOOL_SETTINGS_IN_THE_GRANTS``: a project without what the setting
   holds gives it as ``""``, so a misspelt name is refused rather than run
   with an empty variable.

   Failure modes:

   - **A misspelt setting run as an empty one**, and a tool offered on
     every project or a command running nothing.

.. comp_req:: An instance performed by a tool offered only where its setting is set refuses the run
   :id: CREQ_RUNNER_REFUSES_WHEN_PERFORMED
   :derived_from: FEAT_TOOL_OFFERED_WHERE_SET
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If an instance of any workflow a run performs is of the node type of a tool naming a setting under when, then Runner shall refuse the run before any node runs and report it when checked, whatever the setting holds.

   ``DEC_TOOL_PROVIDED_WHEN_ITS_SETTING_IS_SET``: such a tool may only be
   called, so the runs with and without it run the same instances; refused
   even where the setting is set, a workflow checked on one project does
   not break on another.

   Failure modes:

   - **A run without the setting stopping at that instance**, after a run
     with it passed its check.

.. comp_req:: A call to a tool whose setting has no text is dropped from every workflow of the run
   :id: CREQ_RUNNER_DROPS_UNPROVIDED_CALLS
   :derived_from: FEAT_TOOL_OFFERED_WHERE_SET
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a run is started or resumed or answered, Runner shall drop from the calls of every instance of the workflow and of each it invokes each tool naming a setting under when that the grants give no text.

   ``DEC_TOOL_PROVIDED_WHEN_ITS_SETTING_IS_SET``: the model is sent the
   calls that are left, and a script reads them
   (``DEC_SCRIPT_READS_ITS_CALLS``).

   Failure modes:

   - **The tool still offered**, and a model calling a graph the project
     does not have.
   - **The drop made in the run's own workflow alone**, and an invoked
     workflow's step offering it.

.. comp_req:: A grants file gives the folder a Docker engine's data is kept in
   :id: CREQ_GRANTS_READS_ENGINE_STORAGE
   :derived_from: FEAT_ENGINE_DATA_WHERE_GRANTED
   :allocated_to: COMP_GRANTS_READER
   :ears_pattern: event
   :statement: When a grants file names a folder for its Docker engine's data, Grants reader shall give that folder's path, read relative to the grants file's directory with any link resolved, and none when it names none.

   ``DEC_ENGINE_STORAGE_WHERE_GRANTED``: ``storage`` beside the engine's image.

   Failure modes:

   - **The path read from the working directory**, and the data of a run started
     elsewhere in another folder.
   - **None given as one**, and every engine's data moved out of its volume.

.. comp_req:: A folder for a Docker engine's data that is not there refuses the grants at it
   :id: CREQ_GRANTS_REFUSES_BAD_ENGINE_STORAGE
   :derived_from: FEAT_ENGINE_DATA_WHERE_GRANTED
   :allocated_to: COMP_GRANTS_READER
   :ears_pattern: unwanted
   :statement: If the folder a grants file names for its Docker engine's data is not there or is no directory, then Grants reader shall refuse the grants at that key, naming the path.

   A disk that is not mounted is the common case, so the folder is not made.

   Failure modes:

   - **The folder made where the disk is not mounted**, and the data on the disk it was
     to be kept off.
   - **The fault met only when the first engine is made**, hours into a run.

.. comp_req:: A Docker engine keeps its data in a folder of its own in the one the grants name
   :id: CREQ_SANDBOX_ENGINE_STORAGE
   :derived_from: FEAT_ENGINE_DATA_WHERE_GRANTED
   :allocated_to: COMP_SANDBOX
   :ears_pattern: event
   :statement: When the grants name a folder for a Docker engine's data, Sandbox shall keep each engine's data in a folder of its own there and remove that folder with the engine, and first those that killed engines of its run left.

   The engine is named after its run and its container, and so is its folder, by which a
   killed run's is known. Its files are root's in the engine's container, so a container
   of the engine's image, given that folder alone and no network, removes them.

   Failure modes:

   - **Two engines given one folder**, and the data of both broken.
   - **The folder left** after every run, and the disk filling with them.
   - **A folder of another run removed**, whose engine is at work in it.
   - **The volume its image declares made all the same**, and the data on the other disk.

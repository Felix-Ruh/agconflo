============================================
A tool in the environment its workflow names
============================================

A tool performed in the environment the workflow's manifest names for it,
from what the person's grants allow, beside the other tools naming the same
one and apart from the rest. Most requirements here derive from
``STKH_TOOL_ENVIRONMENT``, the others from the goals they name, and each is
written against the decisions in ``decisions/tools``.

What a tool may touch is not decided here: it is ``features/tools``', and its
requirements hold for a tool in any environment unchanged. Nor is how an
environment is made - an image, a container shared by name, a home folder -
which those decisions say. What is added is where a tool's step is performed,
what it shares, and the refusal of an environment the person has not granted.
The last two requirements, of a folder a tool may only read and of a copy it
may change, narrow from the workflow's side what a tool may touch, as
``STKH_TOOL_GIVEN_LESS_THAN_GRANTED`` asks.

Each requirement was checked by hand against the two questions every body here
answers: could it be false while its parents hold, and could they hold while it
is false? Seven statements are ``event``, one ``unwanted`` and one
``ubiquitous``. The fourth, that a
tool step trusts the authorities the person grants, has an architecture of its
own, ``ARCH_TOOL_TRUST``, since it came after the first three were allocated,
and so have those after it: a tool step's own containers,
``ARCH_TOOL_CONTAINERS``, reaching the network as granted,
``ARCH_TOOL_REACH``, a folder kept read-only, ``ARCH_TOOL_FOLDERS``, and the
last, ``ARCH_TOOL_FOLDER_COPIES``.

.. feat_req:: A tool's step is performed in the environment its manifest names for it
   :id: FEAT_TOOL_WORKS_IN_ITS_ENVIRONMENT
   :derived_from: STKH_TOOL_ENVIRONMENT
   :ears_pattern: event
   :verification_method: test
   :statement: When a tool's step is performed, Agconflo shall perform it in the environment the manifest names for that tool, or the grants' own when it names none, with a home folder the step can write.

   The parent at the level of a step: the environment a tool runs in is the
   one its workflow named, not the one every other tool of the run was given.
   A tool naming none keeps what the first slice of tools gave every tool,
   the environment the person granted.

   It can be false while the parent holds. A host that reads the environment
   a manifest names, and performs the step in it with no home it can write,
   runs the tool where the workflow said while every tool keeping a cache or
   its settings in its home fails there - named in the letter of the parent,
   of no use in its reason, which is that tools need their environment to
   work.

   It claims no more than the parent: which environments exist and what a
   home is are decisions (``DEC_TOOL_NAMES_ITS_ENVIRONMENT``,
   ``DEC_STEP_HOME_IN_TMP``).

.. feat_req:: Tools of one run naming one environment share what they leave in it within a call
   :id: FEAT_TOOL_ENVIRONMENT_SHARED_BY_NAME
   :derived_from: STKH_TOOL_ENVIRONMENT
   :ears_pattern: event
   :verification_method: test
   :statement: When steps of tools naming one environment are performed for one run within one start or resume or answer, Agconflo shall let each see what the others left outside the granted folders and keep it from tools of another environment or run.

   The parent's second reason: a build and the tests of what it built share
   what the build left, and a third tool sees none of it, even in the same
   image. What lies inside a granted folder every tool of the run sees, by
   its grant; what is shared by name is everything else a step leaves behind
   it in its environment.

   It holds within one run. The parent has a workflow name the environments
   of its own tools, because it knows what they do; a workflow another one
   invokes runs as a run of its own, and the names its tools use were never
   agreed with its invoker's, so what one of them left is kept from the other.
   Changed by ``DEC_CHANGE_TOOL_ENVIRONMENT_SHARED_BY_NAME``.

   It holds within one start, resume or answer, and says so. An environment
   kept between them would be one nothing could tell was still in use
   (``DEC_ONE_CONTAINER_PER_NAME``), and what must outlast the call belongs in
   a granted folder, where it lasts. The parent asks that what one tool left
   be seen by the next, not that it be kept for days.

   It can be false while the parent holds. A host giving every tool its own
   environment, or all of them one, names environments by the workflow in the
   letter of the parent, and either shares nothing a build left or shares it
   with everything.

.. feat_req:: A tool's environment its grants do not allow is refused before the run starts
   :id: FEAT_TOOL_ENVIRONMENT_UNGRANTED_REFUSED
   :derived_from: STKH_TOOL_ENVIRONMENT, STKH_TOOLS_CONFINED, STKH_WIRING_CHECKED
   :ears_pattern: unwanted
   :verification_method: test
   :statement: If a tool a run's manifest names asks for an environment its grants do not allow or that is absent or that another tool asks for differently, then Agconflo shall refuse the run before any node in it runs and say which tool and why.

   ``STKH_TOOL_ENVIRONMENT`` has the workflow ask and the person grant, and
   ``STKH_TOOLS_CONFINED`` refuses the other answer to an environment not
   granted, which is performing the tool in it anyway. An environment absent
   from the machine, or asked for two ways by two tools, is a run that cannot
   finish as written, which ``STKH_WIRING_CHECKED`` refuses before anything
   runs.

   It can be false while all three hold, for the reason
   ``FEAT_TOOL_UNGRANTED_REFUSED`` can: found at the tool's first step, the
   fault is refused only after every step before it was paid for.

.. feat_arch:: A tool's environment is read by the project and grants readers, made by the sandbox and chosen by the runner
   :id: ARCH_TOOL_ENVIRONMENT
   :realises: FEAT_TOOL_WORKS_IN_ITS_ENVIRONMENT, FEAT_TOOL_ENVIRONMENT_SHARED_BY_NAME, FEAT_TOOL_ENVIRONMENT_UNGRANTED_REFUSED
   :uses: COMP_PROJECT_READER, COMP_GRANTS_READER, COMP_SANDBOX, COMP_RUNNER
   :statement: Agconflo shall allocate performing a tool in its environment to the project reader, the grants reader, the sandbox and the runner.

   Four components of performing a tool, each given one more thing to do:

   - The project reader reads the image and the container each tool's entry
     names, and refuses an entry naming them wrongly.
   - The grants reader reads the images the grants allow beside their image,
     and the size ``/tmp`` is given.
   - The sandbox makes one container for each name each run's tools use in a
     call, each from its tool's image, gives every step a home folder it can
     write, keeps ``/tmp`` to its size and says when a step filled it, finds
     each image ready, and removes a run's containers when told the run ended.
   - The runner performs each step in its tool's container and image for the
     step's own run, tells the sandbox when an invoked run returns, and
     refuses a tool whose image the grants do not allow or the sandbox does not
     find.

   The tool performer is not among them: what a step's action comes to does
   not depend on where it is performed. Neither is the command line, whose
   grants file carries the images as it carries the rest.

   The decisions this is built against are named here rather than linked:

   - ``DEC_TOOL_NAMES_ITS_ENVIRONMENT``: the project reader.
   - ``DEC_GRANTS_LIST_IMAGES``, ``DEC_TMP_LIMITED_BY_GRANTS``: the grants
     reader.
   - ``DEC_ONE_CONTAINER_PER_NAME``, ``DEC_STEP_HOME_IN_TMP``,
     ``DEC_TMP_LIMITED_BY_GRANTS``, ``DEC_STEP_USER_NEVER_ROOT``,
     ``DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN``: the sandbox.
   - ``DEC_GRANTS_LIST_IMAGES``, ``DEC_UNREACHABLE_ENGINE_REFUSES_NO_RUN``,
     ``DEC_INVOKED_RUN_IN_CONTAINERS_OF_ITS_OWN``: the runner.

.. feat_req:: A tool step trusts the certificate authorities the person grants
   :id: FEAT_TOOL_TRUSTS_GRANTED_AUTHORITIES
   :derived_from: STKH_TOOL_ENVIRONMENT
   :ears_pattern: event
   :verification_method: test
   :statement: When a person's grants name certificate authorities, Agconflo shall have every tool step of the run trust them.

   The parent has the environment a tool runs in come from what the person
   grants, and on a machine whose outgoing TLS is intercepted an environment
   that does not trust the machine's authority is one where no tool reaching
   the network can work (``EVD_CONTAINER_TLS_INTERCEPTED``).

   It can be false while the parent holds. A host that performs every tool in
   the environment its workflow names, granted a network it cannot use, meets
   the parent in its letter and leaves every tool that fetches anything
   failing - ``ubc`` among them, which is the use a self-hosting workflow puts
   a tool to first.

   It claims no more than the parent: which authorities is the person's, and
   a person naming none is given none.

.. feat_arch:: Trusting granted authorities splits between the grants reader and the sandbox
   :id: ARCH_TOOL_TRUST
   :realises: FEAT_TOOL_TRUSTS_GRANTED_AUTHORITIES
   :uses: COMP_GRANTS_READER, COMP_SANDBOX
   :statement: Agconflo shall allocate trusting the granted certificate authorities to the grants reader and the sandbox.

   The grants reader answers what was granted: the file of authorities, read
   when the grants are, or the grants refused where it names one that cannot
   be read. The sandbox answers what a container does with it: the file
   mounted read-only in each container, and every step run trusting it
   (``DEC_TRUST_IN_THE_GRANTS``, ``DEC_TRUST_MOUNTED_READ_ONLY``).

.. feat_req:: A tool step can start containers that see what the step sees
   :id: FEAT_TOOL_RUNS_CONTAINERS
   :derived_from: STKH_TOOL_RUNS_CONTAINERS
   :ears_pattern: event
   :verification_method: test
   :statement: When a person's grants give a run a container engine, Agconflo shall let each step of a tool that asks for one start containers that see the step's granted folders and its /tmp at the paths the step sees them.

   The parent's first half, at the level of a step. A container a step starts
   is handed paths by the step's command, as a test hands a scratch folder to
   the container it starts; a container that saw other paths, or none of the
   step's, would start and see nothing the step meant.

   It can be false while the parent holds. A host that lets a step start
   containers seeing nothing of the step meets the parent in its letter and
   leaves every test that mounts a folder failing, Agconflo's own among them.

.. feat_req:: A container a tool step starts is kept to the step's grant
   :id: FEAT_TOOL_CONTAINERS_CONFINED
   :derived_from: STKH_TOOL_RUNS_CONTAINERS, STKH_TOOLS_CONFINED
   :ears_pattern: ubiquitous
   :verification_method: test
   :statement: Agconflo shall keep a container a tool step starts from changing anything the step's grants do not let the step change and from reaching any network the step is not granted.

   The parent's second half: what the step could not change, a container it
   starts cannot change either, a folder granted read-only included, and
   whatever the container asks for - privileges, the root of the machine - it
   gets from what the step was given and not from the machine.

   It can be false while the parents hold only if a container's reach could
   exceed the step's while no tool changed anything outside its grant, and it
   cannot: the container is the step's act. It claims the network as well,
   since ``FEAT_TOOL_KEPT_TO_ITS_GRANT`` keeps a step off any network not
   granted and a container started by the step is no way around it.

.. feat_arch:: A tool's containers split between the grants reader, the sandbox and the runner
   :id: ARCH_TOOL_CONTAINERS
   :realises: FEAT_TOOL_RUNS_CONTAINERS, FEAT_TOOL_CONTAINERS_CONFINED, FEAT_TOOL_ENGINE_ASKED
   :uses: COMP_GRANTS_READER, COMP_SANDBOX, COMP_RUNNER, COMP_PROJECT_READER
   :statement: Agconflo shall allocate a tool step's own containers to the grants reader, the sandbox and the runner.

   - The grants reader reads the engine the grants give, the image it is made
     from, what confines it and the images loaded into it, and refuses one it
     could not make.
   - The project reader reads whether a tool's entry asks for an engine, and
     refuses tools of one container asking otherwise than each other; the
     runner hands the sandbox each step's asking.
   - The sandbox makes an engine beside each container that asks for one, with
     what the container sees, loads it, has the container's steps reach it,
     finds before a run whether it can be made, and removes it with the
     container.
   - The runner refuses a run, and a check reports, when the sandbox finds the
     engine cannot be made.

   The decisions it is built against are named here rather than linked:
   ``DEC_ENGINE_ASKED_BY_THE_TOOL``, ``DEC_ENGINE_CONFINED_AS_GRANTED``,
   ``DEC_ENGINE_IMAGES_LOADED`` and ``DEC_ENGINE_SHARES_TMP``.

.. feat_req:: A tool step reaches the network the way the person's grants say
   :id: FEAT_TOOL_REACHES_AS_GRANTED
   :derived_from: STKH_TOOL_ENVIRONMENT
   :ears_pattern: event
   :verification_method: test
   :statement: When a person's grants name a proxy or addresses for names, Agconflo shall have every tool step of the run reach the network through that proxy and resolve those names to those addresses.

   The parent has the environment a tool runs in come from what the person
   grants, and on a machine whose only way out is a proxy, or whose names
   resolve only there, a tool granted the network reaches nothing without
   them (``EVD_UBC_IN_DSH_NEEDS_PROXY_AND_HOST``).

   It can be false while the parent holds, as
   ``FEAT_TOOL_TRUSTS_GRANTED_AUTHORITIES`` can: every tool runs where its
   workflow names, granted a network it cannot use. It claims no more than
   the parent: a proxy and addresses add no reach of their own, and are the
   person's to name.

.. feat_arch:: Reaching the network as granted splits between the grants reader and the sandbox
   :id: ARCH_TOOL_REACH
   :realises: FEAT_TOOL_REACHES_AS_GRANTED
   :uses: COMP_GRANTS_READER, COMP_SANDBOX
   :statement: Agconflo shall allocate reaching the network as granted to the grants reader and the sandbox.

   The grants reader reads the proxy and the hosts, and refuses them without
   a granted network or written so they cannot be used; the sandbox gives
   them to each container it makes (``DEC_REACH_IN_THE_GRANTS``).

.. feat_req:: A tool's step cannot change a folder its workflow names read-only for it
   :id: FEAT_TOOL_FOLDER_KEPT_READ_ONLY
   :derived_from: STKH_TOOL_GIVEN_LESS_THAN_GRANTED
   :ears_pattern: event
   :verification_method: test
   :statement: When a tool's step is performed, Agconflo shall keep it from changing a granted folder its workflow names read-only for that tool.

   The parent's first half at the level of a step: the folder the person
   granted for changing stays changeable by the run's other tools, and this
   tool's step cannot change it, whatever its command does.

   It can be false while the parent holds: a host that lets the workflow say
   so and tells the tool's model not to write there, without keeping the
   step from it, lets a workflow keep a tool from changing the folder in the
   letter of the parent and in no other way.

.. feat_arch:: How a tool sees the granted folders is read by the project reader, checked by the runner and made by the sandbox
   :id: ARCH_TOOL_FOLDERS
   :realises: FEAT_TOOL_FOLDER_KEPT_READ_ONLY
   :uses: COMP_PROJECT_READER, COMP_SANDBOX, COMP_RUNNER
   :statement: Agconflo shall allocate giving a tool less of a granted folder than the grants give to the project reader, the sandbox and the runner.

   - The project reader reads the folders each tool's entry names with their
     views, and refuses a view there is none of or two in one container.
   - The runner refuses a tool naming a folder the grants do not grant, and
     hands the sandbox each step's views.
   - The sandbox makes each container seeing each granted folder as its
     tool names it, in it and in its Docker engine.

   The grants reader is not among them: the grants are read as before, and
   are the most any view may give. It is built against
   ``DEC_TOOL_NAMES_ITS_FOLDERS``.

.. feat_req:: A tool's step can work on a copy of a folder that no other run sees and that goes with its run
   :id: FEAT_TOOL_FOLDER_COPIED
   :derived_from: STKH_TOOL_GIVEN_LESS_THAN_GRANTED
   :ears_pattern: event
   :verification_method: test
   :statement: When a tool's step is performed whose workflow names a copy of a granted folder for that tool, Agconflo shall have the step work on a copy of that folder that no other run sees and that goes with its run, and leave the folder unchanged.

   The parent's second half at the level of a step: a step that tries
   something out changes what it likes, and neither the change under review
   nor another run's experiment sees it.

   It can be false while the parent holds: a host that copies the folder for
   the whole call, one copy shared by every run, keeps the person's folder
   unchanged and the copy gone at the end, as the parent asks of a run's own
   changes only in a call of one run, and lets two invoked checks of one call
   see each other's probes.

   The copy is the folder when the run first asked a step of that tool's
   container: a change another tool of the run makes afterwards is not in it,
   and a fresh copy is a run of its own.

.. feat_arch:: A copy of a granted folder is read by the project reader, checked by the runner and made by the sandbox
   :id: ARCH_TOOL_FOLDER_COPIES
   :realises: FEAT_TOOL_FOLDER_COPIED
   :uses: COMP_PROJECT_READER, COMP_SANDBOX, COMP_RUNNER
   :statement: Agconflo shall allocate giving a tool a copy of a granted folder to the project reader, the sandbox and the runner.

   - The project reader reads ``"copy"`` as a view, as it reads
     ``"read-only"``.
   - The runner refuses a copy of a folder the grants do not make writable,
     and hands the sandbox each step's views and its run.
   - The sandbox makes the copy when it makes the container of that tool's
     run, mounts it in the container and its Docker engine where the folder
     would be, and removes it with the run's other containers.

   It has an architecture of its own rather than being added to
   ``ARCH_TOOL_FOLDERS`` because it came in a later commit of the same work.
   It is built against ``DEC_TOOL_NAMES_ITS_FOLDERS`` and
   ``DEC_COPY_IN_A_VOLUME``.

.. feat_req:: A tool's steps are given a secret the person grants, and no model's call is
   :id: FEAT_TOOL_SECRET_OF_ITS_OWN
   :derived_from: STKH_TOOL_SECRET_WIRED_ONLY
   :ears_pattern: event
   :verification_method: test
   :statement: When a person's grants give a secret and a tool's manifest entry names it, Agconflo shall give it to that tool's steps alone and refuse a workflow offering that tool, or any tool of its container, to a model.

   The parent at the level of a tool: the secret is the person's to grant,
   which tool uses it the workflow's to say
   (``DEC_TOOL_SECRET_GRANTED_AND_NAMED``), and no model's call reaches a
   container holding it (``DEC_SECRET_CONTAINER_NEVER_CALLED``).

   It can be false while the parent holds: a host giving the secret to every
   container of a run, and offering models no tool at all, keeps it from
   every model's call and still hands it to tools that never needed it.

.. feat_arch:: A secret is granted by the grants reader, named by the project reader, checked by the runner and mounted by the sandbox
   :id: ARCH_TOOL_SECRETS
   :realises: FEAT_TOOL_SECRET_OF_ITS_OWN
   :uses: COMP_GRANTS_READER, COMP_PROJECT_READER, COMP_RUNNER, COMP_SANDBOX
   :statement: Agconflo shall allocate giving a tool a secret to the grants reader, the project reader, the runner and the sandbox.

   - The grants reader reads each secret's name and file, or refuses it.
   - The project reader reads the secrets a tool's entry names.
   - The runner refuses a secret the grants do not give and a call to any
     tool of a container holding one, and hands the sandbox each step's
     secrets.
   - The sandbox mounts each read-only at ``/run/secrets/<name>`` in the
     containers whose tools name it (``DEC_TOOL_SECRET_AS_A_MOUNTED_FILE``).

.. feat_req:: A tool reaches the network only where it asks for it and the person grants it
   :id: FEAT_TOOL_NETWORK_ASKED
   :derived_from: STKH_TOOL_ENVIRONMENT
   :ears_pattern: event
   :verification_method: test
   :statement: When a person's grants grant the network, Agconflo shall give it to the steps of the tools whose manifest entries ask for it, and to no other.

   The parent names the environment each tool runs in from what the person
   grants; the network is part of it, and a workflow asks for it tool by
   tool so that its GitHub steps or a web search reach out beside a model's
   experiments kept offline (``DEC_NETWORK_ASKED_BY_THE_TOOL``).

   It can be false while the parent holds: a host giving every tool of a
   run the network once the person grants it names each tool's environment
   from the grants, as the parent asks, and still hands the network to the
   commands a model makes up.

.. feat_req:: A tool gets a container engine only where it asks for one and the person grants it
   :id: FEAT_TOOL_ENGINE_ASKED
   :ears_pattern: event
   :statement: When a person's grants give a run a container engine, Agconflo shall give one to the containers of the tools whose manifest entries ask for it, and to no other.
   :derived_from: STKH_TOOL_ENVIRONMENT
   :verification_method: test

   The parent names the environment each tool runs in from what the person
   grants; an engine is part of it, as the network is
   (``FEAT_TOOL_NETWORK_ASKED``). A tool reading a file has no use for one,
   and one holding a secret should have none beside it
   (``DEC_ENGINE_ASKED_BY_THE_TOOL``).

   It can be false while the parent holds: a host giving every tool an engine
   once the grants give one names each tool's environment from the grants, as
   the parent asks, and starts an engine for each file read.

.. feat_arch:: The network a tool asks for is read by the project reader and given by the sandbox
   :id: ARCH_TOOL_NETWORK_ASKED
   :realises: FEAT_TOOL_NETWORK_ASKED
   :uses: COMP_PROJECT_READER, COMP_RUNNER, COMP_SANDBOX
   :statement: Agconflo shall allocate giving a tool the network it asks for to the project reader, the runner and the sandbox.

   - The project reader reads whether a tool's entry asks for the network,
     and refuses tools of one container asking otherwise than each other.
   - The runner hands the sandbox each step's asking.
   - The sandbox gives a container the network where its tools ask and the
     grants grant it, and none elsewhere.

.. feat_req:: A tool's command reads the settings the person gives the run, by the names its entry uses
   :id: FEAT_TOOL_SETTINGS
   :derived_from: STKH_WORKFLOW_FITS_ITS_PROJECT, STKH_TOOL_ENVIRONMENT
   :ears_pattern: event
   :verification_method: test
   :statement: When a person's grants give a setting and a tool's manifest entry names it, Agconflo shall hand that tool's command the setting's text under its name, and refuse a run whose tools name a setting the grants do not give.

   The first parent at the level of a tool: what differs between projects
   reaches the tools that need it from the grants, the documents unchanged
   (``DEC_TOOL_SETTINGS_IN_THE_GRANTS``); the second: it is part of the
   environment the person grants, as a variable
   (``DEC_SETTING_AS_AN_ENVIRONMENT_VARIABLE``).

   It can be false while both parents hold: a host handing every setting
   to every tool fits the workflow to its project and names each tool's
   environment from the grants, while a command reads values it never
   named.

.. feat_arch:: A setting is given by the grants reader, named by the project reader, checked by the runner and handed on by the sandbox
   :id: ARCH_TOOL_SETTINGS
   :realises: FEAT_TOOL_SETTINGS
   :uses: COMP_GRANTS_READER, COMP_PROJECT_READER, COMP_RUNNER, COMP_SANDBOX
   :statement: Agconflo shall allocate handing a tool its settings to the grants reader, the project reader, the runner and the sandbox.

   - The grants reader reads each setting's name and text, or refuses its
     name.
   - The project reader reads the settings a tool's entry names.
   - The runner refuses a setting the grants do not give, and hands the
     sandbox each step's settings.
   - The sandbox gives each to the step's command as a variable of its name.

.. feat_req:: A tool is offered to a model only in the runs that give it its setting
   :id: FEAT_TOOL_OFFERED_WHERE_SET
   :derived_from: STKH_WORKFLOW_FITS_ITS_PROJECT
   :ears_pattern: event
   :verification_method: test
   :statement: When a tool's manifest entry names a setting under when, Agconflo shall offer that tool to a model only where the person's grants give that setting a text, and refuse a run any instance of which that tool performs.

   The parent at the level of a step: the same documents offer a project's
   graph where it has one and nothing where it has none
   (``DEC_TOOL_PROVIDED_WHEN_ITS_SETTING_IS_SET``); a tool that can only be
   called leaves every instance of the workflow running either way.

   It can be false while the parent holds: a host offering every tool on
   every project, each answering that it has nothing to give, runs the
   documents unchanged, while a model is offered tools that cannot help it.

.. feat_arch:: A tool offered where set is read by the project reader and offered by the runner
   :id: ARCH_TOOL_OFFERED_WHERE_SET
   :realises: FEAT_TOOL_OFFERED_WHERE_SET
   :uses: COMP_PROJECT_READER, COMP_RUNNER
   :statement: Agconflo shall allocate offering a tool only where its setting is set to the project reader and the runner.

   - The project reader reads the setting a tool's entry names under
     ``when``.
   - The runner refuses an instance a tool naming ``when`` performs, and
     drops each call to such a tool whose setting has no text, in the
     workflow and in each it invokes.

.. feat_req:: A script knows which tools its step offers in the run
   :id: FEAT_SCRIPT_READS_ITS_CALLS
   :derived_from: STKH_WORKFLOW_FITS_ITS_PROJECT
   :ears_pattern: event
   :verification_method: test
   :statement: When a script performs a step, Agconflo shall let it read the names of the node types that step's model may call in that run.

   The parent at the level of a script: a step's prompt names the tools it
   offers, and the same script offers a graph on one project and none on
   another (``DEC_SCRIPT_READS_ITS_CALLS``).

   It can be false while the parent holds: a host offering each tool only
   where its project has it, while the script's prompt names every tool
   the workflow declares, runs the documents unchanged and tells the model
   of tools it does not have.

.. feat_arch:: A script's calls are given by the script host from the calls the runner left
   :id: ARCH_SCRIPT_READS_ITS_CALLS
   :realises: FEAT_SCRIPT_READS_ITS_CALLS
   :uses: COMP_SCRIPT_HOST, COMP_RUNNER
   :statement: Agconflo shall allocate letting a script read its step's calls to the script host and the runner.

   - The runner leaves in each instance's calls the tools the run provides.
   - The script host gives the script those calls as ``host.calls``, the
     list it offers the model.

.. feat_req:: A tool's container engine keeps its data in the folder the grants name
   :id: FEAT_ENGINE_DATA_WHERE_GRANTED
   :derived_from: STKH_ENGINE_DATA_PLACED
   :ears_pattern: event
   :verification_method: test
   :statement: When a person's grants name a folder for a container engine's data, Agconflo shall keep the data of each engine it gives a tool in that folder, and leave none of it there once the engine is gone.

   The parent at the level of the grants, where the engine itself is given
   (``DEC_ENGINE_STORAGE_WHERE_GRANTED``).

   It can be false while the parent holds: a host that lets the person name the folder and
   leaves each engine's data in it keeps it where it was asked for, and fills it with what
   no run will read again.

.. feat_arch:: The folder for an engine's data is read by the grants reader and used and emptied by the sandbox
   :id: ARCH_ENGINE_STORAGE
   :realises: FEAT_ENGINE_DATA_WHERE_GRANTED
   :uses: COMP_GRANTS_READER, COMP_SANDBOX
   :statement: Agconflo shall allocate keeping an engine's data where the grants say to the grants reader and the sandbox.

   - The grants reader reads the folder, or refuses one that is not there.
   - The sandbox gives each engine a folder of its own in it and removes that with the
     engine, and before a run's engine is made what a killed one of that run left.

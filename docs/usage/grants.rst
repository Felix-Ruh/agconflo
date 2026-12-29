=====================
Writing a grants file
=====================

What a run's tools may do, said by the person running it in a file of its
own (``DEC_USAGE_IS_A_NEED_TYPE``). ``RULE_GRANT_NO_CHECKOUT`` says what to
grant.

.. usage:: A grants file says what a run's tools may reach
   :id: USE_GRANTS
   :written_in: grants
   :specified_by: CREQ_GRANTS_READS, CREQ_GRANTS_READS_IMAGES, CREQ_GRANTS_READS_TMP_LIMIT, CREQ_GRANTS_READS_TRUST, CREQ_GRANTS_READS_DOCKER, CREQ_GRANTS_REFUSES_TAGGED_IMAGE, CREQ_GRANTS_REFUSES_TAGGED_IMAGES, CREQ_GRANTS_REFUSES_BAD_FOLDER, CREQ_GRANTS_REFUSES_BAD_TRUST, CREQ_GRANTS_REFUSES_BAD_DOCKER, CREQ_COMMAND_READS_GRANTS, CREQ_PERFORMER_REFUSES_PATH, CREQ_SANDBOX_LOCKED_DOWN, CREQ_SANDBOX_TIME_LIMIT, CREQ_SANDBOX_OUTPUT_LIMIT, CREQ_SANDBOX_TMP_LIMIT, CREQ_SANDBOX_TRUSTS_GRANTED, CREQ_SANDBOX_ENGINE_BESIDE, CREQ_SANDBOX_ENGINE_LOADED, CREQ_GRANTS_READS_REACH, CREQ_GRANTS_REFUSES_BAD_REACH, CREQ_SANDBOX_STEPS_REACH_AS_GRANTED, CREQ_GRANTS_READS_SECRETS, CREQ_GRANTS_REFUSES_BAD_SECRET, CREQ_GRANTS_READS_SETTINGS, CREQ_GRANTS_REFUSES_BAD_SETTING
   :concerns: TOOL_DOCKER

   Given with ``--grants`` to every command, ``check`` included. A folder is
   mounted at ``/work/<name>``; a path a tool is given names the folder and a
   place in it, ``project/src/main.c``, and a command runs in ``/work``.
   ``trust`` names the certificates of a proxy that intercepts TLS.
   ``[secrets]`` names each secret a tool may be given and its file, kept
   outside any repository; the file must be one the caller can read, and is
   mounted read-only at ``/run/secrets/<name>`` in the containers of the
   tools naming it (``USE_MANIFEST_TOOLS``). ``[settings]`` gives a run
   what differs between the projects a workflow runs on, such as the
   command answering a query of a project's graph: each a name of lowercase
   letters, digits and ``_``, and a text, handed to the commands of the
   tools naming it as a variable of that name. A setting is no secret: it
   stands in the machine's list of processes while a step runs. ``network = true`` lets the
   tools that ask for it reach the network, and no other tool.
   ``proxy`` and ``hosts``, beside ``network = true`` only, say how a step
   reaches out where the machine's only way is a proxy, as in dsh.

   ``[docker]`` gives each container whose tools ask for one
   (``USE_MANIFEST_TOOLS``) a Docker engine of its own, which its steps reach
   through ``DOCKER_HOST``: it sees the folders and ``/tmp`` as the step
   does, has no network, and holds the images ``images`` names, loaded from
   the person's engine. ``runtime`` names what confines it;
   ``privileged = true`` instead is only for a Docker daemon that is itself
   confined, as dsh's is, and on any other gives the engine root on the
   machine. ``storage`` names a folder for its data, which each engine has a
   folder of its own in as long as it is there; without it the data is in a
   volume of the person's engine (``DEC_ENGINE_STORAGE_WHERE_GRANTED``).

   .. code-block:: toml

      image = "alpine@sha256:294b683cb724975bec92580e1e685676bd4b50bda910ddb8c51d4cabeaec77e6"
      images = ["python@sha256:cea0e6040540fb2b965b6e7fb5ffa00871e632eef63719f0ea54bca189ce14a6"]
      actions = ["read", "write", "run"]   # none unless named
      network = false                      # the default
      trust = "ca.pem"                     # from this file's directory
      # proxy = "http://172.30.47.2:3128"  # with network = true, if any
      # hosts = { "github.com" = "140.82.121.4" }

      [folders.project]                    # mounted at /work/project
      path = "../work"                     # from this file's directory
      writable = true                      # read-only unless true

      [secrets]                            # none unless named
      github = "../keys/app.pem"           # a file, from this file's directory

      [settings]                           # none unless named
      graph = 'cd project && tools/ubc query cypher --project docs "$1"'
      graph_files = "docs"                 # "" gives a setting no text

      [limits]                             # each optional
      seconds = 60                         # the time a command may run
      output = 16384                       # the bytes a step gives back
      tmp = 268435456                      # the bytes /tmp may hold

      [docker]                             # none unless given
      image = "docker@sha256:4dda1d83098d4c558ba4699e172b396c85b8c1f93e2f7bd8ad58ab266d902b34"
      runtime = "sysbox-runc"              # or privileged = true
      images = ["alpine@sha256:294b683cb724975bec92580e1e685676bd4b50bda910ddb8c51d4cabeaec77e6"]
      storage = "/mnt/spare/engines"       # a volume unless given

.. usage:: Every image a grants file names is pulled before a run
   :id: USE_GRANTS_IMAGES_PULLED
   :written_in: command
   :specified_by: CREQ_SANDBOX_IMAGE_READY, CREQ_SANDBOX_EACH_IMAGE_READY, CREQ_SANDBOX_DOCKER_READY, CREQ_RUNNER_REFUSES_UNGRANTED_IMAGE, CREQ_RUNNER_REFUSES_UNREADY_DOCKER
   :concerns: TOOL_DOCKER

   The engine never pulls an image, and a run whose image is absent is
   refused before it starts.

   .. code-block:: sh

      docker pull alpine@sha256:294b683cb724975bec92580e1e685676bd4b50bda910ddb8c51d4cabeaec77e6

=====================
Writing a grants file
=====================

What a run's tools may do, said by the person running it in a file of its
own (``DEC_USAGE_IS_A_NEED_TYPE``). ``RULE_GRANT_NO_CHECKOUT`` says what to
grant.

.. usage:: A grants file says what a run's tools may reach
   :id: USE_GRANTS
   :written_in: grants
   :specified_by: CREQ_GRANTS_READS, CREQ_GRANTS_READS_IMAGES, CREQ_GRANTS_READS_TMP_LIMIT, CREQ_GRANTS_READS_TRUST, CREQ_GRANTS_REFUSES_TAGGED_IMAGE, CREQ_GRANTS_REFUSES_TAGGED_IMAGES, CREQ_GRANTS_REFUSES_BAD_FOLDER, CREQ_GRANTS_REFUSES_BAD_TRUST, CREQ_COMMAND_READS_GRANTS, CREQ_PERFORMER_REFUSES_PATH, CREQ_SANDBOX_LOCKED_DOWN, CREQ_SANDBOX_TIME_LIMIT, CREQ_SANDBOX_OUTPUT_LIMIT, CREQ_SANDBOX_TMP_LIMIT, CREQ_SANDBOX_TRUSTS_GRANTED
   :concerns: TOOL_DOCKER

   Given with ``--grants`` to every command, ``check`` included. A folder is
   mounted at ``/work/<name>``; a path a tool is given names the folder and a
   place in it, ``project/src/main.c``, and a command runs in ``/work``.
   ``trust`` names the certificates of a proxy that intercepts TLS.

   .. code-block:: toml

      image = "alpine@sha256:294b683cb724975bec92580e1e685676bd4b50bda910ddb8c51d4cabeaec77e6"
      images = ["python@sha256:cea0e6040540fb2b965b6e7fb5ffa00871e632eef63719f0ea54bca189ce14a6"]
      actions = ["read", "write", "run"]   # none unless named
      network = false                      # the default
      trust = "ca.pem"                     # from this file's directory

      [folders.project]                    # mounted at /work/project
      path = "../work"                     # from this file's directory
      writable = true                      # read-only unless true

      [limits]                             # each optional
      seconds = 60                         # the time a command may run
      output = 16384                       # the bytes a step gives back
      tmp = 268435456                      # the bytes /tmp may hold

.. usage:: Every image a grants file names is pulled before a run
   :id: USE_GRANTS_IMAGES_PULLED
   :written_in: command
   :specified_by: CREQ_SANDBOX_IMAGE_READY, CREQ_SANDBOX_EACH_IMAGE_READY, CREQ_RUNNER_REFUSES_UNGRANTED_IMAGE
   :concerns: TOOL_DOCKER

   The engine never pulls an image, and a run whose image is absent is
   refused before it starts.

   .. code-block:: sh

      docker pull alpine@sha256:294b683cb724975bec92580e1e685676bd4b50bda910ddb8c51d4cabeaec77e6

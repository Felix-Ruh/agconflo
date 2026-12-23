==================
Writing a manifest
==================

How a workflow's documents, scripts, modules, tools and invoked workflows are
named to the runner (``DEC_USAGE_IS_A_NEED_TYPE``).

.. usage:: A manifest names a workflow's documents and scripts
   :id: USE_MANIFEST
   :written_in: manifest
   :specified_by: CREQ_PROJECT_READS_THE_MANIFEST, CREQ_PROJECT_REFUSES_MISSING_KEYS, CREQ_PROJECT_REFUSES_UNKNOWN_KEYS, CREQ_BEHAVIOURS_PERSON_OR_SCRIPT, CREQ_RUNNER_BUDGET_ONLY_UNPRICED, CREQ_RUNNER_REFUSES_UNBUDGETED

   Each path is relative to the manifest. A node type a person performs is
   listed under ``persons`` and has no script. ``budget`` holds a run only
   where the model mapping maps a role to a model without a price, and is
   needed then; a run whose models all have a price, or that has no
   mapping, is held to none (``USE_MODEL_MAPPING``).

   .. code-block:: toml

      workflow = "flow.toml"
      types = ["types.toml"]
      budget = 10                 # the most activations, where a model has no price
      persons = ["review"]

      [scripts]
      draft = "draft.lua"

.. usage:: A manifest limits what each activation of a script may do
   :id: USE_MANIFEST_LIMITS
   :written_in: manifest
   :specified_by: CREQ_HOST_INSTRUCTION_LIMIT, CREQ_HOST_MEMORY_LIMIT, CREQ_HOST_MODEL_CALL_LIMIT

   Each of the three is optional; left out, it is ten million instructions,
   64 MiB and one model call. ``model_calls`` counts the calls to models the
   mapping gives no price; a priced model is bounded by the mapping's
   ``spend`` instead, and one priced at nothing not at all
   (``USE_MODEL_MAPPING``).

   .. code-block:: toml

      [limits]
      instructions = 10000000
      memory = 67108864           # bytes
      model_calls = 30            # of models given no price

.. usage:: A manifest names the modules its scripts share
   :id: USE_MANIFEST_MODULES
   :written_in: manifest
   :specified_by: CREQ_PROJECT_READS_MODULES, CREQ_BEHAVIOURS_REFUSE_MODULE_FAULTS

   Under the name a script requires each by (``USE_SCRIPT_REQUIRE``).

   .. code-block:: toml

      [modules]
      help = "lib/help.lua"

.. usage:: A manifest names the node types that are tools
   :id: USE_MANIFEST_TOOLS
   :written_in: manifest
   :specified_by: CREQ_PROJECT_READS_TOOLS, CREQ_PROJECT_REFUSES_TOOL_FAULTS, CREQ_PROJECT_READS_TOOL_ENVIRONMENT, CREQ_PROJECT_REFUSES_ENVIRONMENT_FAULTS, CREQ_PERFORMER_PERFORMS_THE_ACTION, CREQ_PERFORMER_FAILURE_AS_TEXT, CREQ_SANDBOX_CONTAINER_PER_NAME, CREQ_RUNNER_STEPS_IN_THEIR_ENVIRONMENT, CREQ_PROJECT_READS_TOOL_FOLDERS, CREQ_PROJECT_REFUSES_FOLDER_FAULTS, CREQ_RUNNER_REFUSES_UNGRANTED_FOLDER, CREQ_SANDBOX_FOLDER_READ_ONLY, CREQ_RUNNER_REFUSES_UNGRANTED_COPY, CREQ_SANDBOX_FOLDER_COPY, CREQ_SANDBOX_COPY_FAILURE, CREQ_PROJECT_READS_TOOL_SECRETS_AND_NETWORK, CREQ_PROJECT_REFUSES_CONTAINER_DISAGREEING, CREQ_RUNNER_REFUSES_UNGRANTED_SECRET, CREQ_RUNNER_REFUSES_CALLED_SECRET, CREQ_RUNNER_HANDS_THE_TOOL_ITS_REACH, CREQ_SANDBOX_MOUNTS_NAMED_SECRETS, CREQ_SANDBOX_NETWORK_WHERE_ASKED, CREQ_PROJECT_READS_TOOL_ENGINE, CREQ_PROJECT_REFUSES_ENGINE_DIFFERING, CREQ_RUNNER_HANDS_THE_ENGINE_ASKED, CREQ_SANDBOX_ENGINE_BESIDE
   :concerns: TOOL_DOCKER

   Each value is an action: ``read`` takes the parameter ``path``,
   ``write`` takes ``path`` and ``text``, ``run`` takes ``command``, and the
   node type declares them. A tool may name its image, by digest, and its
   container, by name; one naming its own image names a container of its own.
   What the tools may reach is the grants file's (``USE_GRANTS``). Under
   ``folders`` a tool may name a granted folder ``"read-only"``, which it then
   cannot change whatever the grants allow, or ``"copy"``, a folder the grants
   make writable, which it then works on as a copy: made when the run first
   asks a step of its container, kept for that run's steps, seen by no other
   run and removed when the run ends, the folder itself unchanged. The tools
   of one container name the same, and the folder must be granted. The image
   of a tool naming a copy must hold ``cp``, which makes it. ``secrets``
   names granted secrets, each read at ``/run/secrets/<name>``; no model may
   be offered any tool of a container holding one, which ``agconflo check``
   refuses, while a step's script may call it (``USE_SCRIPT_CALL``). ``network = true`` asks for the network, given where the grants
   grant it, and ``docker = true`` for a Docker engine beside the tool's
   container, given where the grants give one (``USE_GRANTS``). The tools of
   one container name the same secrets and ask alike.

   .. code-block:: toml

      [tools]
      read_file = "read"
      write_file = "write"
      run_tests = { action = "run", image = "python@sha256:cea0e6040540fb2b965b6e7fb5ffa00871e632eef63719f0ea54bca189ce14a6", container = "py" }
      look = { action = "run", container = "reading", folders = { project = "read-only" } }
      try = { action = "run", container = "trying", folders = { project = "copy" } }
      push = { action = "run", container = "github", secrets = ["github"], network = true }
      gate = { action = "run", container = "gate", docker = true }

.. usage:: A manifest fixes the command a run tool runs
   :id: USE_MANIFEST_TOOL_COMMAND
   :written_in: manifest
   :specified_by: CREQ_PROJECT_READS_FIXED_COMMAND, CREQ_PROJECT_REFUSES_FIXED_COMMAND, CREQ_RUNNER_REFUSES_UNPASSED_PARAMETER, CREQ_PERFORMER_RUNS_FIXED_COMMAND, CREQ_SANDBOX_ARGUMENTS_APART, CREQ_PROJECT_READS_TOOL_SETTINGS, CREQ_RUNNER_REFUSES_UNPASSED_GLOBAL
   :concerns: TOOL_DOCKER

   A ``run`` tool given ``command`` runs that command and no other, by ``sh
   -c`` in ``/work``. It is handed the inputs of the parameters
   ``arguments`` names as ``$1``, ``$2`` and on, in that order, each an
   argument of its own and never shell; quote each as ``"$1"``. Every
   parameter of the node type is named there, and every global it reads, by
   its type's name (``USE_GLOBALS``); the node type needs no ``command``. A
   model offered the tool fills in the parameters and nothing else, and the
   step is answered as any run step is: the exit status, then what was
   printed. ``agconflo check`` names a parameter or a global left out.

   What differs between the projects a workflow runs on comes from the
   grants' settings (``USE_GRANTS``): ``settings`` names those a tool's
   command is handed, each as a variable of its name, and a setting holding
   a command runs as ``sh -c "$graph" graph "$1"``. A tool naming a setting
   under ``when`` is offered to a model only where the grants give that
   setting a text, and no instance may be performed by it.

   .. code-block:: toml

      [tools]
      search = { action = "run", command = 'cd project && rg -n -e "$1" -- "$2"', arguments = ["pattern", "folder"] }
      graph = { action = "run", command = 'sh -c "$graph" graph "$1"', arguments = ["query"], settings = ["graph"], when = "graph" }

.. usage:: A tool's step comes out by what its fixed command came to
   :id: USE_MANIFEST_TOOL_RESULT
   :written_in: manifest
   :specified_by: CREQ_PROJECT_READS_TOOL_RESULT, CREQ_PROJECT_REFUSES_TOOL_RESULT_FAULTS, CREQ_RUNNER_ENDS_A_TOOLS_STEP, CREQ_RUNNER_FAILS_A_TOOL_THAT_HAD_TO_SUCCEED, CREQ_RUNNER_GIVES_ONLY_WHAT_WAS_PRINTED, CREQ_RUNNER_FAILS_A_STEP_WITHOUT_AN_ANSWER, CREQ_RUNNER_ANSWERS_A_MODELS_CALL_AS_ANY, CREQ_RUNNER_REFUSES_TEXT_FOR_A_COMMAND, CREQ_PROJECT_READS_TOOL_LIST, CREQ_PROJECT_REFUSES_LIST_FAULTS, CREQ_RUNNER_GIVES_THE_ITEMS_PRINTED, CREQ_RUNNER_FAILS_A_LIST_NOT_WHOLE, CREQ_RUNNER_REFUSES_PARTS_OF_NO_LIST, CREQ_RUNNER_REFUSES_TEXT_FOR_A_LIST
   :concerns: TOOL_DOCKER

   A ``run`` tool with a ``command`` whose node type declares two endings
   ends its step at the first where the command exits 0 and at the second
   where it exits with any other status (``USE_NODE_ENDINGS``); the output is
   any run step's, the exit status and what was printed. A command that
   answers with more statuses turns them into two itself.

   ``must_succeed = true`` fails the step where the command exits with
   another status than 0, saying the status and the last 2000 characters it
   printed, which ``failed`` on the instance may keep (``USE_PASS_FAILURE``).
   Where it exits 0 the output is what it printed alone, standard output and
   standard error, with no status line.

   ``list = "\n"`` says that the command prints a list and what separates its
   items; the output is then that list, which a binding takes item by item
   with ``each = true`` (``USE_EACH``) and a script reads with ``:parts()``.
   It implies ``must_succeed``, so a search that exits 1 for nothing found
   says that this is no failure: ``rg -l -e "$1" || test $? = 1``. Items are
   read from standard output alone, exactly as printed; a separator, or else
   a line end, at the very end closes the last, and a piece of white space
   alone is none. A list cut at the grants' ``output`` limit fails the step.

   For all three, a command stopped at the grants' time limit, or never run
   for a NUL character it was handed, fails the step: it is no answer. A
   model calling such a tool is answered as by any run tool, with the exit
   status and what was printed, whatever it is. A step with endings or a list
   the container engine could not perform is resumed, not answered by hand.
   Refused: endings on any other tool or other than two; ``must_succeed`` or
   ``list`` beside them or without a ``command``; and ``each = true`` over a
   tool that prints no list.

   .. code-block:: toml

      # in the node types: [types.gate] required = {}, output = "note", endings = ["passed", "failed"]
      [tools]
      gate = { action = "run", command = "cd project && sh gate.sh" }
      push = { action = "run", command = 'cd project && git push origin "$1"', arguments = ["branch"], must_succeed = true }
      search = { action = "run", command = 'cd project && rg -l -e "$1" || test $? = 1', arguments = ["pattern"], list = "\n" }

.. usage:: A manifest names the node types other workflows perform
   :id: USE_MANIFEST_WORKFLOWS
   :written_in: manifest
   :specified_by: CREQ_PROJECT_READS_WORKFLOWS, CREQ_PROJECT_REFUSES_MISMATCHED_INVOCATION, CREQ_RUNNER_PERFORMS_INVOKED, CREQ_RUNNER_INVOKED_RECORD, CREQ_RUNNER_HANDS_ON_THE_BUDGET, CREQ_RUNNER_SETTLES_INVOKED_ENDING, CREQ_RUNNER_INVOKED_TOOLS, CREQ_PROJECT_HANDS_ON_GLOBALS, CREQ_PROJECT_REFUSES_MISMATCHED_GLOBALS, CREQ_PROJECT_READS_FILLS, CREQ_PROJECT_REFUSES_FILLS, CREQ_RUNNER_CARRIES_PARTS, CREQ_RUNNER_FAILS_A_STEP_WITHOUT_A_RECORD

   By the path of each workflow's manifest. Each parameter of the node type
   is named for the instance of the invoked workflow it fills, an instance
   with one parameter nothing binds, of the same type. Where it is not, a
   table takes the path's place, its ``fills`` saying of a parameter which it
   fills, as the instance, a dot and that one's parameter; several may fill
   parameters of one instance, and those left out go by their names. Every
   parameter the workflow leaves unbound is filled by one. The node type's
   output is of the type of that workflow's output. ``agconflo check`` names
   every mismatch. What the workflow is handed and what it gives back keep
   their parts, each of the type it had: a composition a script made outside is
   read inside by its ``:parts()``, a list handed in is taken part by part
   inside and one made inside part by part outside (``USE_EACH``). A step's failure read in place of its output
   (``USE_PASS_FAILURE``) is handed on as a text of the parameter's type, and
   comes back from a router's branch (``USE_ENDINGS``) as one of the output's.
   An invoked run is given what the invoking run has left of its budget, or its
   own manifest's when smaller, and no budget where the invoking run has none.
   A workflow may invoke itself, or one that invokes it. Where nothing in it
   and no budget ends that, the run ends with a failed step (exit status 5),
   saying how deep it went, once the next run's record cannot be kept: on
   Linux where its path has 4,096 bytes, some 185 runs deep for a step named
   ``second``. No ``failed`` keeps that failure as a result.

   A global the invoked workflow reads and does not supply itself is handed
   to it by the invoking run, at any depth and with nothing written for it
   (``USE_GLOBALS``). The node type may list it under ``globals`` and need
   not; one it lists that the workflow does not need is refused.

   .. code-block:: toml

      [workflows]
      check = "stages/check/manifest.toml"
      each_item = { manifest = "item/manifest.toml", fills = { item = "edit.item", approach = "edit.approach" } }

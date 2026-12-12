==================
Running a workflow
==================

The ``agconflo`` command's four subcommands, and what a script driving it
reads (``DEC_USAGE_IS_A_NEED_TYPE``).

.. usage:: A workflow is checked without running it
   :id: USE_COMMAND_CHECK
   :written_in: command
   :specified_by: CREQ_RUNNER_CHECKS, CREQ_RUNNER_CHECKS_TOOLS, CREQ_RUNNER_CHECKS_TOOL_ENVIRONMENT, CREQ_RUNNER_CHECKS_INVOKED

   .. code-block:: sh

      agconflo check manifest.toml --models models.toml --grants grants.toml

.. usage:: A run is started with a new record file and its arguments
   :id: USE_COMMAND_RUN
   :written_in: command
   :specified_by: CREQ_RUNNER_STARTS, CREQ_KEEPER_REFUSES_EXISTING, CREQ_RUNNER_ARGUMENTS_AS_TEXT, CREQ_RUNNER_REFUSES_UNKNOWN_ARGUMENT

   ``--arg`` gives an instance's parameter that nothing binds a text,
   ``--arg-file`` a file's text, each as instance, parameter, value.

   .. code-block:: sh

      agconflo run manifest.toml --record run.toml --models models.toml --grants grants.toml --arg claim text "the script exits 0" --arg-file about text task.txt

.. usage:: A step awaiting a person is answered by its instance
   :id: USE_COMMAND_ANSWER
   :written_in: command
   :specified_by: CREQ_RUNNER_ANSWERS, CREQ_COMMAND_READS_ROUTE, CREQ_COMMAND_NAMES_INVOKED_STEP, CREQ_KEEPER_ONE_HOLDER, CREQ_HOST_REFUSES_PERSON_ROUTE_NOT_A_BRANCH

   ``--instance`` as the step was printed, by its path inside an invoked
   workflow; ``--text`` or ``--text-file``; for a router's step ``--route``
   once for each instance of the branch and no text, ``--route ""`` for
   none. A tool step the engine could not perform is answered the same way.

   .. code-block:: sh

      agconflo answer manifest.toml --record run.toml --models models.toml --instance review --text "Approved."
      agconflo answer manifest.toml --record run.toml --models models.toml --instance router --route drafter
      agconflo answer manifest.toml --record run.toml --models models.toml --instance check/experiment --text-file found.txt

.. usage:: A run is resumed from its record file
   :id: USE_COMMAND_RESUME
   :written_in: command
   :specified_by: CREQ_RUNNER_RESUMES, CREQ_RUNNER_RESUMES_INVOKED, CREQ_RUNNER_ENGINE_FAILURE_STOPS, CREQ_COMMAND_TELLS_ENGINE_FAILURE

   Also after Docker was out of reach, to perform again the tool step the
   run stopped at.

   .. code-block:: sh

      agconflo resume manifest.toml --record run.toml --models models.toml --grants grants.toml

.. usage:: A script driving agconflo reads how a run stopped from its exit status
   :id: USE_EXIT_STATUS
   :written_in: command
   :specified_by: CREQ_COMMAND_EXIT_STATUS, CREQ_COMMAND_RESULT_ON_STDOUT, CREQ_COMMAND_FAILURE_ON_STDERR

   A result or an awaited step is all that goes to standard output; the
   statuses are ``DEC_EXIT_STATUS_PER_ENDING``'s.

   .. code-block:: sh

      agconflo resume manifest.toml --record run.toml --models models.toml > out.txt
      status=$?
      case $status in
        0) echo "completed: $(cat out.txt)" ;;
        3) echo "awaiting: $(cat out.txt)" ;;
        *) echo "stopped with $status" ;;
      esac

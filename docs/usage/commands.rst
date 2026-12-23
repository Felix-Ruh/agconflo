==================
Running a workflow
==================

The ``agconflo`` command's four subcommands, and what a script driving it
reads (``DEC_USAGE_IS_A_NEED_TYPE``).

.. usage:: A workflow is checked without running it
   :id: USE_COMMAND_CHECK
   :written_in: command
   :specified_by: CREQ_RUNNER_CHECKS, CREQ_RUNNER_CHECKS_TOOLS, CREQ_RUNNER_CHECKS_TOOL_ENVIRONMENT, CREQ_RUNNER_CHECKS_INVOKED, CREQ_COMMAND_PRINTS_STRUCTURE, CREQ_COMMAND_NAMES_NEEDED_GLOBALS, CREQ_COMMAND_PRINTS_GLOBALS

   Where nothing would refuse a run, a line on standard error names each
   global a run must be given and the instances reading it.

   ``--structure`` prints, where nothing would refuse a run, the structure
   it would follow as JSON on standard output: each instance with its
   kind, its node type's ``endings`` and ``globals``, its ``script``,
   ``label``, ``section``, ``default``, its ``calls`` and ``uses``, the
   instances it comes ``after``, each with the ``ending`` the order is kept
   on, and, for a tool, ``tool`` with its ``secrets``, ``network``,
   ``must_succeed`` and ``list``, each binding with its sources and the
   ``ending`` each takes, or ``argument`` for one of the workflow's, the
   texts it reads ``first`` and ``otherwise``,
   the ``rounds`` it takes its list in, the endings that list ``goes_on``
   at, the ``most`` parts taken of it and ``label``, each router's branches,
   each workflow's ``output`` or ``endings``, each with the ``branch`` and
   ``input`` it ends on, its sections, its ``modules`` and its ``globals``,
   each ``type`` with the ``instance`` supplying it or null, and each
   invoked workflow under the instance invoking it.

   .. code-block:: sh

      agconflo check manifest.toml --models models.toml --grants grants.toml
      agconflo check manifest.toml --models models.toml --grants grants.toml --structure > structure.json

.. usage:: A run is started with a new record file and its arguments
   :id: USE_COMMAND_RUN
   :written_in: command
   :specified_by: CREQ_RUNNER_STARTS, CREQ_KEEPER_REFUSES_EXISTING, CREQ_RUNNER_ARGUMENTS_AS_TEXT, CREQ_RUNNER_REFUSES_UNKNOWN_ARGUMENT, CREQ_RUNNER_TEXTS_A_LIST, CREQ_COMMAND_READS_GLOBALS

   ``--arg`` gives an instance's parameter that nothing binds a text,
   ``--arg-file`` a file's text, each as instance, parameter, value. Given
   once each, but for a parameter whose argument is taken part by part
   (``USE_EACH``): each text for that is one item, those of files after the
   others.
   ``--global`` and ``--global-file`` give a global no instance supplies
   (``USE_GLOBALS``), as type and value. A text beginning with ``-`` goes in
   a file.
   ``--answers-from-stdin`` answers its steps in the same process
   (``USE_COMMAND_ANSWERS_FROM_STDIN``).

   .. code-block:: sh

      agconflo run manifest.toml --record run.toml --models models.toml --grants grants.toml --arg claim text "the script exits 0" --arg-file about text task.txt
      agconflo run manifest.toml --record run.toml --arg start text "begin" --global house_style "Plain words." --global-file issue issue.txt

.. usage:: A step awaiting a person is answered by its instance
   :id: USE_COMMAND_ANSWER
   :written_in: command
   :specified_by: CREQ_RUNNER_ANSWERS, CREQ_COMMAND_READS_ROUTE, CREQ_COMMAND_NAMES_INVOKED_STEP, CREQ_KEEPER_ONE_HOLDER, CREQ_HOST_REFUSES_PERSON_ROUTE_NOT_A_BRANCH, CREQ_HOST_TAKES_PERSON_BRANCH, CREQ_RUNNER_TELLS_BRANCHES_NAMING_NONE

   ``--instance`` as the step was printed, by its path inside an invoked
   workflow; ``--text`` or ``--text-file``; for a router's step ``--route``
   once for each instance of the branch and no text, or once with the
   branch's name, ``--route ""`` for none. The step is printed with the
   names it may be answered with, ``routes to:`` its instances and then the
   branches naming none. A tool step the engine could not perform is
   answered the same way, but for one that ends by its command or prints a
   list (``USE_MANIFEST_TOOL_RESULT``).
   With ``--answers-from-stdin``, the steps after it are asked
   (``USE_COMMAND_ANSWERS_FROM_STDIN``).

   .. code-block:: sh

      agconflo answer manifest.toml --record run.toml --models models.toml --instance review --text "Approved."
      agconflo answer manifest.toml --record run.toml --models models.toml --instance router --route drafter
      agconflo answer manifest.toml --record run.toml --models models.toml --instance ask --route stop
      agconflo answer manifest.toml --record run.toml --models models.toml --instance check/experiment --text-file found.txt

.. usage:: A run asks for each step a person performs and takes the answer from standard input
   :id: USE_COMMAND_ANSWERS_FROM_STDIN
   :written_in: command
   :specified_by: CREQ_COMMAND_ANSWERS_FROM_STDIN, CREQ_COMMAND_READS_THE_ANSWER_TO_ITS_DOT, CREQ_COMMAND_ASKS_AGAIN_AFTER_A_REFUSAL, CREQ_COMMAND_HOLDS_THE_RUN_WHERE_INPUT_ENDS, CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL, CREQ_COMMAND_GOES_ON_WITHOUT_STANDARD_ERROR

   ``--answers-from-stdin`` on ``run``, ``resume`` or ``answer``. Each step
   is asked on standard error; its answer is the lines written to standard
   input up to one holding only ``.``, a line beginning with ``.`` written
   with one more, and a router's step takes one instance a line, or a
   branch's name (``USE_COMMAND_ANSWER``). The run
   goes on in the same process, its containers and copies kept for as long
   as the answer takes. Where standard input ends first, the run is held
   as without the flag. Answers may be written without reading the questions.
   Ctrl-C, or SIGTERM or SIGHUP, while it asks removes the run's containers and
   leaves it held for ``agconflo answer``; Windows has no SIGHUP, and a console
   closed there leaves the containers to the next command on the record. A named
   pipe lets later commands answer it.

   .. code-block:: sh

      agconflo run manifest.toml --record run.toml --models models.toml --arg claim text "the script exits 0" --answers-from-stdin
      printf 'Approved.\n.\n' | agconflo resume manifest.toml --record run.toml --models models.toml --answers-from-stdin
      mkfifo answers
      agconflo run manifest.toml --record run.toml --answers-from-stdin < answers > out.txt &
      exec 3> answers
      printf 'Approved.\n.\n' >&3

.. usage:: A run is resumed from its record file
   :id: USE_COMMAND_RESUME
   :written_in: command
   :specified_by: CREQ_RUNNER_RESUMES, CREQ_RUNNER_RESUMES_INVOKED, CREQ_RUNNER_ENGINE_FAILURE_STOPS, CREQ_COMMAND_TELLS_ENGINE_FAILURE, CREQ_COMMAND_RESUMES_ANEW, CREQ_RUNNER_BEGINS_ANEW

   Also after Docker was out of reach, to perform again the tool step the
   run stopped at.

   A step that failed is answered from the record first, so one that failed on
   all its model's answers fails so again. With ``--anew`` such a step is then
   begun anew and its model asked again: once for each resume, in whichever
   invoked run it is, what the answers let go cost staying counted, and what
   the step's tools have changed staying changed. A step that failed for a
   server that was not there keeps its answers and goes on, with ``--anew`` or
   without.

   .. code-block:: sh

      agconflo resume manifest.toml --record run.toml --models models.toml --grants grants.toml
      agconflo resume manifest.toml --record run.toml --models models.toml --grants grants.toml --anew

.. usage:: A script driving agconflo reads how a run stopped from its exit status
   :id: USE_EXIT_STATUS
   :written_in: command
   :specified_by: CREQ_COMMAND_EXIT_STATUS, CREQ_COMMAND_RESULT_ON_STDOUT, CREQ_COMMAND_FAILURE_ON_STDERR, CREQ_COMMAND_TELLS_WHERE_IT_PAUSED, CREQ_COMMAND_GOES_ON_WITHOUT_STANDARD_ERROR

   A result or an awaited step is all that goes to standard output; the
   statuses are ``DEC_EXIT_STATUS_PER_ENDING``'s, and 9 for a run that was
   paused (``USE_COMMAND_PAUSE``). Both are the same where nobody reads
   standard error any more, or its disk is full: a script may keep the
   beginning of what is said, as ``2> >(head -c 10000 > said.txt)`` does in
   bash.

   .. code-block:: sh

      agconflo resume manifest.toml --record run.toml --models models.toml > out.txt
      status=$?
      case $status in
        0) echo "completed: $(cat out.txt)" ;;
        3) echo "awaiting: $(cat out.txt)" ;;
        9) echo "paused" ;;
        *) echo "stopped with $status" ;;
      esac

.. usage:: A run is paused between two steps
   :id: USE_COMMAND_PAUSE
   :written_in: command
   :specified_by: CREQ_COMMAND_ASKS_A_RUN_TO_PAUSE, CREQ_COMMAND_TELLS_WHERE_IT_PAUSED, CREQ_RUNNER_PAUSES_BETWEEN_STEPS

   Given the record of a run in progress, from any terminal. The run finishes
   the step it performs, which may take minutes, begins no other, says which
   step it goes on with, and exits with status 9; ``agconflo resume`` goes on
   from there.

   .. code-block:: sh

      agconflo pause run.toml
      agconflo resume manifest.toml --record run.toml --models models.toml

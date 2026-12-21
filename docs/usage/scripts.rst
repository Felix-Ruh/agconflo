================
Writing a script
================

How a node type's Lua script reads its inputs, calls a model and gives its
output (``DEC_USAGE_IS_A_NEED_TYPE``).

.. usage:: A script reads its inputs and returns one context
   :id: USE_SCRIPT
   :written_in: script
   :specified_by: CREQ_HOST_RUNS_THE_SCRIPT, CREQ_HOST_ONE_CONTEXT, CREQ_HOST_NOTHING_OUTSIDE, CREQ_VALUE_RENDER_JOINED

   It is handed its inputs by parameter, each global its node type reads by
   its type's name (``USE_GLOBALS``), and the host functions.
   ``host.output`` is the type its output is declared as, ``host.text``
   makes a context of a text, ``host.compose`` one of contexts, and
   ``:render()`` reads one as text.

   .. code-block:: lua

      local given, host = ...
      local claim = given.claim:render()
      local rules = given.rules:render()
      return host.text(host.output, "CLAIM " .. claim .. "\nRULES " .. rules)

.. usage:: A script requires a module by its name
   :id: USE_SCRIPT_REQUIRE
   :written_in: script
   :specified_by: CREQ_HOST_REQUIRE_RUNS_MODULE, CREQ_HOST_REQUIRE_UNSUPPLIED, CREQ_HOST_REQUIRE_WHILE_RUNNING

   A module is given nothing but its name, so a helper needing the host
   functions is handed ``host`` by the script.

   .. code-block:: lua

      local given, host = ...
      local help = require('help')
      return help.answer(host, given.claim)

.. usage:: A script asks a model by its role
   :id: USE_SCRIPT_COMPLETE
   :written_in: script
   :specified_by: CREQ_ROSTER_ROLE_TO_MODEL, CREQ_HOST_PROMPT_IS_A_CONTEXT, CREQ_HOST_MODEL_ANSWER, CREQ_HOST_MODEL_CALL_LIMIT

   The prompt is a context, and the answer one of the type the script
   names, or of ``host.output`` when it names none; a router's script names
   it. ``RULE_PROMPT_SHARED_PART_FIRST`` says how to order a prompt.

   .. code-block:: lua

      local given, host = ...
      local prompt = host.text(host.output, "Name one thing this change could break.\n\n" .. given.diff:render())
      return host.complete('reviewing', prompt)

.. usage:: A script asks a decisions model to choose
   :id: USE_SCRIPT_DECIDE
   :written_in: script
   :specified_by: CREQ_HOST_GIVES_CHOICE, CREQ_HOST_REFUSES_BAD_QUESTIONS, CREQ_HOST_REFUSES_CHOICE_WITH_CALLS, CREQ_ROSTER_REFUSES_BAD_ANSWER

   Questions by name, each with its instructions and two options or more;
   back come the answer as a context of the type named and each question's
   ``choice`` and ``confidence``. Only an instance declaring no calls asks.

   .. code-block:: lua

      local given, host = ...
      local answer, chosen = host.decide('routing', given.review, {
        verdict = { instructions = "Is the draft ready?", options = { accept = "ready", revise = "not yet" } },
      }, 'verdict')
      if chosen.verdict.choice == 'accept' then host.route({ 'finisher' }) else host.route({ 'drafter' }) end

.. usage:: A router's script names where its run goes
   :id: USE_SCRIPT_ROUTE
   :written_in: script
   :specified_by: CREQ_HOST_ROUTE_NAMED, CREQ_HOST_REFUSES_ROUTE, CREQ_RUN_REFUSES_BAD_ROUTE, CREQ_HOST_ROUTE_BY_BRANCH, CREQ_RUN_TAKES_A_BRANCH_BY_NAME

   Once, with the instances of one branch in any order, or none, in a table;
   or with a string, the branch's name, which tells apart two branches naming
   no instance (``USE_ENDINGS``). The script returns nothing.

   .. code-block:: lua

      local given, host = ...
      if given.verdict:render() == 'give up' then host.route('stop') else host.route({ 'drafter' }) end

.. usage:: A script reads a command's exit status apart from its output
   :id: USE_SCRIPT_EXIT_STATUS
   :written_in: script
   :specified_by: CREQ_PERFORMER_GIVES_STATUS_APART, CREQ_VALUE_PARTS_BY_REFERENCE

   A ``run`` tool step's output has two parts: its status line, whose second
   part is the exit status, and what the command printed. It renders as the
   line ``exit status N`` and then the output. A step whose command did not
   run, or one a person answered, has no parts, nor has one whose command had
   to succeed: that is what it printed (``USE_MANIFEST_TOOL_RESULT``).

   .. code-block:: lua

      local given, host = ...
      local line, printed = table.unpack(given.ran:parts())
      if not printed then return host.text(host.output, 'did not run') end
      local status = tonumber(line:parts()[2]:render())
      return host.text(host.output, status == 0 and 'passed' or printed:render())

.. usage:: A script calls a node type its instance names
   :id: USE_SCRIPT_CALL
   :written_in: script
   :specified_by: CREQ_HOST_PERFORMS_SCRIPT_CALLS, CREQ_HOST_REFUSES_SCRIPT_CALL, CREQ_HOST_SCRIPT_CALL_FROM_RECORD, CREQ_HOST_LISTS_ITS_USES, CREQ_RUNNER_SETTLES_A_SCRIPTS_CALL_AS_A_STEP, CREQ_RUNNER_DROPS_UNPROVIDED_USES, CREQ_PROJECT_REFUSES_PERSON_USED

   ``host.call`` performs a node type the instance lists under ``uses``
   (``USE_WORKFLOW``), a tool's, a workflow's or a script's, each parameter
   given a context, or a text made into one, and gives back its output; where
   the node type declares endings, the ending reached after it. As often as
   the script likes, before and after asking a model, in a router's script
   too. Each call is a step of the run: recorded, counted against its budget,
   and not made again on a resume, for which the script has to make the same
   calls again. One that fails fails the step (``USE_MANIFEST_TOOL_RESULT``).
   No model is offered these node types, so a tool among them may hold a
   secret; one listed under ``calls`` too is a model's. ``host.uses`` lists
   them, without a tool whose ``when`` this run's grants leave empty. The
   script of a node type called calls none itself. Refused: a person's node
   type or a router's under ``uses``, and in the script a node type not
   there or a parameter missing, unknown or given something else.

   .. code-block:: lua

      -- in the workflow: uses = ["search", "gate", "commit"]
      local given, host = ...
      for _, file in ipairs(host.call("search", { pattern = given.word }):parts()) do
        local said, how = host.call("gate", { file = file })
        if how == "failed" then return host.text(host.output, said:render()) end
      end
      return host.call("commit", { message = "Mend " .. given.word:render() })

.. usage:: A script reads the tools its step offers
   :id: USE_SCRIPT_CALLS
   :written_in: script
   :specified_by: CREQ_HOST_LISTS_ITS_CALLS, CREQ_RUNNER_DROPS_UNPROVIDED_CALLS

   ``host.calls`` lists the node types the step's model may call in this
   run, each once in the order its instance declares them: without a tool
   offered only where a setting is set that this run's grants leave empty
   (``USE_MANIFEST_TOOL_COMMAND``), and empty for a step declaring none.

   .. code-block:: lua

      local given, host = ...
      local offered = table.concat(host.calls, ', ')
      local prompt = host.text(host.output, "You may call: " .. offered .. "\n\n" .. given.task:render())
      return host.complete('looking', prompt)

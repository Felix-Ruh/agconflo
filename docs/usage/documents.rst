==============================================
Writing a workflow and its node type documents
==============================================

How a workflow's graph and its node types are written, as TOML documents a
manifest names (``DEC_USAGE_IS_A_NEED_TYPE``).

.. usage:: A node type declares its parameters and its output
   :id: USE_NODE_TYPE
   :written_in: types
   :specified_by: CREQ_READER_TYPES, CREQ_CATALOGUE_DECLARED_ONCE

   A node type a model may call carries a ``description``, which the model
   is shown.

   .. code-block:: toml

      [types.expect]
      required = { claim = "note", command = "note" }
      output = "note"

      [types.sh]
      description = "Run one shell command with `sh -c` in the folder /work."
      required = { command = "note" }
      output = "note"

.. usage:: A workflow names its instances, their bindings and its output
   :id: USE_WORKFLOW
   :written_in: workflow
   :specified_by: CREQ_READER_WORKFLOW, CREQ_VALIDATOR_BINDING_RESOLVES, CREQ_RUN_COMPLETES, CREQ_READER_CALLS, CREQ_READER_READS_USES, CREQ_VALIDATOR_USE_RESOLVES

   A binding names, for each parameter, the instance whose output it reads;
   an instance with a parameter nothing binds takes it as an argument of the
   run. ``calls`` names the node types an instance's model may call, ``uses``
   those its script calls itself (``USE_SCRIPT_CALL``).

   .. code-block:: toml

      name = "check"
      output = "result"

      [instances.claim]
      node_type = "given"

      [instances.experiment]
      node_type = "experiment"
      calls = ["sh"]
      bindings = { claim = "claim" }

.. usage:: A workflow names the ways it ends in place of its one output
   :id: USE_ENDINGS
   :written_in: workflow
   :specified_by: CREQ_READER_READS_ENDINGS, CREQ_VALIDATOR_ENDINGS_RESOLVE, CREQ_RUN_ENDS_AT_AN_ENDING, CREQ_RECORD_NAMES_THE_ENDING, CREQ_COMMAND_TELLS_THE_ENDING, CREQ_READER_READS_ENDING_BRANCH, CREQ_VALIDATOR_ENDING_BRANCH_FITS, CREQ_VALIDATOR_BRANCH_NAMES_APART, CREQ_RUN_ENDS_ON_A_BRANCH, CREQ_READER_READS_ENDING_INPUT, CREQ_VALIDATOR_ENDING_INPUT_FITS, CREQ_RUN_ENDS_WITH_AN_INPUT

   ``endings`` keys each ending's name to the instance whose output ends a
   run there, or to a table of ``from``, ``ending``, ``input`` and ``label``,
   where ``ending`` passes on one that instance reaches (``USE_NODE_ENDINGS``)
   and ``input`` ends the run with what the instance was given for it in place
   of its output, ``proven = { from = "judge", ending = "yes", input = "case"
   }``; a
   workflow names them or ``output``, not both. A run ends at the first
   ending made: its output alone on standard output, ``the run ended at
   <name>`` on standard error, exit status 0, and ``ending = "<name>"`` at
   the top of its record, where a script reads it. Refused: an ending naming
   no instance, a router alone, or what another ending names.

   .. code-block:: toml

      name = "fix"
      endings = { committed = "push", not_shown = { from = "report", label = "MARK_STOP_ENDS_3" } }

   A run ends on a router's branch where the table holds ``branch`` and
   ``input`` beside ``from``: once the router takes that branch, with the
   context it was given for that input. The branch names no instance, and
   is taken by its name, by a script (``USE_SCRIPT_ROUTE``), a person
   (``USE_COMMAND_ANSWER``) or the router's ``default``. Refused: a branch
   naming instances, one or an input the router does not declare, and a
   branch naming none called as an instance another of its branches names.

   .. code-block:: toml

      name = "gate"
      endings = { passed = "report", stopped = { from = "ask", branch = "stop", input = "failed" } }

      [instances.ask]
      node_type = "ask"
      bindings = { failed = "checks" }
      branches = { stop = [], again = ["checks"], go_on = ["report"] }
      default = "stop"

.. usage:: A node type names the ways its step ends, and a binding takes one
   :id: USE_NODE_ENDINGS
   :written_in: workflow
   :specified_by: CREQ_READER_READS_NODE_ENDINGS, CREQ_VALIDATOR_NODE_ENDINGS_TAKEN, CREQ_SCHEDULER_GIVES_THE_ENDING_TAKEN, CREQ_SCHEDULER_PART_ENDING_ELSEWHERE, CREQ_RUN_TAKES_THE_ENDING_REACHED, CREQ_HOST_TAKES_THE_ENDING_RETURNED, CREQ_RUNNER_PASSES_THE_INVOKED_ENDING, CREQ_PROJECT_REFUSES_PERSON_ENDINGS

   ``endings = ["fixed", "code_wrong"]`` beside ``output`` in a node type
   names the ways a step of it ends, one reached with each output: its
   script returns the ending's name after its output, ``return
   host.text(host.output, verdict), "code_wrong"``; a node type invoking a
   workflow declares that workflow's endings, and its step reaches the one
   the run ended at; a tool's step reaches one of two by its command's exit
   status (``USE_MANIFEST_TOOL_RESULT``); a person's step has none. A binding
   of its output names the ending it takes, ``{ from, ending }``, in its
   table or in ``either``, and so does a workflow's ending passing it on; one
   of its input may name one or none (``USE_ROUTED_INPUT``).
   Taken part by part, a part ending at another than the first ending stops
   the list: no later part runs, nothing is gathered, and that part's output
   goes to that ending's readers; a list goes on past the endings its binding
   names (``USE_GOES_ON``). A step with endings is a fork of them: a
   loop through it goes round on the ending leading back, and takes no
   ``rounds`` (``USE_ROUNDS``) but where its list goes on at every ending.
   Refused: a binding of its output naming no ending, an ending
   not declared, an ending nothing takes, an instance with endings as the
   output, endings on a router's type, ``failed`` beside endings, and
   ``ending`` beside a router's ``input``.

   .. code-block:: toml

      name = "tests"
      endings = { passed = "next", code_wrong = { from = "judge", ending = "code_wrong" } }

      [instances.judge]
      node_type = "judge"
      bindings = { test = { from = "failed", each = true } }

      [instances.next]
      node_type = "next"
      bindings = { tests = { from = "judge", ending = "fixed" } }

.. usage:: An instance and a binding are labelled with what they were built from
   :id: USE_LABEL
   :written_in: workflow
   :specified_by: CREQ_READER_READS_LABEL, CREQ_WRITER_WRITES_LABEL

   ``label`` on an instance, or in a binding's table, is any text; the
   engine keeps and prints it (``USE_COMMAND_CHECK``) and runs by nothing it
   says. A binding written as a name is labelled in its table form, ``from``
   and ``label``.

   .. code-block:: toml

      [instances.experiment]
      node_type = "experiment"
      label = "STEP_EXPERIMENT"
      bindings = { claim = { from = "claim", label = "FLOW_CLAIM_TO_EXPERIMENT" } }

.. usage:: A workflow's instances are grouped into sections
   :id: USE_SECTIONS
   :written_in: workflow
   :specified_by: CREQ_READER_READS_SECTIONS, CREQ_SECTIONS_DEFECTS_NAMED, CREQ_RUNNER_CHECKS_SECTIONS

   Each section under ``sections`` takes an optional ``title``, ``within``
   naming the section holding it, and ``label``; an instance names its own
   with ``section``. A run follows the bindings alone; ``agconflo check``
   refuses a section named that is not declared, sections within one
   another in a circle, and a section holding nothing.

   .. code-block:: toml

      [sections.plan]
      title = "2 · Plan"

      [sections.each_decision]
      within = "plan"

      [instances.decide]
      node_type = "decide"
      section = "each_decision"

.. usage:: A person's router names the branch a run nobody answers takes
   :id: USE_DEFAULT
   :written_in: workflow
   :specified_by: CREQ_READER_READS_DEFAULT, CREQ_RUNNER_TAKES_THE_DEFAULT, CREQ_RUNNER_CHECKS_DEFAULTS, CREQ_RUNNER_TAKES_A_DEFAULT_BY_NAME

   ``default`` on the instance of a router a person performs names one of
   its branches. A run started, resumed or answered without
   ``--answers-from-stdin`` takes it there, says so on standard error, and
   goes on; a run with the flag asks as any person's step
   (``USE_COMMAND_ANSWERS_FROM_STDIN``).

   .. code-block:: toml

      [instances.ask_gate_fails]
      node_type = "ask"
      bindings = { failed = "baseline" }
      branches = { again = ["baseline"], stop = [] }
      default = "stop"

.. usage:: An instance names the instances it comes after
   :id: USE_AFTER
   :written_in: workflow
   :specified_by: CREQ_READER_READS_AFTER, CREQ_SCHEDULER_WAITS_FOR_ORDERS, CREQ_READER_READS_ORDER_ENDING, CREQ_VALIDATOR_ORDER_ENDING_DECLARED, CREQ_SCHEDULER_KEEPS_ORDERS_AT_ENDINGS

   ``after`` on an instance lists instances it comes after, each a name, or
   a table of ``from`` and any ``ending`` and ``label`` (``USE_LABEL``). The
   instance runs on a pass once each has made the pass paired with it, as a
   binding of its output would wait, and is given nothing of theirs; after a
   router, it runs where a route names it, and the router's branch names it.
   With ``ending``, one the named instance's node type declares
   (``USE_NODE_ENDINGS``), it runs where that instance reached that ending
   and nowhere else; without, however it ended.

   .. code-block:: toml

      [instances.repro]
      node_type = "repro"
      bindings = { claim = "understand" }
      after = ["baseline", { from = "candidates", label = "FLOW_CANDIDATES_TO_REPRO" }]

      [instances.review]
      node_type = "review"
      after = [{ from = "tests", ending = "none_failed" }]

.. usage:: A router's node type declares that it routes and no output
   :id: USE_ROUTER_TYPE
   :written_in: types
   :specified_by: CREQ_READER_READS_ROUTES, CREQ_READER_ROUTER_DECLARES_NO_OUTPUT

   .. code-block:: toml

      [types.route]
      required = { draft = "note", review = "note" }
      routes = true                # and no output

.. usage:: A router's instance declares its branches
   :id: USE_ROUTER_BRANCHES
   :written_in: workflow
   :specified_by: CREQ_READER_READS_BRANCHES, CREQ_VALIDATOR_BRANCHES, CREQ_RUN_REFUSES_UNDECLARED_BRANCH

   Each branch names the instances a route taking it goes on to; every
   instance an edge out of the router enters is in one branch. One may name
   none: the run goes nowhere from there, or ends (``USE_ENDINGS``).

   .. code-block:: toml

      [instances.router]
      node_type = "route"
      bindings = { draft = "drafter", review = "reviewer" }
      branches = { again = ["drafter"], done = ["finisher"] }

.. usage:: An instance reads what another was given
   :id: USE_ROUTED_INPUT
   :written_in: workflow
   :specified_by: CREQ_READER_READS_ROUTED_INPUT, CREQ_VALIDATOR_ROUTED_INPUT, CREQ_VALIDATOR_ROUTER_GIVES_ONLY_INPUTS, CREQ_RUN_WALKS_ROUTED, CREQ_SCHEDULER_GIVES_AN_INPUT, CREQ_SCHEDULER_GIVES_THE_WHOLE_LIST, CREQ_VALIDATOR_INPUT_NOT_IN_ROUNDS

   ``input`` beside ``from`` names a parameter of that instance and gives what
   it was given for it, made by the node that made it. After a router it is all
   there is to read; of any other step it is read once the step has run, on the
   passes its output is, and by whichever step reads it, handed on again. With
   ``ending`` it is read where the step ended there, without however it ended.
   It stands beside ``first`` and ``otherwise`` and in ``either`` as an output
   does.

   Of an input the step takes part by part it is the whole list, whatever
   ending is named. Refused: an input its node type does not declare, a global
   it reads among them; one it takes in ``rounds``, whose results are of every
   round (``USE_ROUNDS``); and ``each`` beside ``input``, where the list is
   bound from the node making it.

   .. code-block:: toml

      [instances.finisher]
      node_type = "finish"
      bindings = { draft = { from = "router", input = "draft" } }

      [instances.review]
      node_type = "review"
      bindings = { change = "edit", item = { from = "edit", input = "item" }, why = { from = "tests", input = "why", ending = "failed" } }

.. usage:: An instance after alternative branches reads whichever ran
   :id: USE_EITHER_INPUT
   :written_in: workflow
   :specified_by: CREQ_READER_READS_EITHER, CREQ_SCHEDULER_GIVES_WHICHEVER, CREQ_VALIDATOR_REPORTS_SHARED_SOURCES

   ``either`` lists a source on each branch, each written as a binding naming
   it alone would be: a name, or a table of ``from`` and an ``input``, an
   ``ending`` or both. On each pass one of
   them is made the instance is given that one, and on any other it does not
   run. They may be the exits of several forks, or of loops after one
   another. Refused: two that could be made on one pass, sources under no
   router in common, and a branch beneath it that makes none of them and
   leads to no end of the workflow, which is most often one forgotten. Beside
   ``either`` stands no key but ``first`` (``USE_LOOP_FIRST``), ``otherwise``
   (``USE_OTHERWISE``) and ``label``.

   .. code-block:: toml

      [instances.checker]
      node_type = "check"
      bindings = { change = { from = "router", input = "change" } }

      [instances.record]
      node_type = "record"
      bindings = { outcome = { either = ["checker", { from = "router", input = "change" }] } }

      [instances.what_went_wrong]
      node_type = "diagnose"
      bindings = { shown = { either = [{ from = "tests", input = "log" }, { from = "review", input = "notes" }] } }

.. usage:: A binding going back round a loop declares its first context
   :id: USE_LOOP_FIRST
   :written_in: workflow
   :specified_by: CREQ_READER_READS_FIRST, CREQ_SCHEDULER_GIVES_FIRST, CREQ_VALIDATOR_CYCLE_STARTED, CREQ_RUN_HOLDS_DECLARED_FIRST, CREQ_SCHEDULER_GIVES_ONE_PASS, CREQ_SCHEDULER_READS_ENDED_LOOP, CREQ_VALIDATOR_REPORTS_UNPAIRED

   An edge going back repeats part of a workflow. ``first`` beside ``from``
   is the text read on the first pass, of the parameter's type; ``--arg``
   gives no parameter a binding holds. A loop gone back to from several forks
   has ``first`` beside ``either`` (``USE_EITHER_INPUT``), each later pass
   reading what the way taken made. A loop no router ends is stopped by
   the budget, or by its rounds (``USE_ROUNDS``). A loop may be entered from
   another's exit: each of its passes, and any step after it, reads what the
   earlier loop made on its last pass. Refused: a loop inside another, which
   is a workflow of its own invoked as a node (``USE_MANIFEST_WORKFLOWS``),
   and a step whose inputs no one run or pass makes together.

   .. code-block:: toml

      [instances.drafter]
      node_type = "draft"
      bindings = { brief = "brief", previous = { from = "router", input = "draft", first = { text = "" } } }

      [instances.builder]             # entered once the draft is approved, gone back to by two routers of its own
      node_type = "build"
      bindings = { draft = { from = "router", input = "draft" }, log = { either = [{ from = "built", input = "log" }, { from = "reviewed", input = "notes" }], first = { text = "" } } }

.. usage:: A binding says what is read where the way taken makes nothing for it
   :id: USE_OTHERWISE
   :written_in: workflow
   :specified_by: CREQ_READER_READS_OTHERWISE, CREQ_SCHEDULER_GIVES_OTHERWISE, CREQ_VALIDATOR_OTHERWISE_FITS, CREQ_RUN_HOLDS_OTHERWISE

   ``otherwise`` beside ``from`` or ``either`` is a text in the form of
   ``first`` (``USE_LOOP_FIRST``). The instance runs on the passes its other
   bindings give it: on one whose routes make the source it waits for it, on
   any other it reads the text, and never the context of another pass. So a
   step gone back to in two ways reads on each what that way made. Refused:
   a source made on a way back whose branch does not name the step, where it
   would go unread, one never made on the step's passes, and ``otherwise``
   beside ``each`` or ``failure``.

   .. code-block:: toml

      [instances.edit]                # again = ["edit"], ask = ["hint", "edit"] on the router "built"
      node_type = "edit"
      bindings = { history = { from = "built", input = "history", first = { text = "" } }, hint = { from = "hint", first = { text = "" }, otherwise = { text = "" } } }

.. usage:: An instance runs once for each part of what a binding carries
   :id: USE_EACH
   :written_in: workflow
   :specified_by: CREQ_READER_READS_EACH, CREQ_VALIDATOR_EACH_ONCE, CREQ_VALIDATOR_EACH_OF_AN_OUTPUT, CREQ_SCHEDULER_GIVES_EACH_PART, CREQ_RUN_GATHERS, CREQ_RUN_REFUSES_NOT_A_LIST, CREQ_READER_READS_ARGUMENT, CREQ_SCHEDULER_GIVES_ARGUMENT_PARTS, CREQ_RUN_REFUSES_ARGUMENT_NOT_A_LIST, CREQ_RUNNER_FAILS_A_STEP_HANDING_NO_LIST

   ``each = true`` beside ``from`` runs the instance once for each part of
   that node's output, each run given one part for the parameter; whatever
   reads the instance is given their outputs composed in the parts' order. The
   list is a composition its maker's script returns, ``host.compose(type,
   parts, separator)``, its parts of the parameter's type, or one the workflow
   its maker invokes ends with, or what a tool prints
   (``USE_MANIFEST_TOOL_RESULT``); a list with no part runs nothing. A run once
   for each item that has a router or a loop inside is a workflow the node type
   names (``USE_MANIFEST_WORKFLOWS``).

   .. code-block:: toml

      [instances.split]
      node_type = "split"

      [instances.check]
      node_type = "check"
      bindings = { claim = { from = "split", each = true }, about = "task" }

   ``argument = true`` in the place of ``from`` goes through a list the
   workflow is given: the parameter is one nothing binds, filled by the step
   invoking the workflow, or by ``--arg`` once for each item
   (``USE_COMMAND_RUN``). A step handing in a text for it, or a list with a
   part of another type, fails, and nothing of its workflow is run. Without ``each`` it
   says in words, and with a ``label``, what a parameter no binding names is.

   .. code-block:: toml

      [instances.alternative]
      node_type = "alternative"
      bindings = { one = { argument = true, each = true }, about = "task" }

   ``failed`` beside ``each = true`` keeps an item whose run fails as that
   item's result, and the runs go on: in the item's place stands a text of the
   type ``failed`` names, saying the failure, which a script reading the list
   tells apart by ``part:type()``. A failure of the whole run - its spending
   limit, a resume that no longer matches its record - still ends it, and so
   does any failure where ``failed`` is not written. The type is not the one
   the node gives back, and a list holding failures is read whole, not taken
   part by part again.

   .. code-block:: toml

      [instances.check]
      node_type = "check"
      bindings = { claim = { from = "split", each = true, failed = "unchecked" }, about = "task" }

.. usage:: A list is taken no further than its first parts
   :id: USE_MOST
   :written_in: workflow
   :specified_by: CREQ_READER_READS_MOST, CREQ_SCHEDULER_TAKES_NO_FURTHER, CREQ_RECORD_HOLDS_LISTS_TAKEN_SHORT, CREQ_COMMAND_TELLS_LISTS_TAKEN_SHORT

   ``most = N`` beside ``each = true`` takes the first N parts of the list and
   leaves the rest; the step making the list decides its order. Where any were
   left, the run says so on standard error each time it stops, a list inside
   an invoked workflow by its path, and in its record, ``short = { taken =
   "3", of = "5" }`` beside the gathering. Refused: ``most`` without ``each``,
   below 1 and beside ``rounds``.

   .. code-block:: toml

      [instances.file_issue]
      node_type = "file_issue"
      bindings = { finding = { from = "findings", each = true, most = 3 } }

.. usage:: A list is gone through past the endings it names, and its parts sorted by them
   :id: USE_GOES_ON
   :written_in: workflow
   :specified_by: CREQ_READER_READS_GOES_ON, CREQ_VALIDATOR_GOES_ON_FITS, CREQ_VALIDATOR_ENDINGS_TOLD_APART, CREQ_SCHEDULER_LIST_GOES_ON, CREQ_SCHEDULER_GIVES_ENDINGS_GONE_ON, CREQ_SCHEDULER_LIST_NEVER_STOPS, CREQ_RUN_GATHERS_EACH_ENDING

   ``goes_on = ["broken"]`` beside ``each = true`` names the endings of the
   instance's node type past which the list goes on; at the first it always
   does, and at any other it stops (``USE_NODE_ENDINGS``). Once every part has
   ended, what takes each of those endings is given the outputs of the parts
   that ended there, in the parts' order, a list of none where none did; all
   on one pass, so a step may read two of them. One that nothing reads needs
   no reader. Taken so at every ending, a list may be taken in ``rounds``
   (``USE_ROUNDS``), each ending given every round's parts so far. Refused:
   ``goes_on`` without ``each``, naming no ending, the first, one twice or one
   not declared, two of a workflow's endings passing on two of them, and two
   of them in one ``either``.

   .. code-block:: toml

      # types: endings = ["kept_to", "broken", "unreadable"]
      [instances.judge]
      node_type = "judge"
      bindings = { rule = { from = "rules", each = true, goes_on = ["broken"] } }

      [instances.mend]
      node_type = "mend"
      bindings = { rules = { from = "judge", ending = "broken", each = true } }

      [instances.give_up]
      node_type = "give_up"
      bindings = { rule = { from = "judge", ending = "unreadable" } }

.. usage:: A list is gone through in rounds until a round's list has no part
   :id: USE_ROUNDS
   :written_in: workflow
   :specified_by: CREQ_READER_READS_ROUNDS, CREQ_VALIDATOR_ROUNDS_ON_A_CYCLE, CREQ_VALIDATOR_ROUNDS_ONCE_ON_A_CYCLE, CREQ_SCHEDULER_ENDS_THE_ROUNDS, CREQ_SCHEDULER_GIVES_EVERY_ROUND, CREQ_SCHEDULER_READS_ROUNDS_ONCE_ENDED, CREQ_RUN_ENDS_ONCE_ROUNDS_HAVE

   ``rounds = N`` beside ``each = true`` goes round the loop through the
   instance and the step making its list, which reads back what the rounds
   gave, its first context declared (``USE_LOOP_FIRST``), and lists only
   what is new. The rounds end on a round after the first whose list has no
   part, or after N. Each round gives every part's output so far; a step
   off the loop reading a step on it is given that step's last output once
   the rounds have ended, one coming after it runs then, and a workflow
   whose output or ending it is ends then. The list step may be entered on a
   fork's branch or another loop's exit; what reads the rounds is then on
   that branch. Refused:
   ``rounds`` without ``each`` or below 1, on no such loop or one a router
   or a list with an ending that stops it is on, and two on one loop.

   .. code-block:: toml

      [instances.candidates]
      node_type = "candidates"
      bindings = { brief = "understand", seen = { from = "look", first = { text = "" } } }

      [instances.look]
      node_type = "what_matters"
      bindings = { item = { from = "candidates", each = true, rounds = 5 } }

      [instances.decide]
      node_type = "decide"
      bindings = { facts = "look" }

.. usage:: A step's failure is declared on its instance and taken as its pass's result
   :id: USE_PASS_FAILURE
   :written_in: workflow
   :specified_by: CREQ_READER_READS_PASS_FAILURE, CREQ_VALIDATOR_PASS_FAILURE_FITS, CREQ_VALIDATOR_PASS_FAILURE_TAKEN, CREQ_SCHEDULER_GIVES_PASS_FAILURE, CREQ_RUN_TAKES_PASS_FAILURE, CREQ_HOST_TAKES_PASS_FAILURE

   ``failed`` on an instance keeps the failure of a pass of it as that
   pass's result, and the run goes on: a text of the type ``failed`` names,
   saying the failure, given to each binding written ``{ failure =
   "<instance>" }``. Beside the instance's output in ``either`` it comes as
   that type, which a script tells apart by ``given.result:type()``; a
   binding of the output alone is not run on a pass that failed. A failure
   of the whole run still ends it, and so does any failure where ``failed``
   is not written. Refused: the type the node gives back, ``failed`` on a
   router, on an instance taking a part at a time, or on the workflow's
   output, and a failure no binding takes. What the failed step changed is
   not undone; that is a step of the workflow's own.

   .. code-block:: toml

      [instances.edit]
      node_type = "edit"
      failed = "failed_edit"
      bindings = { change = { from = "next", input = "change" } }

      [instances.outcome]
      node_type = "outcome"
      bindings = { result = { either = ["edit", { failure = "edit" }] } }

.. usage:: A workflow names the step whose output many others read unwired
   :id: USE_GLOBALS
   :written_in: workflow
   :specified_by: CREQ_READER_READS_GLOBALS, CREQ_VALIDATOR_GLOBAL_SUPPLIED, CREQ_VALIDATOR_GLOBAL_MADE_ONCE, CREQ_VALIDATOR_SUPPLIER_WAITS_ON_NO_READER, CREQ_VALIDATOR_INPUTS_NAMED_ONCE, CREQ_SCHEDULER_GIVES_GLOBALS, CREQ_SCHEDULER_WAITS_FOR_GLOBALS, CREQ_SCHEDULER_WAITS_FOR_USED_GLOBALS, CREQ_RUN_GIVES_CALLED_GLOBALS, CREQ_RUN_REFUSES_UNGIVEN_GLOBAL, CREQ_PROJECT_HANDS_ON_GLOBALS, CREQ_RUNNER_HANDS_ON_GLOBALS, CREQ_COMMAND_READS_GLOBALS, CREQ_COMMAND_NAMES_NEEDED_GLOBALS

   ``globals`` in a node type lists the context types its steps read with no
   binding, and ``[globals]`` at the top of the workflow keys one to the
   instance whose output it is. Each step reading it waits for that output,
   wherever either is written, and every one is given the same context, as an
   input named by the type. So is a step a model or a script calls, and
   neither fills in a global. A global keyed to no instance is an argument of
   the run, given with ``--global`` (``USE_COMMAND_RUN``) and named by
   ``agconflo check``; a run does not start without it. A workflow a step
   invokes is handed the invoking run's of each it reads and does not key to
   an instance of its own (``USE_MANIFEST_WORKFLOWS``).

   The instance runs once in a run: on no loop, on no router's branch and
   behind no step's ending but those of a list that goes on at every one
   (``USE_GOES_ON``), with neither ``failed`` nor endings of its node type.
   Refused: an entry naming no instance, one making another type, one on any
   other pass or waiting on a step that reads it, an entry nothing reads, and
   a node type reading a global of a parameter's name or listing one twice.

   .. code-block:: toml

      # in the node type document
      [types.plan]
      required = { facts = "note" }
      globals = ["issue"]
      output = "note"

   .. code-block:: toml

      # in the workflow document
      name = "work"
      output = "plan"

      [globals]
      issue = "read_issue"

      [instances.read_issue]
      node_type = "read_issue"

      [instances.look]
      node_type = "look"

      [instances.plan]
      node_type = "plan"
      bindings = { facts = "look" }

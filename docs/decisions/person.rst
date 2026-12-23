=================================
Decisions about a person in a run
=================================

How a person takes part in a run: what they perform, how the engine is told
which steps are theirs, how a run waits for them, and what they hand back.
``DEC_RUN_IS_DRIVEN`` argued that a run a person takes part in would need no
redesign of the run, and ``DEC_RUN_ENDS_ONE_WAY`` that a run awaiting a person
is none of its four endings; these are the choices about the caller that makes
both true.

Eleven rest on measurements recorded in ``evidence/person`` and beside it.
The other five are judgements between the alternatives each names. One of
the sixteen is superseded by a later one, and says so.

What they do not settle is named here. Beyond the command line's own way,
its standard streams for a run started to be answered there, nothing below
decides how a person is shown what they are asked or how they are reached;
nor who they are, or whether a person may decline a step rather than answer
it - a caller that will not continue a run simply does not, and a run
nobody continues has not ended.
Nothing decides that a person's step counts differently against the budget:
it is an activation, and ``DEC_BUDGET_COUNTS_ACTIVATIONS`` counts those.

.. dec:: A person performs a whole activation
   :id: DEC_PERSON_PERFORMS_AN_ACTIVATION
   :dec_status: accepted
   :decided_on: 2026-09-24
   :decided_in: PR_27
   :supported_by: EVD_WORK_INSIDE_AN_ACTIVATION_REPEATS, EVD_CORE_PARKS_FOR_A_PERSON
   :statement: Agconflo shall have a person take part in a run by performing an activation whole rather than by answering a call made from inside a script.

   A record is taken between activations, so an activation is the unit a run
   survives an interruption in. Performed whole by a person, the step waiting on
   them is the run's outstanding activation, which a record already re-derives
   and a resumed run already offers again (``EVD_CORE_PARKS_FOR_A_PERSON``).

   A function a script calls to ask a person, in the shape of the one it calls
   to ask a model, was the alternative, and it lost on a measurement. Work done
   inside an interrupted activation was done again when the run resumed
   (``EVD_WORK_INSIDE_AN_ACTIVATION_REPEATS``), and a wait of hours is where an
   interruption is likeliest. Everything the script had done before asking
   would be done again, and the answer would arrive for an activation that
   was dropped with the process.

   Taking a person's context in as an argument of a second run was the other,
   and ``STKH_HUMAN_IN_RUN`` rules it out in its own body: splitting a workflow at
   every human touchpoint fragments the provenance chain.

   The cost is accepted: a step that needs a model's draft and a person's
   correction of it is two node instances, not one script.

.. dec:: A person's steps are named by the caller
   :id: DEC_PERSON_NAMED_BY_CALLER
   :dec_status: accepted
   :decided_on: 2026-09-24
   :decided_in: PR_27
   :statement: Agconflo shall take which node types a person performs from the caller starting a scripted run, beside the scripts it supplies, rather than from a node type's declaration.

   A judgement, and two decisions already taken make it. What performs a node
   type is the caller's to supply (``DEC_SCRIPTS_FROM_CALLER``), and a node type
   document holds declarations that are validated without running anything
   (``STKH_TOPOLOGY_AS_DATA``). A person is one more answer to "what performs
   this type", so it goes where the other answer goes.

   A node type Agconflo ships for people to perform - a built-in review step -
   was the alternative, and ``STKH_NO_PRIVILEGED_TYPES`` refuses it: it would be
   a type with a capability no user-defined type has. Named by the caller, any
   node type can be performed by a person in one run and by a script in the
   next, and the workflow is the same workflow in both.

   The engine cannot tell whether whoever answers is a person, and does not
   try. A step named this way is one the caller performs; that the caller
   hands it to a person is the caller's business.

.. dec:: A scripted run returns to its caller to await a person
   :id: DEC_SCRIPTED_RUN_RETURNS_TO_AWAIT
   :dec_status: accepted
   :decided_on: 2026-09-24
   :decided_in: PR_27
   :statement: Agconflo shall hand a scripted run's caller an activation a person performs by returning from the call that drives the run rather than by awaiting a function the caller supplies.

   A judgement, and it is ``DEC_RUN_IS_DRIVEN`` applied one level up: the run
   hands its caller an activation and waits for nothing, and a scripted run does
   the same with the activations no script performs. The caller answers from
   the run's record, whenever and wherever the answer arrives.

   A function the caller supplies, awaited for each such activation, was the
   alternative. It holds a process, and a pending future inside it, for as
   long as a person takes - hours or days by ``STKH_RESUMABLE_RUN``'s own
   reckoning - and a caller serving requests, where the person answers in a
   later request than the one that started the run, would have to keep that
   future alive between them.

   Either can be built from the other, and only one direction is clean. A
   caller wanting to wait in place calls again with the answer in a loop. A
   caller wanting to return from an awaited function has to drop the run's
   future to do it, which is an interruption, and then find out from the
   record what was being asked.

.. dec:: A person's output is text the scripted run makes into a context
   :id: DEC_PERSON_SUPPLIES_TEXT
   :dec_status: accepted
   :decided_on: 2026-09-24
   :decided_in: PR_27
   :supported_by: EVD_RUN_ARGUMENTS_SHARE_IDENTIFIER
   :statement: Agconflo shall take a person's output as text and make it into a context of the activation's declared output type from the identifier source resumed with the run.

   The source a context must come from is the one that comes back with the
   resumed run, and it comes back inside the call that resumes it - after the
   caller has handed over the answer. A context the caller made itself would
   come from some other source, and two sources were measured repeating each
   other's identifiers (``EVD_RUN_ARGUMENTS_SHARE_IDENTIFIER``). The run would
   refuse it, as it refuses such an output from a script
   (``TEST_SCRIPTED_ARGUMENTS_FROM_ANOTHER_SOURCE_FAIL``).

   Taking a context the caller makes, through a function handed the resumed
   source, was the alternative. It would let a person compose, passing on a
   context they were given with a note of their own. Nothing asks for that yet,
   and the wiring already does it: a node that needs both the draft and the
   person's verdict binds both, and receives the draft as the context it was.

   The type is the one the activation declares, so it cannot be wrong, and the
   text is kept exactly as supplied.

.. dec:: A person's step holds the run while it waits
   :id: DEC_PERSON_HOLDS_THE_RUN
   :dec_status: accepted
   :decided_on: 2026-09-24
   :decided_in: PR_27
   :supported_by: EVD_PARKED_ACTIVATION_HOLDS_OTHER_BRANCHES, EVD_RUN_STATE_DERIVABLE
   :statement: Agconflo shall keep a run to its one outstanding activation while a person performs it rather than offering another instance meanwhile.

   A boundary rather than an ambition, in the shape of
   ``DEC_ACTIVATION_ONCE_PER_RUN``. Measured, a run with one activation
   outstanding offers no other (``EVD_PARKED_ACTIVATION_HOLDS_OTHER_BRANCHES``),
   so an instance on another branch that a script could run at once waits for
   the person.

   Several activations outstanding at once was the alternative, and it is a
   redesign of the run rather than an addition to it. The run hands out one
   activation at a time (``DEC_RUN_IS_DRIVEN``), and a record rests on there
   being at most one outstanding: the activations spent are the outputs, or
   one more (``EVD_RUN_STATE_DERIVABLE``). Both would have to change, and the
   resume with them, for a gain in when a run ends rather than in what it ends
   with.

   The cost is time, and it is accepted until it is measured mattering. Which
   ready instance is offered first follows the order a definition is written
   in, so of two instances ready at once, one written before a person's step
   runs before it and one written after waits for the person.

.. dec:: A record is answered once by whoever keeps it
   :id: DEC_ANSWER_ONCE_BY_THE_KEEPER
   :dec_status: accepted
   :decided_on: 2026-09-24
   :decided_in: PR_27
   :supported_by: EVD_ONE_RECORD_ANSWERED_TWICE
   :statement: Agconflo shall leave answering a record once to the caller that keeps it rather than detect a second answer to the same record.

   Measured, one record answered twice gave two runs, each sound, that shared
   an identifier (``EVD_ONE_RECORD_ANSWERED_TWICE``). Nothing in either run could
   see the other.

   Detecting it was the alternative, and it needs somewhere to remember that a
   record was answered, which is storage the core has decided not to have
   (``DEC_RECORD_IN_CORE``). The caller already keeps the records, and replacing
   the one it answered with the one that comes back is what keeping them means;
   ``IdSource`` leaves preventing two sources to whatever owns a run on the
   same ground.

   Resuming one record twice was already possible before a person took part,
   and gives the same two runs. What a person adds is a reason to do it by
   accident: a second person answering a question already answered.

.. dec:: A person routes a router's step by naming instances with the answer
   :id: DEC_PERSON_ROUTE_IN_THE_ANSWER
   :dec_status: superseded
   :decided_on: 2026-09-26
   :decided_in: PR_70
   :statement: Agconflo shall take the instances a person's answer to a router's step names as that router's route, given beside the answer's text, and refuse an answer that names none for a router's step or names some for any other.

   A router's output is its decision and the instances it names are where
   the run goes (``DEC_ROUTER_OUTPUT_IS_ITS_DECISION``); a person performing
   the router gives both, as a script does through ``host.route``. The text
   stays the output, so what ``DEC_PERSON_SUPPLIES_TEXT`` decided holds, and
   the names travel beside it: on the command line, ``--route`` once for each
   instance, and ``--route ""`` for none.

   Reading the route out of the text was the alternative, and is the branch
   read out of prose that ``FEAT_ROUTE_CHOSEN_BY_MODEL`` exists to end. A
   menu to choose from was the other, and makes an answer something a script
   cannot give. A name the run refuses - one no edge out of the router enters
   - refuses the answer rather than failing the run, as an answer for a step
   the run does not await is refused: a typo costs an answer, not the run.

.. dec:: A person's answer to a router's step is the route alone
   :id: DEC_PERSON_ROUTE_IS_THE_ANSWER
   :dec_status: accepted
   :decided_on: 2026-10-06
   :decided_in: PR_80
   :supersedes: DEC_PERSON_ROUTE_IN_THE_ANSWER
   :statement: Agconflo shall take a person's answer to a router's step as the instances it names and nothing else, and refuse an answer that gives text for a router's step or names instances for any other.

   A router makes no context (``DEC_ROUTER_PASSES_ON_ITS_INPUTS``), so a
   person performing one gives what a router's script gives: the instances
   the run goes on to, with ``--route`` once for each and ``--route ""`` for
   none. Text given for a router's step has nowhere to go, and is refused
   rather than dropped, so that a person who meant it for the router learns
   it was not kept. What ``DEC_PERSON_ROUTE_IN_THE_ANSWER`` decided of names
   the run refuses holds: a misspelt name refuses the answer, not the run.

.. dec:: A run started for it takes a person's answer from standard input and goes on in the same process
   :id: DEC_PERSON_ANSWERED_FROM_STANDARD_INPUT
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_148
   :supported_by: EVD_HELD_RUN_LOSES_ITS_COPY, EVD_TOOL_STEP_TAKES_NO_CALLER_INPUT, EVD_HELD_RUN_KEEPS_ITS_COPY_FROM_STDIN
   :statement: Agconflo shall take the answer to each step a person performs from the process's standard input and go on with the run in the same process, in a run its command line starts, resumes or answers with --answers-from-stdin.

   The maintainer, on 2026-12-18: "I'd want to have the option for a tool
   (which nodes can use), which takes user input from stdio, so when eg an
   existing decision gets touched it doesn't just fail the whole flow, but
   can get input from its caller [could be me, could be you, could be dsh
   or anything else, thats why stdio]"; told that person steps exist: "I'd
   still like for it to be stdio" (Felix-Ruh/agconflo-issues#54). A
   person's step is what a workflow wires or a model calls for that
   already (``DEC_PERSON_PERFORMS_AN_ACTIVATION``); what the run lacks is
   being answered without ending, since a held run's process ends and the
   copies its steps worked on go with it
   (``EVD_HELD_RUN_LOSES_ITS_COPY``). The runner hands the command line the
   run it holds, its sandbox kept, and the command line answers it and
   drives it on: ``DEC_SCRIPTED_RUN_RETURNS_TO_AWAIT`` one level up, so a
   caller answering in a later request keeps today's way. A step the
   container engine could not perform is held as today
   (``DEC_ENGINE_FAILURE_LEAVES_THE_STEP``): it waits on the engine, not on
   an answer.

   Lost:

   - **A tool of its own that asks**: two ways of asking a person, for a
     workflow to choose between, and a tool's command runs in a container
     that the caller's input never reaches
     (``EVD_TOOL_STEP_TAKES_NO_CALLER_INPUT``).
   - **Standard input read wherever it is not a terminal**: callers such as
     ``run.sh`` leave theirs open, and a person's step would wait on it
     where it is held today.
   - **The command line answering through ``agconflo answer``'s way after
     each step**: the runner lets the sandbox go between the two, and the
     copies with it.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_148``:
   "ok, pls build with your recommendations."

.. dec:: A person's step is asked on standard error and its answer ends at a line holding only a dot
   :id: DEC_ANSWER_ENDS_AT_A_DOT
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_148
   :supported_by: EVD_PIPE_ANSWERED_MID_RUN
   :statement: Agconflo shall ask for a person's step on standard error, between a line naming the step and a line saying how the answer ends, and take as the answer the lines its standard input gives before one holding only a dot.

   Standard output keeps what it holds today, the result or the step a run
   is held at (``DEC_RESULT_ON_STANDARD_OUTPUT``), so a run failing after
   it asked still prints nothing there (``CREQ_COMMAND_FAILURE_ON_STDERR``).
   The step is shown as the held step is printed today, by its path inside
   an invoked workflow, between ``agconflo: the run asks a person for
   PATH:`` and ``agconflo: answer on standard input, ending with a line
   holding only .``. A line of the answer beginning with a dot is written
   with one more, which is taken off, as SMTP does (RFC 5321, 4.5.2). A
   router's step is answered with one instance a line, and with none for
   no route (``DEC_PERSON_ROUTE_IS_THE_ANSWER``). An answer the run refuses
   is told on standard error and the step asked again: a typo costs an
   answer, not the run. A caller outside any terminal answers so with the
   shell alone (``EVD_PIPE_ANSWERED_MID_RUN``).

   Lost:

   - **The question on standard output**: a run failing after a question
     would have printed there, and a script reading the result would read
     every question with it.
   - **One line an answer**: a review or a correction of several lines
     would not fit.
   - **The answer's length given first**: a person typing cannot count it.
   - **The end of input ending the answer**: the run could ask nothing
     more.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_148``:
   "ok, pls build with your recommendations."

.. dec:: A run whose standard input ends before an answer is held as a run awaiting a person
   :id: DEC_UNANSWERED_STEP_HOLDS_THE_RUN
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_148
   :statement: Agconflo shall hold a run whose standard input ends before a whole answer as it holds one awaiting a person, printing the step to standard output and exiting 3, and keep nothing of the part read.

   A caller that cannot answer, or went away, leaves the run as it would
   have been left without ``--answers-from-stdin``: its record kept after
   its last answer (``DEC_RECORD_AFTER_EACH_ANSWER``), answered later with
   ``agconflo answer``. The part of an answer read before the end is
   dropped and said so on standard error, since a half answer is not what
   the caller meant.

   Lost:

   - **Failing the step**: hours of a run before it would end as a failure
     for a caller that only left.
   - **Waiting on**: an input that has ended brings no answer, and the
     process would never end.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_148``:
   "ok, pls build with your recommendations."

.. dec:: A signal while a run waits for an answer removes its containers and leaves it held
   :id: DEC_SIGNAL_WHILE_ASKING_LETS_THE_RUN_GO
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_149
   :supported_by: EVD_ASKING_RUN_LEFT_ITS_CONTAINERS_ON_A_SIGNAL, EVD_ASKING_RUN_LEAVES_NOTHING_ON_A_SIGNAL
   :statement: Agconflo shall let go a run that a signal to stop finds waiting for an answer on standard input, its containers removed and its record awaiting the step, before the process ends.

   Before ``DEC_PERSON_ANSWERED_FROM_STANDARD_INPUT`` a run held for a
   person ended its process at once and left nothing running; a run asking
   waits for as long as the person takes, and a Ctrl-C there left its
   container and its copy until a command on its record ran again
   (``EVD_ASKING_RUN_LEFT_ITS_CONTAINERS_ON_A_SIGNAL``). Letting the run go
   is what the process does when the run stops another way: the sandbox
   removes the containers, then the record file is freed
   (``TEST_RUNNER_CONTAINERS_GO_BEFORE_THE_RECORD``). The record holds the run as
   of its last answer, so ``agconflo answer`` or ``agconflo resume`` goes
   on from the step asked. A signal while the run performs a step ends the
   process as before, its containers cleared by the next command on the
   record (``DEC_LEFTOVER_CONTAINERS_REMOVED``).

   Lost:

   - **Letting the run go on a signal at any point**: a step is a
     ``docker`` call the runner waits for without yielding
     (``crates/agconflo-runner/src/sandbox.rs``), so a handler could act
     only once it returned, and a step cut short would have to be kept from
     being taken as its tool's result: a change to the runner of its own,
     for what ``DEC_LEFTOVER_CONTAINERS_REMOVED`` already accepts.
   - **Leaving it to the next command**: a run nobody answers keeps its
     containers, and a Docker engine among them, for good.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_149``:
   "ok, pls implement."

.. dec:: A process that let its run go on a signal ends by that signal
   :id: DEC_ASKING_PROCESS_ENDS_BY_ITS_SIGNAL
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_149
   :supported_by: EVD_BASH_GOES_ON_AFTER_A_HANDLED_INTERRUPT
   :statement: Agconflo shall end a process that let its asking run go on a signal by that same signal, after one line on standard error naming the step and how to answer it.

   A caller learns how a process ended from its status
   (``DEC_EXIT_STATUS_PER_ENDING``), and a process ended by a signal is how
   a shell tells an interruption from an ending. A bash script goes on
   to its next command after a Ctrl-C whose command exited normally, with
   any status, and stops only when the command ended by the signal
   (``EVD_BASH_GOES_ON_AFTER_A_HANDLED_INTERRUPT``): so a Ctrl-C stops the
   script around ``agconflo`` as it did before the run asked. The line
   names the step and ``agconflo answer``, as the line of a held run does.
   It is written so that a standard error gone with the terminal or the
   reader of a pipe loses the line and not the ending
   (Felix-Ruh/agconflo-issues#57).

   Lost:

   - **Exit 3 with the step on standard output, as a held run**: bash goes
     on with its script after the Ctrl-C, so a script answering held runs
     would ask the step again.
   - **Exit 130 by an ordinary exit**: bash goes on as well; the number
     reads like a signal's but is not one.
   - **Nothing on standard error**: the person who pressed Ctrl-C would not
     learn the run is held and how to go on.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_149``:
   "ok, pls implement."

.. dec:: SIGINT, SIGTERM and SIGHUP stop a run waiting for an answer
   :id: DEC_SIGNALS_THAT_STOP_AN_ASKING_RUN
   :dec_status: accepted
   :decided_on: 2026-12-18
   :decided_in: PR_149
   :supported_by: EVD_ASKING_RUN_LEFT_ITS_CONTAINERS_ON_A_SIGNAL
   :statement: Agconflo shall take SIGINT, SIGTERM and SIGHUP as the signals to stop a run that waits for an answer on standard input.

   SIGINT is a terminal's Ctrl-C; SIGTERM is what ``kill``, a supervisor or
   a caller such as dsh sends to end a process; SIGHUP is what a process
   gets when the terminal it asks on is closed. Each left the run's
   container and copy behind
   (``EVD_ASKING_RUN_LEFT_ITS_CONTAINERS_ON_A_SIGNAL``).

   Lost:

   - **SIGINT and SIGTERM alone, as Felix-Ruh/agconflo-issues#55 names
     them**: a terminal closed while the run asks, the likeliest way a
     person leaves one, would leave its containers.
   - **SIGQUIT as well**: Ctrl-\\ stays the way to end the process at once,
     for a removal the container engine never finishes.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_149``:
   "ok, pls implement."

.. dec:: Signals are caught through signal-hook with their default kept outside the wait
   :id: DEC_SIGNALS_THROUGH_SIGNAL_HOOK
   :dec_status: superseded
   :decided_on: 2026-12-18
   :decided_in: PR_149
   :supported_by: EVD_SIGNAL_KEEPS_ITS_DEFAULT_OUTSIDE_THE_WAIT, EVD_INPUT_END_OUTRUNS_THE_SIGNAL, EVD_TOKIO_SIGNAL_HANDLER_STAYS
   :statement: Agconflo shall catch a signal to stop an asking run through signal-hook 0.4.6, registered only with --answers-from-stdin, its default action kept outside the wait and the answer read on a thread of its own.

   signal-hook keeps the default action wherever a flag says so
   (``flag::register_conditional_default``) and ends the process by the
   signal when asked (``low_level::emulate_default_handler``), both without
   ``unsafe``; outside the wait a signal ends the process at once, as
   before, and inside it the process cleans up first and then ends by the
   signal (``EVD_SIGNAL_KEEPS_ITS_DEFAULT_OUTSIDE_THE_WAIT``). The answer is
   read on a thread so that the waiting thread can be woken by either. An
   input ending at the same moment can arrive first
   (``EVD_INPUT_END_OUTRUNS_THE_SIGNAL``), so a flag set in the handler
   itself is read after every answer and every end of input. Without the
   flag nothing is registered, and a run such as ``run.sh``'s is untouched.
   Pinned exactly, with ``iterator`` the only feature, the newest release.

   Lost:

   - **tokio's signals**: their handler stays for the process's life with no
     default kept (``EVD_TOKIO_SIGNAL_HANDLER_STAYS``), so a signal during a
     tool step would wait for the step and the run would go on through it.
   - **A handler of agconflo's own over libc**: the workspace forbids
     ``unsafe`` code.
   - **Reading the answer on the waiting thread**: a read restarts after a
     signal's handler returns, so the thread would wait on until the next
     line.

   Approved by the maintainer on 2026-12-18 with the plan of ``PR_149``:
   "ok, pls implement."

.. dec:: A wait for an answer looks for a signal caught, on every system alike
   :id: DEC_ASKING_RUN_LOOKS_FOR_ITS_SIGNAL
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_194
   :supersedes: DEC_SIGNALS_THROUGH_SIGNAL_HOOK
   :supported_by: EVD_NO_SIGNAL_ITERATOR_ON_WINDOWS, EVD_COMMAND_BUILT_ON_WINDOWS, EVD_SIGNAL_LOOKED_FOR_COSTS_NOTHING, EVD_SIGNAL_KEEPS_ITS_DEFAULT_OUTSIDE_THE_WAIT, EVD_INPUT_END_OUTRUNS_THE_SIGNAL, EVD_TOKIO_SIGNAL_HANDLER_STAYS
   :statement: Agconflo shall catch a signal to stop an asking run through the flags of signal-hook 0.4.6, registered only with --answers-from-stdin and with their default kept outside the wait, which looks at them every 100 ms.

   What ``DEC_SIGNALS_THROUGH_SIGNAL_HOOK`` says of the default action, of the
   thread the answer is read on, of the flag read after every answer and of what
   lost to signal-hook stands. It woke the waiting thread through the crate's
   iterator, which Windows does not have
   (``EVD_NO_SIGNAL_ITERATOR_ON_WINDOWS``). The flag a handler sets was read
   already, and the crate has it everywhere, so the wait looks at that alone,
   and a thread and the crate's one feature go.

   One way for every system, so that what waits on Windows is what the tests
   hold here. 100 ms is what nobody pressing Ctrl-C notices, and the looking
   takes no processor time that can be measured
   (``EVD_SIGNAL_LOOKED_FOR_COSTS_NOTHING``).

   Lost:

   - **The iterator kept, and the look on Windows alone.** Two ways, the one of
     them run by no test.
   - **A thread that looks and sends to the channel the answers arrive on.** The
     same look, and one more way for the two to cross.

   Accepted on 2026-12-23 with ``PR_194``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: Windows has no signal for a console that is closed
   :id: DEC_NO_HANGUP_ON_WINDOWS
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_194
   :refines: DEC_SIGNALS_THAT_STOP_AN_ASKING_RUN
   :supported_by: EVD_NO_SIGNAL_ITERATOR_ON_WINDOWS
   :statement: Agconflo shall take SIGINT and SIGTERM alone as the signals to stop an asking run on Windows, which has no SIGHUP.

   A console's Ctrl-C is SIGINT there. A console closed while the run asks ends
   the process at once, and the next command on the record removes the
   containers (``DEC_LEFTOVER_CONTAINERS_REMOVED``), as after a signal during a
   step.

   Lost: **SIGBREAK**, the C library's own signal there. signal-hook knows no
   default action for it, so a step could not be ended by it as before.

   Accepted on 2026-12-23 with ``PR_194``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

.. dec:: A person's router declaring a default takes it where nobody answers
   :id: DEC_DEFAULT_ROUTE_WHERE_NOBODY_ANSWERS
   :dec_status: accepted
   :decided_on: 2026-12-22
   :decided_in: PR_157
   :supported_by: EVD_PERSON_ROUTER_HOLDS_A_RUN_NOBODY_ANSWERS
   :statement: Agconflo shall answer a person's router whose instance declares a default branch with that branch where the run is not answering from standard input, and record it as any route answered.

   The maintainer ruled on 2026-12-18 that asking the caller "should really
   just be the exception, and also be turned off and then just fail like it
   did before", each ask's default the exit drawn solid beside it; a run
   started without ``--answers-from-stdin`` held itself at such a step
   instead (``EVD_PERSON_ROUTER_HOLDS_A_RUN_NOBODY_ANSWERS``). The default
   is a branch of the router's instance, ``default = "<branch>"``, taken by
   the entry points that do not hold a run, through the held run's own
   answer, so the record holds the route as if a person had given it and a
   resume replays it; a run answering from standard input asks as before.
   ``DEC_PERSON_HOLDS_THE_RUN`` stands: the step is still one activation,
   answered before any other.

   The alternatives lose:

   - **A ``when`` naming the asking mode on the step**, taken only where a
     run asks: the step would not run at all elsewhere, and what follows it
     would need its route from somewhere else.
   - **The workflow told by an argument whether its caller answers**, a
     script routing on it: every ask would be two steps, and each workflow
     would pass the argument down to every one it invokes.
   - **A default chosen by the command line**: the default belongs to the
     workflow, which a run started by another caller follows too.

   Accepted by the maintainer on 2026-12-22 with the rest of ``PR_151``, asked
   whether it may be merged: "yes to both".

.. dec:: A question nobody could read is still answered from standard input
   :id: DEC_QUESTION_UNREAD_STILL_ANSWERED
   :dec_status: accepted
   :decided_on: 2026-12-23
   :decided_in: PR_186
   :supported_by: EVD_UNREAD_MESSAGE_PANICKED
   :statement: Agconflo shall wait for the answer to a person's step on standard input whether or not its standard error took the question.

   What a caller does with one stream says nothing about the other. One that
   writes its answers without reading the questions has its run completed. One
   that went away in the middle of a question leaves an input that ends, and the
   run is held at that step with status 3 (``DEC_UNANSWERED_STEP_HOLDS_THE_RUN``);
   where its terminal went with it, a signal lets the run go
   (``DEC_SIGNALS_THAT_STOP_AN_ASKING_RUN``). Each leaves the record awaiting the
   step.

   The alternatives lose:

   - **Held at once, as a run nobody can answer.** The answers a caller has
     already written are thrown away, as the panic threw away both of the
     probe's (``EVD_UNREAD_MESSAGE_PANICKED``).
   - **A status of its own.** The run awaits a person whichever stream failed,
     and is gone on with the same way.

   The cost: a person whose terminal still gives the input, the questions piped
   to a reader that has gone, is waited for in silence, until Ctrl-D or Ctrl-C
   leaves the run held.

   Accepted on 2026-12-23 with ``PR_186``, by the maintainer's word for the
   chat it was made in: "I also allow you again to push and merge anything you
   want in this chat if you think it's good enough".

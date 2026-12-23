============================
A person in a run test cases
============================

How each requirement in ``components/person`` is to be checked, with two
feature-level cases where the claim is about a whole run. Results are never
written here: they are imported from the test runner.

A case's id is the path of the Rust test that implements it, uppercased. The
behaviour set's cases live in ``agconflo-lua``'s module ``behaviours`` and the
script host's in its module ``scripted``, which drives a run.

No person takes part in a test. Where one would answer, the test supplies text
in their place, which is all a person's answer is to the run - a context
arriving from outside it - and a new process is stood in for as the resume
cases do: a run built from the record's text and nothing else. A step answered
in a real second process, against a real model, was measured once outside the
tests (``EVD_PERSON_ANSWERED_IN_A_NEW_PROCESS``).

Every failure mode listed in ``components/person`` is named by the case that
catches it, and one case checks ``CREQ_BEHAVIOURS_REFUSE_MISSING`` for a
behaviour supplied by naming a person rather than by a script.

.. test_case:: A node type a person performs needs no script
   :id: TEST_BEHAVIOURS_PERSON_NEEDS_NO_SCRIPT
   :verifies: CREQ_BEHAVIOURS_REFUSE_MISSING
   :test_kind: positive
   :coverage: partial

   A workflow whose two node types are given a script and named as performed by
   a person respectively starts, and is not refused for the second type's
   missing script. Without the naming, the same behaviours are refused for it.

.. test_case:: A node type given a script and a person is refused
   :id: TEST_BEHAVIOURS_PERSON_AND_SCRIPT_REFUSED
   :verifies: CREQ_BEHAVIOURS_PERSON_OR_SCRIPT
   :test_kind: error_path
   :coverage: full

   A node type named as performed by a person and given two scripts is refused
   once, naming the type and both documents, and alongside a missing script for
   another type, so both faults arrive in one refusal. Nothing is run.

   Controls that must start: a type named twice as performed by a person, and a
   type no instance names that is both named and given a script.

   Catches: the script run; the person asked; refused for a type no instance
   names.

.. test_case:: A person's step is handed to the caller, with nothing run for it
   :id: TEST_SCRIPTED_PERSON_STEP_HANDED_OVER
   :verifies: CREQ_HOST_HANDS_OVER_PERSON_STEP
   :test_kind: positive
   :coverage: full

   A chain of a scripted step, a person's step and a scripted step whose script
   raises an error if it runs. The run returns the person's activation, for the
   second instance, carrying as its input the very context the first produced
   under the identifier the last record holds for it, and asking for the type
   the second's node type declares. It returns neither an ending nor a failure,
   the third script has not run, and two records were handed over: at the start
   and after the first output.

   Catches: an activation other than the one offered; a failure reported for
   it; the run asked for its next step and told it ended; a panic.

.. test_case:: A person's text is the output of the step it was supplied for
   :id: TEST_SCRIPTED_PERSON_TEXT_BECOMES_OUTPUT
   :verifies: CREQ_HOST_TAKES_PERSON_TEXT
   :test_kind: property
   :coverage: partial

   For any text - empty, whitespace at either end, line endings of both kinds,
   characters outside ASCII - the chain above with a passing third script,
   answered from its last record with that text, completes with a budget exactly
   its length. The person's step produced a context of its declared type
   rendering exactly the text, a record was handed over after the answer and
   after the third output, and the record after the answer resumes.

   Catches: a context from a fresh source; the text changed on the way; a
   record not handed over after it.

.. test_case:: A person's answer to a record with an exhausted source fails the step
   :id: TEST_SCRIPTED_EXHAUSTED_SOURCE_FAILS_THE_STEP
   :verifies: CREQ_HOST_TAKES_PERSON_TEXT
   :test_kind: error_path
   :coverage: partial

   The chain above parked at the person's step, its record's source rewritten
   as exhausted - a sound record, since such a source has issued every
   identifier it holds - and answered. The run ends with the person's step
   failed, carrying that the source was exhausted.

   Catches: an exhausted source met with a panic, or the answer dropped.

.. test_case:: An answer for a step the run does not await is refused, with nothing run
   :id: TEST_SCRIPTED_ANSWER_ELSEWHERE_REFUSED
   :verifies: CREQ_HOST_REFUSES_ANSWER_ELSEWHERE
   :test_kind: error_path
   :coverage: full

   Each script in these runs raises an error if it runs, so running one ends
   the run on a failure rather than refusing. A record whose run next offers a
   script's step is refused, answered for the person's instance and for the
   script's own, naming the script's; a record awaiting the person, answered
   for another instance or for one the workflow does not have, is refused
   naming the person's; and a record of a run that has completed is refused
   naming none. No record is handed over for any of them.

   A record that is not a record of the workflow is refused as a resume
   refuses it, and behaviours with a fault as their check refuses them, whether
   or not the answer names the step the run awaits.

   Catches: taken for a script's step; scripts run until the instance comes
   up; dropped for a run that has ended; refused without naming what the run
   awaits.

.. test_case:: A run awaiting a person is not reported stuck
   :id: TEST_SCRIPTED_AWAITING_IS_NOT_QUIESCENT
   :verifies: FEAT_PERSON_WAIT_NOT_STUCK
   :test_kind: positive
   :coverage: full

   A workflow whose last step is a person's, with nothing else left to run,
   returns that step rather than ending quiescent, and resumed from its record
   returns the same step again. The control is a person's step no run
   reaches, on a branch its router's script does not take: that run ends
   quiescent, naming it.

.. test_case:: A person between two model calls repeats neither
   :id: TEST_SCRIPTED_PERSON_BETWEEN_MODEL_CALLS
   :verifies: FEAT_PERSON_TEXT_IS_THE_OUTPUT
   :test_kind: positive
   :coverage: full

   Three steps: a model call, a person, a model call. The run returns the
   person's step having made one call. Answered from its last record against a
   provider that answers, it makes one call, for the third step, and completes
   with the first answer, the person's text and the second answer in its
   result, whose lineage holds the identifiers the first half recorded.

.. test_case:: A person routes a review loop back twice and then on
   :id: TEST_SCRIPTED_PERSON_ROUTES
   :verifies: CREQ_HOST_TAKES_PERSON_ROUTE
   :test_kind: positive
   :coverage: full

   The review loop with its router performed by a person: the run stops at the
   router's step, and each answer, a route and no text, naming the drafter
   continues it to the router's next step; the third, naming the finisher,
   completes it with the third draft. The last record holds two routes back
   and one on.

   Catches: the names dropped; the names reported in another order; text
   asked for beside the route.

.. test_case:: An answer that does not fit its step is refused
   :id: TEST_SCRIPTED_PERSON_BAD_ROUTE_REFUSED
   :verifies: CREQ_HOST_REFUSES_BAD_PERSON_ROUTE, CREQ_HOST_REFUSES_ANSWER_WITHOUT_TEXT
   :test_kind: error_path
   :coverage: full

   At the router's step, an answer with no route, one naming an instance no
   edge out of the router enters, and one giving text beside a route that
   would be taken are each refused, naming the router, and no record is
   handed over. At a person's step that is not a router's - a call's
   activation of a node type a person performs - an answer with a route and
   one with no text are each refused; the same answer with text and no route
   is taken - the control.

   Catches: a missing route read as every edge; text for a router's step
   dropped; a route on a step that is not a router's own ignored; no text
   taken as empty text; a misspelt name failing the run.

.. test_case:: The runner carries a route and tells a router's choices
   :id: TEST_RUNNER_PERSON_ROUTES
   :verifies: CREQ_RUNNER_ANSWERS_WITH_ROUTE, CREQ_RUNNER_TELLS_ROUTES
   :test_kind: positive
   :coverage: full

   A project whose router a person performs: the run stops at the router's
   step with the instances its edges enter handed back, ``third`` and
   ``fourth``, and answering through the record's file with a route and no
   text continues it where named, ``third`` given what the router was given.

   Catches: the route dropped between the person and the scripted run; text
   required beside a route; nothing handed back; instances handed back that
   no edge enters.

.. test_case:: A router's choices name an instance its edge enters through a later source
   :id: TEST_RUNNER_PERSON_ROUTES_INTO_AN_ALTERNATIVE
   :verifies: CREQ_RUNNER_TELLS_ROUTES
   :test_kind: positive
   :coverage: partial

   A router a person performs, and ``join`` reading under ``either`` what
   ``third`` made or the router's input: the choices handed back are
   ``third`` and ``join``, and answering either way completes the run with
   what that way made.

   Catches: an instance the router's edge enters only through a binding's
   later source left out of its choices.

.. test_case:: The command line takes --route and prints a router's choices
   :id: TEST_COMMAND_PERSON_ROUTES
   :verifies: CREQ_COMMAND_READS_ROUTE, CREQ_COMMAND_MISUSE
   :test_kind: positive
   :coverage: full

   Run as a person would: a run stopping at a router's step prints the step
   with the instances it may name, and no type it produces, on standard
   output. An answer giving ``--text`` beside the route is refused, exit
   status 4, saying the router makes no context; one giving neither text nor
   a route is refused as a command line it cannot read, exit status 2; the
   step is still awaited after both. ``agconflo answer --route a`` alone
   continues it, ``a`` given what the router was given; ``--route ""`` sends
   it nowhere, and the run ends quiescent rather than refusing an empty name.

   Catches: an empty name taken as an instance; the choices printed to
   standard error; text demanded beside a route; text for a router's step
   taken.

.. test_case:: A run handed back is answered in place twice and let go
   :id: TEST_RUNNER_ANSWERS_IN_PLACE
   :verifies: CREQ_RUNNER_HANDS_BACK_THE_HELD_RUN, CREQ_RUNNER_ANSWERS_IN_PLACE
   :test_kind: positive
   :coverage: full

   A chain of two steps a person performs, started and handed back at the
   first: its record file is held for as long as the run is, each answer in
   place goes on to the next step and is kept in the record before it, and
   the second completes the run. Let go, the file is free. A run held
   through its record file and then resumed, or answered, with the run
   handed back goes on to ask and is answered in place the same way.

   Catches: the record file let go while the run is held.

.. test_case:: A refused answer leaves the run handed back held
   :id: TEST_RUNNER_REFUSED_ANSWER_KEEPS_THE_RUN_HELD
   :verifies: CREQ_RUNNER_REFUSED_ANSWER_KEEPS_THE_RUN
   :test_kind: error_path
   :coverage: full

   A run handed back at a person's step is answered for another instance,
   without text, with a route for a step that is not a router's, and by a
   path into a workflow it did not invoke: each is refused as an answer
   through its record file is, the record's bytes as they were and its file
   still held. The same run answered rightly then goes on.

   Catches: the run let go with the refusal; a record written for the
   refused answer.

.. test_case:: A step inside an invoked run is answered in place in its own containers
   :id: TEST_RUNNER_ANSWERS_AN_INVOKED_STEP_IN_PLACE
   :verifies: CREQ_RUNNER_KEEPS_AN_AWAITING_INVOKED_RUN, CREQ_RUNNER_ANSWERS_IN_PLACE, CREQ_RUNNER_REFUSED_ANSWER_KEEPS_THE_RUN
   :test_kind: positive
   :coverage: full

   An invoked workflow performs a tool step and then a person's. The run is
   handed back awaiting that step by its path, nothing released; answers
   naming it without its path, and by its path without text, are refused,
   nothing released. Answered by its path, the run completes, the tool step
   performed once in all, and the invoked run released once, at its return.

   Catches: released at the stop; an invoked run's containers released by a
   refused answer.

.. test_case:: A model's call to a person answered in place sends no request twice
   :id: TEST_RUNNER_MODEL_CALL_ANSWERED_IN_PLACE
   :verifies: CREQ_RUNNER_ANSWERS_IN_PLACE
   :test_kind: positive
   :coverage: partial

   A model calls a tool and then a person's node type, and the run is handed
   back at the person's call and answered in place. The provider was sent
   three requests in all, the third carrying both calls' results, and the
   tool step was performed once.

   Catches: a model's request sent again; a tool step performed again.

.. test_case:: A run answered in place counts what it spent once
   :id: TEST_RUNNER_ANSWERED_IN_PLACE_COUNTS_ITS_SPEND_ONCE
   :verifies: CREQ_RUNNER_ANSWERS_IN_PLACE
   :test_kind: error_path
   :coverage: partial

   A priced model's call before a person's step and another after it, two
   spent for each. Handed back and answered in place under a spending limit
   of 3, the run completes; under 2 the second call is refused for the
   limit, so what was spent before the answer still counts.

   Catches: the spending counted twice.

.. test_case:: A copy written before a person's step is seen after its answer in place
   :id: TEST_RUNNER_HELD_RUN_KEEPS_ITS_COPY
   :verifies: CREQ_RUNNER_HANDS_BACK_THE_HELD_RUN
   :test_kind: positive
   :coverage: full

   In containers of the test image, in the shape of
   ``EVD_HELD_RUN_LOSES_ITS_COPY``: a step writes a mark into a copy of a
   folder, a person's step follows, and a step after it reads the mark.
   Handed back and answered in place, the last step reads the mark; the
   run's containers are there while it is held and gone once it is let go,
   and the folder itself was never written. Answered through its record file
   instead, the last step finds no mark: the control.

   Catches: the containers removed at the stop; the containers left behind
   once it is let go.

.. test_case:: A run's containers go before its record file is let go
   :id: TEST_RUNNER_CONTAINERS_GO_BEFORE_THE_RECORD
   :verifies: CREQ_RUNNER_HANDS_BACK_THE_HELD_RUN
   :test_kind: positive
   :coverage: partial

   A stand-in container says, as it is dropped, whether the run's record
   file is still held. A run handed back at a person's step keeps it until
   the run is let go, and then it is dropped with the file still held; so is
   a run answered through its record file and not handed back.

   Catches: the containers removed after the file is free.

.. test_case:: Two steps a person performs are answered from standard input in one process
   :id: TEST_COMMAND_ANSWERS_FROM_STDIN
   :verifies: CREQ_COMMAND_ANSWERS_FROM_STDIN, CREQ_COMMAND_READS_THE_ANSWER_TO_ITS_DOT, FEAT_PERSON_ANSWERED_IN_THE_SAME_RUN
   :test_kind: positive
   :coverage: full

   Run as a caller would, through a pipe: both steps of a chain of two are
   asked on standard error, each between the line naming it and the line
   saying how the answer ends and shown as an awaited step is, and both are
   answered; the result alone is on standard output. The second answer
   holds a line ending in CRLF, a line ``..`` arriving as ``.``, ``...x`` as
   ``..x`` and ``.y`` as ``y``, and ends at a dot line ending in CRLF. In
   another run, a dot the input ends right after ends the last answer.

   Catches: the question on standard output; a leading dot kept; the line
   ending changed; a dot line ending in a carriage return read as text.

.. test_case:: A router's step is answered from standard input after a refused name
   :id: TEST_COMMAND_ROUTER_ANSWERED_FROM_STDIN
   :verifies: CREQ_COMMAND_ASKS_AGAIN_AFTER_A_REFUSAL, CREQ_COMMAND_READS_THE_ANSWER_TO_ITS_DOT
   :test_kind: error_path
   :coverage: full

   A router a person performs is asked with the instances it routes to and
   how its answer is written. A name no edge enters is refused, said so on
   standard error, and the step asked again; then a name with blanks around
   it, beside an empty line, routes the run, which completes. An answer
   naming nothing routes it nowhere, and the run ends stuck.

   Catches: the run ended on a misspelt route; asked again without saying
   why; a router's name read with its blanks.

.. test_case:: A resumed and an answered run go on to ask on standard error
   :id: TEST_COMMAND_RESUMED_AND_ANSWERED_ASK_ON_STDIN
   :verifies: CREQ_COMMAND_ANSWERS_FROM_STDIN
   :test_kind: positive
   :coverage: full

   A run held at its first step without the flag is resumed with it, and
   both steps are asked and answered; another, answered from the command
   line with it, is asked only the second.

.. test_case:: Standard input ending before an answer holds the run
   :id: TEST_COMMAND_INPUT_ENDING_HOLDS_THE_RUN
   :verifies: CREQ_COMMAND_HOLDS_THE_RUN_WHERE_INPUT_ENDS
   :test_kind: error_path
   :coverage: full

   Input ending inside the second answer: exit status 3, the second step on
   standard output exactly as without the flag, standard error saying the
   input ended and the part read is dropped, and ``agconflo answer`` then
   completes the run from its record. Input ending before anything holds
   the run at its first step and says nothing of a part; input that is not
   UTF-8 text holds it saying it cannot be read.

   Catches: the run failed or refused; the part read taken as the answer;
   waiting on.

.. test_case:: Without the flag a run reads none of its standard input
   :id: TEST_COMMAND_INPUT_UNREAD_WITHOUT_THE_FLAG
   :verifies: CREQ_COMMAND_ANSWERS_FROM_STDIN
   :test_kind: error_path
   :coverage: full

   A run reaching a person's step with an answer waiting in a file as its
   standard input exits 3 having read none of it: the file's offset, which
   the process shares, has not moved. With the flag the same input is read
   to its end: the control.

   Catches: standard input read without the flag.

.. test_case:: A step inside an invoked workflow is asked by its path
   :id: TEST_COMMAND_INVOKED_STEP_ANSWERED_FROM_STDIN
   :verifies: CREQ_COMMAND_ANSWERS_FROM_STDIN
   :test_kind: positive
   :coverage: partial

   A person's step inside an invoked workflow is asked as ``second/last``
   and answered from standard input, and the run completes with the answer.

   Catches: a step inside an invoked workflow asked by its own name.

.. test_case:: A tool step's command reads none of the answers on standard input
   :id: TEST_COMMAND_TOOL_STEP_TAKES_NO_ANSWER
   :verifies: FEAT_PERSON_ANSWERED_IN_THE_SAME_RUN
   :test_kind: positive
   :coverage: partial

   In containers of the test image, a tool step runs ``cat`` before a
   person's step, with the answer waiting on standard input. ``cat`` reads
   nothing, the person's step gets the answer, and the run completes, its
   containers gone: ``EVD_TOOL_STEP_TAKES_NO_CALLER_INPUT`` still holds.

.. test_case:: A step the engine could not perform is held when asking
   :id: TEST_COMMAND_ENGINE_FAILURE_HELD_WHEN_ASKING
   :verifies: CREQ_COMMAND_ANSWERS_FROM_STDIN
   :test_kind: error_path
   :coverage: partial

   With the flag and an answer waiting in a file as its standard input, a
   tool step's container is removed while it runs. The run is held at that
   step as without the flag, the engine's failure told, nothing asked, and
   none of the input read.

   Catches: a step the engine could not perform asked of the caller.

.. test_case:: Answers are taken for questions nobody read
   :id: TEST_COMMAND_QUESTION_UNREAD_STILL_ANSWERED
   :verifies: CREQ_COMMAND_GOES_ON_WITHOUT_STANDARD_ERROR
   :test_kind: error_path
   :coverage: partial

   The reader of a run's standard error goes once it has read the first of two
   questions. The two answers, written after it left, complete the run with
   status 0 and its result. A run whose reader was gone before its first
   question takes the first answer, and its input ending inside the second
   holds it at that step with status 3; ``agconflo answer`` completes it from
   its record.

   Catches: the run held or ended at a question nobody read; a panic's 101.

.. test_case:: A run asking is let go on SIGINT, SIGTERM and SIGHUP and answered later
   :id: TEST_COMMAND_ASKING_RUN_LET_GO_ON_A_SIGNAL
   :verifies: CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL
   :test_kind: positive
   :coverage: full

   In containers of the test image, a tool step works in a copy of a folder
   before a person's step. While the run asks, its container and its copy's
   volume are there: the control. Each signal, in a run of its own, ends the
   process by that signal, with nothing on standard output, the line naming
   the step last on standard error, and no container, network or volume
   labelled with a record of the test's; ``agconflo answer`` then completes
   the run from its record.

   Catches: the containers left running; an ordinary exit status.

.. test_case:: A run asking inside an invoked workflow is let go with the invoked run's containers
   :id: TEST_COMMAND_ASKING_RUN_LET_GO_INSIDE_AN_INVOKED_RUN
   :verifies: CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL
   :test_kind: positive
   :coverage: partial

   The workflow's one tool step and the person's step are inside an
   invoked workflow, whose run keeps its container while it asks
   (``CREQ_RUNNER_KEEPS_AN_AWAITING_INVOKED_RUN``). SIGINT ends the process
   by it, the line naming the step by its path, and nothing is left.

   Catches: the containers left running.

.. test_case:: A signal followed at once by the end of input lets the run go
   :id: TEST_COMMAND_SIGNAL_WITH_THE_INPUT_ENDING_RIGHT_AFTER
   :verifies: CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL
   :test_kind: positive
   :coverage: partial

   The run's input is the standard output of a shell that sends SIGINT and
   ends, as a pipeline's writer killed by the same Ctrl-C does. The process
   ends by SIGINT and nothing is left. Which of the two reaches the waiting
   thread first is not forced: on this machine the signal does, so the
   order ``EVD_INPUT_END_OUTRUNS_THE_SIGNAL`` measured is held by
   ``TEST_ASKING_SIGNAL_BESIDE_AN_ANSWER_STOPS_THE_RUN`` instead.

.. test_case:: A signal caught while an answer comes stops the run
   :id: TEST_ASKING_SIGNAL_BESIDE_AN_ANSWER_STOPS_THE_RUN
   :verifies: CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL
   :test_kind: error_path
   :coverage: full

   The waiting side alone, no signal registered: a signal's number stored
   while the answer is read stops the run though the answer came first, and
   leaves the default action off. The control: with no signal the answer is
   given, the default action off while it was asked and on again once it came.

   Catches: the signal lost to an answer or an input end.

.. test_case:: A signal raised while nobody answers ends the wait
   :id: TEST_ASKING_RAISED_SIGNAL_ENDS_THE_WAIT
   :verifies: CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL
   :test_kind: positive
   :coverage: partial

   The waiting side alone, its signals registered: each of those the system has
   is raised in the test's own process while an answer takes 20 s. The wait ends
   by that signal's number in less than 10 s, the default action off. It needs
   no container and no other process, so it holds the wait on Windows too.

.. test_case:: A reader that ended without a word is an input that ended
   :id: TEST_ASKING_READER_GONE_ENDS_THE_INPUT
   :verifies: CREQ_COMMAND_HOLDS_THE_RUN_WHERE_INPUT_ENDS
   :test_kind: error_path
   :coverage: partial

   The thread reading the answer panics. The wait gives an input ended with no
   part read, saying that nothing is left to read it.

   Catches: waiting on without end.

.. test_case:: A second signal during the removal does not cut it short
   :id: TEST_COMMAND_SECOND_SIGNAL_DURING_THE_REMOVAL
   :verifies: CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL
   :test_kind: error_path
   :coverage: partial

   Two SIGINTs sent one right after the other while the run asks: the
   process ends by SIGINT once the line is told, and nothing is left.

   Catches: the containers left running.

.. test_case:: A run asking is let go on a signal when its standard error is gone
   :id: TEST_COMMAND_SIGNAL_WITH_STANDARD_ERROR_GONE
   :verifies: CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL
   :test_kind: error_path
   :coverage: partial

   The reader of the run's standard error stops once the step is asked, then
   SIGINT is sent: the process ends by SIGINT, not with 101, and nothing is
   left.

   Catches: a panic writing the line.

.. test_case:: A signal during a step ends the process at once, asking or not
   :id: TEST_COMMAND_SIGNAL_DURING_A_STEP_ENDS_AT_ONCE
   :verifies: CREQ_COMMAND_SIGNAL_DURING_A_STEP_AS_BEFORE
   :test_kind: error_path
   :coverage: full

   A tool step runs ``sleep 30``. Once its container is there, SIGTERM ends
   the process by SIGTERM within ten seconds and tells no line, in a run
   with the flag and in one without; what it left is removed as a later
   command on its record would, and nothing labelled with a record file of
   the test's is left after. The Docker tests of a run stopped while it
   asks clear what they made the same way when they fail.

   Catches: the signal swallowed.

.. test_case:: A person's router takes its default where nobody answers, and asks where held
   :id: TEST_RUNNER_PERSON_ROUTER_TAKES_ITS_DEFAULT_WHERE_NOBODY_ANSWERS
   :verifies: CREQ_RUNNER_TAKES_THE_DEFAULT, CREQ_RUNNER_TELLS_THE_DEFAULTS_TAKEN
   :test_kind: error_path
   :coverage: full

   A router a person performs, its default the branch to the output.
   Started without being held, the run completes past it and hands back
   the step and branch taken; a resume of its record completes alike. A run
   held at the router, as one asking leaves it, resumed without being held
   takes the default. Held in this process, the run is handed back at the
   router with the default offered and none taken, and answered with the
   other branch it goes there.

   Catches: a default not taken by start or resume, taken in a run that
   asks, or taken unsaid.

.. test_case:: A default is taken after an answer given without asking
   :id: TEST_RUNNER_DEFAULT_TAKEN_AFTER_AN_ANSWER
   :verifies: CREQ_RUNNER_TAKES_THE_DEFAULT
   :test_kind: positive
   :coverage: partial

   A person's text step before the router: the run held at it, answered
   without being held, goes on to take the router's default and completes.

   Catches: a default not taken by the answer's entry point.

.. test_case:: check refuses a default naming no branch and one no person takes
   :id: TEST_RUNNER_DEFAULTS_THAT_CANNOT_BE_TAKEN_REFUSED_BY_CHECK
   :verifies: CREQ_RUNNER_CHECKS_DEFAULTS
   :test_kind: error_path
   :coverage: full

   A person's router whose default names a branch it does not have, then
   the same router performed by a script with a default naming one it has:
   ``check`` names each, and nothing else.

   Catches: a default that could never be taken passed.

.. test_case:: A default taken inside an invoked workflow is told, and a run asking asks
   :id: TEST_COMMAND_DEFAULT_TAKEN_WHERE_NOBODY_ANSWERS_AND_TOLD
   :verifies: CREQ_COMMAND_TELLS_THE_DEFAULTS, CREQ_RUNNER_TAKES_THE_DEFAULT
   :test_kind: positive
   :coverage: partial

   A person's router with a default inside a workflow the run invokes:
   ``agconflo run`` without the flag exits 0 and tells on standard error
   that ``second/choose`` was answered with its default; with
   ``--answers-from-stdin`` it asks at ``second/choose``, follows the route
   given and tells no default; and ``check --structure`` prints the
   router's default, and none for an instance declaring none.

   Catches: a default nested in an invoked workflow not taken or not told,
   or taken in a run that asks.

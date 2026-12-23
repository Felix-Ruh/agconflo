===============================
Components of a person in a run
===============================

The requirements ``ARCH_PERSON`` allocates to the behaviour set and the script
host, both defined in ``components/behaviour``, and those ``ARCH_PERSON_ROUTES``
and ``ARCH_PERSON_ANSWERED_IN_THE_SAME_RUN`` allocate besides to the runner and
the command line. No component is added. Each
title is the grammatical subject of the requirements allocated to it, and the
gate in ``scripts/gates`` refuses a component requirement whose subject is
anything else.

Two requirements of ``components/behaviour`` are narrowed in the same change,
since each said something of every node type or every activation that is now
true only of those given a script: the refusal of a node type with no script,
and how an activation is performed.

.. comp_req:: A node type a person performs has no script
   :id: CREQ_BEHAVIOURS_PERSON_OR_SCRIPT
   :derived_from: FEAT_PERSON_STEP_HANDED_OVER
   :allocated_to: COMP_BEHAVIOUR_SET
   :ears_pattern: unwanted
   :statement: If a node type named by an instance of a workflow is both named as performed by a person and given a script, then Behaviour set shall refuse to start the run naming that node type and each document supplying a script for it.

   Two answers to what performs one node type, which is the fault two scripts
   are (``CREQ_BEHAVIOURS_REFUSE_TWICE``) and gets the same answer for the same
   reason: running either would be a choice nobody made.

   Failure modes:

   - **The script run.** The person is never asked, and the caller that named
     the type never learns why.
   - **The person asked.** A script the caller supplied is never run, and
     nothing says so.
   - **Refused for a type no instance names.** A caller sharing one set of
     behaviours across workflows is refused for a type this run never
     activates, as a missing script would not be.

   Must pass unreported: a type named twice as performed by a person, which is
   one answer given twice rather than two answers; and a type so named that no
   instance names.

.. comp_req:: A person's step is handed to the caller, with nothing run for it
   :id: CREQ_HOST_HANDS_OVER_PERSON_STEP
   :derived_from: FEAT_PERSON_STEP_HANDED_OVER
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When the run offers an activation of a node type named as performed by a person, Script host shall return that activation to the scripted run's caller having run no script and reported nothing to the run for it.

   Returned rather than awaited (``DEC_SCRIPTED_RUN_RETURNS_TO_AWAIT``), so the
   call driving the run ends, and the record the caller was handed last is what
   the answer is later given with.

   Failure modes:

   - **An activation other than the one offered.** Inputs gathered afresh, or
     the instance's inputs from the definition rather than from the run: the
     person answers a question the run did not ask.
   - **A failure reported for it.** The run ends on a node's failure where it
     should wait, and a person's step reads as a node that broke.
   - **The run asked for its next step and told it ended.** A host that reports
     whatever the run says once the activation is set aside reports
     quiescence on a run that is only waiting (``FEAT_PERSON_WAIT_NOT_STUCK``).
   - **A panic.** The loop looks the type up among the scripts, finds none,
     and takes the check before the run to have ruled that out.

.. comp_req:: A person's text is the output of the step it was supplied for
   :id: CREQ_HOST_TAKES_PERSON_TEXT
   :derived_from: FEAT_PERSON_TEXT_IS_THE_OUTPUT
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When a person's text is supplied for the awaited activation of a node type that declares an output, Script host shall report as its output a context of its declared type holding exactly that text from the source resumed with the record.

   The run then goes on as any scripted run does, handing its caller a record
   once the output is accepted (``CREQ_HOST_HANDS_RECORDS``) and returning at
   the next person's step or at its ending. Text for a router's step is
   refused (``CREQ_HOST_REFUSES_BAD_PERSON_ROUTE``).

   Revised under ``DEC_CHANGE_HOST_TAKES_PERSON_TEXT``: it had made text the
   output of any step a person answers, a router's included.

   Failure modes:

   - **A context from a fresh source.** Its identifier is one the run holds,
     and the run refuses it (``CREQ_RUN_REFUSES_HELD_IDENTIFIER``).
   - **The text changed on the way.** Trimmed, or its line endings converted:
     the run holds bytes the person did not write.
   - **An exhausted source met with a panic, or the answer dropped.** A record
     can carry a source that has issued every identifier, and the text then
     has none to be issued under. The step fails carrying that, as a script's
     does when the functions it calls cannot issue one.
   - **A record not handed over after it.** An interruption after the person
     answered and before the next output loses the answer.

.. comp_req:: An answer without text for a step declaring an output is refused
   :id: CREQ_HOST_REFUSES_ANSWER_WITHOUT_TEXT
   :derived_from: FEAT_PERSON_TEXT_IS_THE_OUTPUT
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: unwanted
   :statement: If a person's answer for the awaited activation of a node type that declares an output gives no text, then Script host shall refuse it having run nothing.

   An answer's text is optional for its caller, a router's step taking none
   (``DEC_PERSON_ROUTE_IS_THE_ANSWER``). Refused as an answer for another step
   is (``CREQ_HOST_REFUSES_ANSWER_ELSEWHERE``), so the person answers again.

   Failure modes:

   - **No text taken as empty text**, and the run holding an output nobody
     wrote.
   - **The run failed**, where the person could have answered again.

.. comp_req:: An answer for a step the run does not await is refused, with nothing run
   :id: CREQ_HOST_REFUSES_ANSWER_ELSEWHERE
   :derived_from: FEAT_PERSON_ANSWER_ELSEWHERE_REFUSED
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: unwanted
   :statement: If a person's text is supplied for an instance whose activation a record's run does not await, then Script host shall refuse it naming that instance and any instance the run offers next, having run nothing.

   Asked after everything a start or a resume would be refused for, so a
   record that is not a record of this workflow, and scripts that cannot run,
   are reported as themselves rather than as an answer in the wrong place.

   Failure modes:

   - **Taken for a script's step.** The run offers a step a script performs,
     and the person's text is recorded as that script's output.
   - **Scripts run until the instance comes up.** The record is an earlier
     one, the steps run meanwhile spend activations and model calls, and the
     person's text is taken for inputs they were never shown.
   - **Dropped for a run that has ended.** The run's ending is returned and the
     person's text goes nowhere, without a word.
   - **Refused without naming what the run awaits.** A caller holding the
     wrong record for the right person cannot tell which record to use.

.. comp_req:: A person's answer to a router's step carries its route
   :id: CREQ_HOST_TAKES_PERSON_ROUTE
   :derived_from: FEAT_PERSON_ROUTES
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: event
   :statement: When a person's answer to the router's step a record's run awaits names instances, Script host shall report those names as that step's route and no output.

   ``DEC_PERSON_ROUTE_IS_THE_ANSWER``. The names are reported in the order
   given, none meaning nowhere, as a script's are
   (``CREQ_HOST_ROUTE_NAMED``).

   Failure modes:

   - **The names dropped**, and the router's step reported with no route,
     which the run refuses.
   - **The names reported in another order than given.**
   - **A context made for the step all the same**, which the run refuses for
     a router.

   Revised under ``DEC_CHANGE_HOST_TAKES_PERSON_ROUTE``: it had reported the
   answer's text as the router's output beside the names.

.. comp_req:: A person's answer with a route that does not fit its step is refused
   :id: CREQ_HOST_REFUSES_BAD_PERSON_ROUTE
   :derived_from: FEAT_PERSON_ROUTES
   :allocated_to: COMP_SCRIPT_HOST
   :ears_pattern: unwanted
   :statement: If a person's answer gives no route or gives text for a router's step or gives a route for any other step or names an instance no edge out of the router enters, then Script host shall refuse it having run nothing.

   ``DEC_PERSON_ROUTE_IS_THE_ANSWER``: refused as an answer for another step
   is (``CREQ_HOST_REFUSES_ANSWER_ELSEWHERE``), so the person answers again.
   A router is never a call's node type: a workflow declaring a call to one
   is refused before it runs. One name that is a branch's names no instance
   and is taken as that branch (``CREQ_HOST_TAKES_PERSON_BRANCH``).

   Failure modes:

   - **A missing route read as every edge**, and a branch nobody chose.
   - **Text for a router's step dropped**, and a person believing what they
     wrote was passed on.
   - **A route on a step that is not a router's own ignored**, and a person
     believing they chose a branch that is not there.
   - **A misspelt name failing the run**, where the person could have
     answered again.

   Revised under ``DEC_CHANGE_HOST_REFUSES_BAD_PERSON_ROUTE``: it had not
   refused text for a router's step, which was the router's output.

.. comp_req:: The runner carries a person's route with the answer
   :id: CREQ_RUNNER_ANSWERS_WITH_ROUTE
   :derived_from: FEAT_PERSON_ROUTES
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a route is given for the step of an instance, Runner shall answer the record its file holds with that route for that instance.

   What ``CREQ_RUNNER_ANSWERS`` does with text, done with the names. Text
   given beside them is handed on too, and refused for a router's step
   (``CREQ_HOST_REFUSES_BAD_PERSON_ROUTE``).

   Failure modes:

   - **The route dropped between the person and the scripted run.**
   - **Text required beside a route**, and a person made to write an answer
     that is then refused.

   Revised under ``DEC_CHANGE_RUNNER_ANSWERS_WITH_ROUTE``: it had given a
   route only beside text.

.. comp_req:: A router's awaited step is handed back with the instances it may name
   :id: CREQ_RUNNER_TELLS_ROUTES
   :derived_from: FEAT_PERSON_ROUTES
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a run stops awaiting a person at a router's step, Runner shall hand back with the step every instance an edge out of that router enters.

   A person cannot name a branch they cannot see, and the names are the
   workflow's, not the activation's.

   Failure modes:

   - **Nothing handed back**, and the person reading the workflow's document
     to learn what to type.
   - **Instances handed back that no edge from the router enters**, which the
     run refuses when named.

.. comp_req:: The command line reads a person's route and shows a router's choices
   :id: CREQ_COMMAND_READS_ROUTE
   :derived_from: FEAT_PERSON_ROUTES
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: event
   :statement: When a person answers a step with route names or a run awaits a router's step, Command line shall hand the runner those names with the answer or print the instances it may name with the step.

   ``--route`` once for each instance, and ``--route ""`` for none. A
   branch's name is handed on as any name is
   (``CREQ_HOST_TAKES_PERSON_BRANCH``), and those of the branches naming no
   instance are printed after the instances
   (``CREQ_RUNNER_TELLS_BRANCHES_NAMING_NONE``).

   Failure modes:

   - **An empty name taken as an instance**, and ``--route ""`` refused as a
     name no edge enters.
   - **The choices printed to standard error**, where a script reading the
     step from standard output does not see them.

.. comp_req:: The runner hands back the run it holds beside where it stopped
   :id: CREQ_RUNNER_HANDS_BACK_THE_HELD_RUN
   :derived_from: FEAT_PERSON_ANSWERED_IN_THE_SAME_RUN
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When it is asked to hand back the run it starts or resumes or answers, Runner shall hand it back beside where it stopped with its record file held and its containers kept until it is let go.

   ``DEC_SCRIPTED_RUN_RETURNS_TO_AWAIT`` one level up: the run returns to
   its caller at a person's step as before, and the caller holds what an
   answer needs rather than reading it again. Let go, its containers are
   removed before its record file is, so a process taking the file next
   finds none of them.

   Failure modes:

   - **The containers removed at the stop.** The copies a step worked on are
     gone when the answer comes (``EVD_HELD_RUN_LOSES_ITS_COPY``).
   - **The record file let go while the run is held.** Another process
     answers the same step, and the two go on from one record.
   - **The containers left behind once it is let go**, or removed after the
     file is free and while another process makes its own.

.. comp_req:: A run handed back is answered in place
   :id: CREQ_RUNNER_ANSWERS_IN_PLACE
   :derived_from: FEAT_PERSON_ANSWERED_IN_THE_SAME_RUN
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a run it handed back is answered, Runner shall answer the step the run awaits with the text or route given and drive it on in the same containers as an answer through its record file would be.

   The answer is the one ``CREQ_RUNNER_ANSWERS`` and
   ``CREQ_RUNNER_ANSWERS_WITH_ROUTE`` take, a step inside an invoked run
   named by its path (``CREQ_RUNNER_INVOKED_STEP_AWAITED``), and the record
   is kept after it as after any answer.

   Failure modes:

   - **The spending counted twice.** What the run spent before the answer is
     counted again from its record, and the run stops short of its limit.
   - **A model's request sent again.** A model's call to a person's node type
     answered in place replays its activation from the record
     (``DEC_SCRIPT_REPLAYED_FROM_ITS_RECORD``), and a request sent twice is
     paid twice.
   - **A tool step performed again**, from a record earlier than the run's
     latest.

.. comp_req:: A refused answer leaves the run handed back held
   :id: CREQ_RUNNER_REFUSED_ANSWER_KEEPS_THE_RUN
   :derived_from: FEAT_PERSON_ANSWERED_IN_THE_SAME_RUN
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If an answer to a run it handed back is refused, then Runner shall leave the run held as it was, its record unchanged and the same step awaited.

   So that its caller can answer again: a typo costs an answer, not the run
   (``DEC_ANSWER_ENDS_AT_A_DOT``).

   Failure modes:

   - **The run let go with the refusal**, its containers removed and its
     record file free, and the next answer has nothing to answer.
   - **A record written for the refused answer.**
   - **An invoked run's containers released by a refused answer** to a step
     inside it, and the copies its steps worked on lost.

.. comp_req:: An invoked run's containers are kept while it awaits
   :id: CREQ_RUNNER_KEEPS_AN_AWAITING_INVOKED_RUN
   :derived_from: FEAT_PERSON_ANSWERED_IN_THE_SAME_RUN
   :allocated_to: COMP_RUNNER
   :ears_pattern: state
   :statement: While an invoked run awaits a step, Runner shall keep the containers made for that run.

   ``CREQ_RUNNER_RELEASES_INVOKED`` releases them once the run returns to
   the step that invoked it. An invoked run awaiting a person has not
   returned, and a step inside it answered in place goes on in them. Where
   the process ends instead, the sandbox removes them with every other
   (``CREQ_SANDBOX_REMOVED_AT_THE_END``).

   Failure modes:

   - **Released at the stop**, and a step inside an invoked run answered in
     place finds the copies its run's steps worked on gone.

.. comp_req:: The command line asks on standard error and answers from standard input
   :id: CREQ_COMMAND_ANSWERS_FROM_STDIN
   :derived_from: FEAT_PERSON_ANSWERED_IN_THE_SAME_RUN
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: optional
   :statement: Where a run is started or resumed or answered with --answers-from-stdin, Command line shall ask on standard error for each step a person performs and answer the run the runner handed back with what standard input gives.

   Asked as ``DEC_ANSWER_ENDS_AT_A_DOT`` says: a line naming the step by its
   path, the step as standard output shows an awaited one, and a line
   saying how the answer is written and ends. Standard output keeps the
   result, or the step a run is held at (``CREQ_COMMAND_RESULT_ON_STDOUT``).
   A step the container engine could not perform is held as without the
   flag: it waits on the engine, not on an answer.

   Failure modes:

   - **Standard input read without the flag**, and a caller that leaves it
     open holds the run where it was held before.
   - **The question on standard output**, read by a script as the result.
   - **A step the engine could not perform asked of the caller.**
   - **A step inside an invoked workflow asked by its own name**, which the
     run refuses as an answer.

.. comp_req:: An answer from standard input ends at a line holding only a dot
   :id: CREQ_COMMAND_READS_THE_ANSWER_TO_ITS_DOT
   :derived_from: FEAT_PERSON_ANSWERED_IN_THE_SAME_RUN
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: event
   :statement: When it reads an answer from standard input, Command line shall take the lines before one holding only a dot, each with its line ending as given and one leading dot taken off.

   ``DEC_ANSWER_ENDS_AT_A_DOT``. A dot line ending in a carriage return ends
   it too, and so does a dot the input ends right after. For a router's step
   each line names an instance, blanks around it dropped, and an empty line
   names none (``DEC_PERSON_ROUTE_IS_THE_ANSWER``).

   Failure modes:

   - **A leading dot kept**, and a caller writing a line of a dot as ``..``
     gets two.
   - **The line ending changed**, and the run holds bytes the caller did not
     write (``CREQ_HOST_TAKES_PERSON_TEXT``).
   - **A dot line ending in a carriage return read as text**, and the answer
     runs on into the next.
   - **A router's name read with its blanks**, and refused.

.. comp_req:: A refused answer is told and its step asked again
   :id: CREQ_COMMAND_ASKS_AGAIN_AFTER_A_REFUSAL
   :derived_from: FEAT_PERSON_ANSWERED_IN_THE_SAME_RUN
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: unwanted
   :statement: If the run refuses an answer read from standard input, then Command line shall say why on standard error and ask for the same step again.

   A typo costs an answer, not the run (``DEC_ANSWER_ENDS_AT_A_DOT``), and
   the run handed back is still held
   (``CREQ_RUNNER_REFUSED_ANSWER_KEEPS_THE_RUN``). A refusal of the run
   rather than of the answer is reported as without the flag.

   Failure modes:

   - **The run ended on a misspelt route**, with exit status 4.
   - **Asked again without saying why**, and the caller writes the same
     answer.

.. comp_req:: Standard input ending before an answer holds the run
   :id: CREQ_COMMAND_HOLDS_THE_RUN_WHERE_INPUT_ENDS
   :derived_from: FEAT_PERSON_ANSWERED_IN_THE_SAME_RUN
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: unwanted
   :statement: If standard input ends before a whole answer, then Command line shall drop the part read and report the run as awaiting that step as it does without --answers-from-stdin.

   ``DEC_UNANSWERED_STEP_HOLDS_THE_RUN``: the step on standard output, exit
   status 3, and the record kept after the last answer, so that ``agconflo
   answer`` goes on from there. Standard error says the input ended, and
   that the part read is dropped where there was one. Input that is not
   UTF-8 text holds the run the same way, saying it cannot be read.

   Failure modes:

   - **The run failed or refused**, and the hours before the step lost for
     a caller that only left.
   - **The part read taken as the answer.**
   - **Waiting on** an input that has ended.

.. comp_req:: A signal while the run asks lets it go and ends the process by that signal
   :id: CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL
   :derived_from: FEAT_PERSON_ANSWERED_IN_THE_SAME_RUN
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: unwanted
   :statement: If a signal to stop arrives while it waits for an answer on standard input, then Command line shall remove the run's containers, say which step its record awaits on standard error, and end by that signal.

   ``DEC_SIGNAL_WHILE_ASKING_LETS_THE_RUN_GO``,
   ``DEC_ASKING_PROCESS_ENDS_BY_ITS_SIGNAL``, and
   ``DEC_SIGNALS_THAT_STOP_AN_ASKING_RUN`` for which signals stop it:
   SIGINT, SIGTERM and SIGHUP, which Windows does not have
   (``DEC_NO_HANGUP_ON_WINDOWS``). The run is let go as it is when
   it stops another way, its containers, an invoked run's among them,
   removed before its record file is freed; the record awaits the step
   asked, which ``agconflo answer`` or ``agconflo resume`` goes on from. A
   signal caught while the answer is read stops the run even when the answer
   came first, and a second signal during the removal does not cut it
   short. The line is lost, not the ending, where standard error is gone.

   Failure modes:

   - **The containers left running** until a command on the record runs
     again, or for good.
   - **An ordinary exit status**, after which a bash script goes on past
     the Ctrl-C (``EVD_BASH_GOES_ON_AFTER_A_HANDLED_INTERRUPT``).
   - **The signal lost to an answer or an input end** that came at the same
     moment, and the run going on or held with its containers.
   - **A panic writing the line**, ending with 101.

.. comp_req:: A signal while the run performs a step ends the process at once
   :id: CREQ_COMMAND_SIGNAL_DURING_A_STEP_AS_BEFORE
   :derived_from: FEAT_PERSON_ANSWERED_IN_THE_SAME_RUN
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: state
   :statement: While a run asking on standard input performs a step, Command line shall end at once on SIGINT, SIGTERM or SIGHUP, as it does without --answers-from-stdin.

   ``DEC_ASKING_RUN_LOOKS_FOR_ITS_SIGNAL``: the signals take their default
   action wherever the run does not wait for an answer, and without the flag
   nothing is registered. The containers a step was using are removed by
   the next command on the record (``DEC_LEFTOVER_CONTAINERS_REMOVED``).

   Failure modes:

   - **The signal swallowed**, and the run going on through its step and
     the steps after it.

.. comp_req:: A run not answering from standard input takes each default it reaches
   :id: CREQ_RUNNER_TAKES_THE_DEFAULT
   :derived_from: FEAT_DEFAULT_TAKEN_WHERE_NOBODY_ANSWERS
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a run not held in the process reaches a person's router whose instance declares a default branch, Runner shall answer it with that branch's instances and drive the run on.

   A run not held is one started, resumed or answered through ``start``,
   ``resume`` or ``answer``, as the command line does without
   ``--answers-from-stdin``. Through the held run's own answer (``CREQ_RUNNER_ANSWERS_IN_PLACE``), by
   the step's path inside an invoked workflow, so the record holds the
   route and a resume replays it. A run handed back held, as one answering
   from standard input is, is handed back at the step with its default
   offered and not taken.

   Failure modes:

   - **A default taken in a run that asks**, the ask taken from its caller.
   - **A resume of a held run not taking it**, holding the run again.
   - **A default answered as text**, where a router takes a route.

.. comp_req:: The defaults taken are handed back with the run
   :id: CREQ_RUNNER_TELLS_THE_DEFAULTS_TAKEN
   :derived_from: FEAT_DEFAULT_TAKEN_WHERE_NOBODY_ANSWERS
   :allocated_to: COMP_RUNNER
   :ears_pattern: event
   :statement: When a run took defaults on the way to where it stopped, Runner shall hand back each step it answered so, by its path, with the branch taken, in order.

   Failure modes:

   - **A default taken unseen**, a run going where nobody chose without a
     word.

.. comp_req:: check refuses a default that could never be taken
   :id: CREQ_RUNNER_CHECKS_DEFAULTS
   :derived_from: FEAT_DEFAULT_TAKEN_WHERE_NOBODY_ANSWERS
   :allocated_to: COMP_RUNNER
   :ears_pattern: unwanted
   :statement: If an instance declares a default naming none of its branches or is no router a person performs, then Runner shall report it from check, naming the instance.

   Failure modes:

   - **A default naming no branch passed**, and the run holding itself
     where its author meant it to go on.
   - **A default on a script's router passed**, which nothing would ever
     take.

.. comp_req:: The command line tells each default taken
   :id: CREQ_COMMAND_TELLS_THE_DEFAULTS
   :derived_from: FEAT_DEFAULT_TAKEN_WHERE_NOBODY_ANSWERS
   :allocated_to: COMP_COMMAND_LINE
   :ears_pattern: event
   :statement: When the runner hands back defaults a run took, Command line shall tell each step and the branch taken on standard error.

   Failure modes:

   - **Told on standard output**, among the result a script reads.
